use std::path::PathBuf;
use std::sync::Arc;

use futures_util::{StreamExt, future::join_all, stream};
use num_traits::ToPrimitive;
use tracing::{Instrument, Span, error, info, warn};
use url::Url;
use uuid::Uuid;

use ai::{
    client::{AiClient, MockAiClient, RealAiClient},
    provider::ProviderCategory,
};
use app::message::ToastCtx;
use app::state::AppState;
use config::AppEnvState;
use l10n::Messages;
use models::{
    Error::{DuplicateEntityWithID, EntityNotFound},
    Recipe,
    data::ViewRecipe,
    recipe::structs::{
        media::VideoForCreate,
        recipe::{Category, Keyword, RecipeForCreate},
    },
    reports::report::ReportForCreate,
    settings::UserSettingDetails,
    states::UserStates,
    time::FormattedTimes,
    user::User,
};
use support::states::AuthenticatedState;
use support::{fs::FsSupport, net::validate_ip};

use crate::{Error, Result};

/// Finishes a recipe import by notifying the user and saving the import report.
pub async fn broadcast_import_done_toast(
    state: &AppState,
    recipe_ids: Vec<i64>,
    num_recipes: i64,
    report: ReportForCreate,
    import_source: String,
    user_id: Uuid,
    messages: &Messages,
) {
    state.hide_broadcast(user_id, messages).await;

    let num_success = recipe_ids.len().to_i64().unwrap_or(i64::MAX);
    let num_skipped = num_recipes - num_success;

    info!(
        "Imported recipes ({import_source}): user_id={user_id}, success={num_success}, skipped={num_skipped}, total={num_recipes}"
    );

    let redirect = if num_success == 1 {
        format!("View /recipes/{}", recipe_ids.first().unwrap_or(&-1))
    } else {
        "View /reports?view=latest".to_string()
    };

    let toast = ToastCtx::<AuthenticatedState>::new(state, user_id, messages);
    toast
        .custom(
            &messages.toast_title_success(),
            &messages.toast_recipes_import_status(num_success, num_skipped),
            None,
            Some(&redirect),
        )
        .await;

    if let Err(err) = report.insert(&state.mm).await {
        error!(?err, "Error inserting report into the database");
    }
}

/// Fetches the user's categories and keywords from the database.
pub async fn fetch_categories_keywords(
    state: &AppState,
    user_id: Uuid,
    messages: &Messages,
) -> Result<(Vec<Category>, Vec<Keyword>)> {
    let toast = ToastCtx::<AuthenticatedState>::new(state, user_id, messages);

    let categories = match User::categories(&state.mm, user_id).await {
        Ok(categories) => categories,
        Err(err) => {
            error!(?err, "Error fetching recipe categories");
            toast
                .error(&messages.toast_settings_fetch_categories_failed())
                .await;
            return Err(Error::Database);
        }
    };

    let keywords = match User::keywords(&state.mm, user_id).await {
        Ok(keywords) => keywords,
        Err(err) => {
            error!(?err, "Error fetching recipe keywords");
            toast
                .error(&messages.toast_recipes_keywords_fetch_failed())
                .await;
            return Err(Error::Database);
        }
    };

    Ok((categories, keywords))
}

/// Fetches a recipe and the data needed to view it.
pub async fn fetch_view_recipe(
    state: &AppState,
    user_id: Uuid,
    recipe_id: i64,
    messages: &Messages,
) -> Result<(ViewRecipe, Vec<Category>, Vec<Keyword>)> {
    let recipe = match Recipe::get(&state.mm, user_id, recipe_id).await {
        Ok(recipe) => recipe,
        Err(err) => {
            let toast = ToastCtx::<AuthenticatedState>::new(state, user_id, messages);
            error!(?recipe_id, ?user_id, ?err, "Error fetching recipe");
            toast.error(&messages.toast_recipes_not_found()).await;
            return Err(Error::Model(EntityNotFound {
                id: recipe_id.to_string(),
                entity: "recipe",
            }));
        }
    };

    let (categories, keywords) = match fetch_categories_keywords(state, user_id, messages).await {
        Ok(res) => res,
        Err(err) => {
            return Err(err);
        }
    };

    let formatted_times = match FormattedTimes::from_times(&recipe.times) {
        Ok(formatted_times) => formatted_times,
        Err(err) => {
            error!(?recipe_id, ?err, "Failed to format times for recipe");
            return Err(Error::BadTimeFormat);
        }
    };

    Ok((
        ViewRecipe {
            recipe_details: recipe,
            formatted_times,
        },
        categories,
        keywords,
    ))
}

/// Checks that the user can start an import and, if so, marks them as importing.
pub async fn is_user_importing(
    state: &AppState,
    user_states: &UserStates<'_>,
    toast: &ToastCtx<'_, AuthenticatedState>,
    messages: &Messages,
    user_id: Uuid,
) -> bool {
    match user_states.is_importing_app_or_api().await {
        Ok(false) => {}
        Ok(true) => {
            toast.error(&messages.toast_import_in_progress()).await;
            return false;
        }
        Err(err) => {
            error!(?err, ?user_id, "Failed to verify import state");
            toast
                .error(&messages.toast_failed_verify_import_state())
                .await;
            return false;
        }
    }

    if let Err(err) = user_states.set_is_importing_app().await {
        error!(?err, ?user_id, "Failed to set api import state");
        state.hide_broadcast(user_id, messages).await;
        toast
            .error(&messages.toast_failed_update_import_state())
            .await;
        return false;
    }

    true
}

/// Creates a new AI client based on the current environment.
pub async fn new_ai_client(
    state: &AppState,
    user: &User,
    messages: &Messages,
) -> Result<Arc<dyn AiClient>> {
    let env = state.config.read().await.states.app_env;
    let (owner_id, (providers, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

    match env {
        AppEnvState::Dev | AppEnvState::Prod => {
            match RealAiClient::new(&providers, &state.secrets, owner_id).await {
                Ok(c) => Ok(Arc::new(c)),
                Err(err) => {
                    let toast = ToastCtx::<AuthenticatedState>::new(state, user.id, messages);
                    error!(?err, user_id = %user.id, "Failed to initialise AI client");
                    toast.error(&messages.ai_failed_client_init()).await;
                    Err(Error::FailFetch)
                }
            }
        }
        AppEnvState::Test => Ok(Arc::new(MockAiClient::new(&providers))),
    }
}

/// Converts a schema.org recipe and saves it for the user.
pub async fn push_recipe_in_db(
    state: &AppState,
    recipe: schema_org::Recipe,
    user_id: Uuid,
) -> std::result::Result<i64, (String, Box<Error>)> {
    let user_settings = UserSettingDetails::get(&state.mm, user_id)
        .await
        .unwrap_or_default();
    let recipe = schema_to_recipe_for_create(state, recipe).await;

    match Recipe::create(&state.mm, user_id, &recipe, &user_settings).await {
        Ok(recipe_id) => Ok(recipe_id),
        Err(DuplicateEntityWithID(id)) => {
            warn!("Recipe exists: '{}' with id '{id}'", recipe.name);
            Err((
                recipe.name,
                Box::new(Error::Model(DuplicateEntityWithID(id))),
            ))
        }
        Err(err) => {
            error!(name = recipe.name, ?err, "Error saving recipe");
            Err((recipe.name, Box::new(Error::Model(err))))
        }
    }
}

/// Converts a schema.org recipe into a [`RecipeForCreate`].
pub async fn schema_to_recipe_for_create(
    state: &AppState,
    schema: schema_org::Recipe,
) -> RecipeForCreate {
    let fs_support = state.fs_support.clone();

    let schema = Arc::new(schema);
    let mut recipe_c = RecipeForCreate::from(&*schema);

    recipe_c.images = extract_images(&schema, state, fs_support.clone()).await;
    recipe_c.videos = extract_videos(&schema, state, fs_support).await;

    recipe_c.adjust_instructions_duration();
    recipe_c
}

async fn extract_images(
    schema: &Arc<schema_org::Recipe>,
    state: &AppState,
    fs_support: Arc<dyn FsSupport>,
) -> Vec<Uuid> {
    use schema_org::field::FieldEnum22;

    let image_refs = schema
        .image
        .iter()
        .filter_map(|img| match img {
            FieldEnum22::ImageObject(obj) => {
                if let Some(FieldEnum22::URL(url)) = obj.image.first().cloned() {
                    Some(url)
                } else {
                    obj.url.first().cloned()
                }
            }
            FieldEnum22::URL(u) => Some(u.clone()),
        })
        .flat_map(|url| {
            url.split(';')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    stream::iter(image_refs)
        .filter_map(|image_ref| {
            let fs_support = fs_support.clone();

            async move {
                let path = if image_ref.starts_with("http://") || image_ref.starts_with("https://")
                {
                    validate_ip(&Url::parse(&image_ref).ok()?).ok()?;

                    state
                        .scraper
                        .fetch_and_upload_to_temp(&image_ref)
                        .await
                        .ok()?
                } else {
                    let normalized = image_ref.strip_prefix("file://").unwrap_or(&image_ref);
                    let local_path = PathBuf::from(normalized);

                    if !local_path.exists() {
                        warn!("Skipping missing local image path: {local_path:?}");
                        return None;
                    }

                    local_path
                };

                let file_name = Uuid::new_v4();
                fs_support.upload_image(&path, file_name, &state.data_dir.images.root);

                let res =
                    if fs_support.is_file_exists(file_name, &state.data_dir.images.root, ".webp") {
                        Some(file_name)
                    } else {
                        None
                    };

                let thumbnails_dir = state.data_dir.images.thumbnails.clone();
                let fs_support = Arc::clone(&state.fs_support);
                tokio::spawn(
                    async move {
                        fs_support.generate_thumbnail(&path, file_name, &thumbnails_dir);
                    }
                    .instrument(Span::current()),
                );

                res
            }
        })
        .collect::<Vec<_>>()
        .await
}

async fn extract_videos(
    schema: &Arc<schema_org::Recipe>,
    state: &AppState,
    fs_support: Arc<dyn FsSupport>,
) -> Vec<VideoForCreate> {
    use schema_org::field::FieldEnum19::{Clip, VideoObject};

    let urls = schema
        .video
        .iter()
        .filter_map(|video| match video {
            Clip(clip) => clip.video.first().and_then(|v| match v {
                VideoObject(video_object) => Some((
                    video_object.url.first()?,
                    video_object.content_url.first(),
                    video_object.embed_url.first(),
                )),
                Clip(_) => None,
            }),
            VideoObject(video_object) => Some((
                video_object.url.first()?,
                video_object.content_url.first(),
                video_object.embed_url.first(),
            )),
        })
        .collect::<Vec<_>>();

    let futures = urls.iter().map(|(url, _content_url, _embed_url)| {
        let url = (*url).clone();

        async move {
            let parsed_url = Url::parse(&url).ok()?;
            validate_ip(&parsed_url).ok()?;
            state.scraper.fetch_and_upload_to_temp(&url).await.ok()
        }
    });

    let results = join_all(futures).await;

    stream::iter(urls.into_iter().zip(results))
        .filter_map(|((_url, content_url, embed_url), res)| {
            let fs_support = fs_support.clone();

            async move {
                let path = res?;
                let file_name = Uuid::new_v4();

                fs_support
                    .clone()
                    .upload_videos(vec![path.clone()], &state.data_dir.videos);

                if fs_support.is_file_exists(file_name, &state.data_dir.videos, ".webp") {
                    let duration = fs_support
                        .calc_video_duration(path.to_str().unwrap_or_default())
                        .await
                        .ok();

                    Some(VideoForCreate {
                        video: file_name,
                        duration,
                        content_url: content_url.cloned(),
                        embed_url: embed_url.cloned(),
                    })
                } else {
                    None
                }
            }
        })
        .collect::<Vec<_>>()
        .await
}
