use std::{sync::Arc, time::Instant};

use axum::{extract::State, response::IntoResponse};
use fluent_static::support::axum::RequestLanguage;
use itertools::Itertools;
use num_traits::ToPrimitive;
use reqwest::StatusCode;
use tracing::{Instrument, Span, error, info, warn};
use uuid::Uuid;

use ai::{client::AiClient, provider::SupportedProvider};
use app::{message::ToastCtx, state::AppState};
use l10n::Messages;
use models::{
    reports::{
        report::{Items, ReportForCreate},
        report_log::ReportLogForCreate,
        report_types::{AI, Digitise, ReportTypeFull, TertiaryReportType},
    },
    states::UserStates,
};
use repository::ModelManager;
use schema_org::{Recipe, field::RecipeImageFieldEnum};
use support::states::AuthenticatedState;

use crate::{
    Error, Result,
    handlers::recipes::common::{is_user_importing, new_ai_client, push_recipe_in_db},
    middleware::mw_auth::RequireAuth,
    schemas::recipes::{AppFile, DigitiseAiForm},
};

const LOG_ENTITY_NAME: &str = "Digitise:AI";

/// Handles using AI to digitise a recipe.
pub async fn extract_recipe_using_llm_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    form: DigitiseAiForm,
) -> impl IntoResponse {
    tokio::spawn(
        async move {
            let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);
            let user_states = UserStates::new(&state.mm, user.id);
            if !is_user_importing(&state, &user_states, &toast, &messages, user.id).await {
                return;
            }

            state
                .broadcast_progress(
                    &messages.preparing_extraction(),
                    0,
                    100,
                    true,
                    user.id,
                    &messages,
                )
                .await;

            let Ok(ai_client) = new_ai_client(&state, &user, &messages).await else {
                return;
            };

            state
                .broadcast_progress(
                    &messages.extracting_with_llm(&form.model),
                    33,
                    100,
                    true,
                    user.id,
                    &messages,
                )
                .await;

            let start_time = Instant::now();

            let Ok(recipe) =
                extract_recipe(&state, ai_client, &form, start_time, user.id, &messages).await
            else {
                return;
            };

            state
                .broadcast_progress(
                    &messages.inserting_recipe_in_db(),
                    66,
                    100,
                    true,
                    user.id,
                    &messages,
                )
                .await;

            let inserted_recipes = match push_recipe_in_db(&state, recipe, user.id).await {
                Ok(recipe_id) => {
                    let elapsed = elapsed_time(start_time);
                    insert_success_report(&state.mm, &form, recipe_id, elapsed, user.id).await;
                    vec![recipe_id]
                }
                Err((name, err)) => {
                    let elapsed = elapsed_time(start_time);

                    match *err {
                        Error::Model(models::Error::DuplicateEntityWithID(dup_id)) => {
                            insert_duplicate_report(
                                &state.mm, &form, &name, dup_id, elapsed, user.id, &messages,
                            )
                            .await;
                            vec![dup_id]
                        }
                        err => {
                            let msg = messages.recipe_create_failed();
                            insert_error_report(
                                &state.mm,
                                &form,
                                "InsertError",
                                &format!("{msg} - {err:?}"),
                                elapsed,
                                user.id,
                            )
                            .await;
                            vec![]
                        }
                    }
                }
            };

            broadcast_done(
                &state,
                &inserted_recipes,
                1,
                &form.model,
                user.id,
                &messages,
            )
            .await;
        }
        .instrument(Span::current()),
    );

    StatusCode::ACCEPTED.into_response()
}

async fn save_images(state: &AppState, files: &[AppFile]) -> Vec<RecipeImageFieldEnum> {
    let mut images = Vec::new();
    for (name, data) in files.iter().map(|f| (f.name.as_str(), f.data.clone())) {
        let Ok(path) = &state.fs_support.upload_to_temp(data.into()).await else {
            warn!("Failed to upload file '{name}' content to temp, skipping",);
            continue;
        };

        let Some(path_str) = path.to_str() else {
            warn!("Failed to yields a &str slice from path '{path:?}', skipping",);
            continue;
        };

        images.push(RecipeImageFieldEnum::URL(path_str.into()));
    }
    images
}

async fn extract_recipe(
    state: &AppState,
    client: Arc<dyn AiClient>,
    form: &DigitiseAiForm,
    start_time: Instant,
    user_id: Uuid,
    messages: &Messages,
) -> Result<Recipe> {
    match client
        .extract_recipe(
            &form.model,
            &form.files.iter().cloned().map(Into::into).collect_vec(),
        )
        .await
    {
        Ok(mut r) => {
            verify_recipe(&r, state, form, start_time, user_id, messages).await?;
            r.image = save_images(state, &form.files).await;
            r.url = vec![format!("{} ({})", messages.action_digitise(), form.model)];
            Ok(r)
        }
        Err(err) => {
            let toast = ToastCtx::<AuthenticatedState>::new(state, user_id, messages);
            let msg = messages.failed_extract_recipe_using_llm(&form.model);
            insert_error_report(
                &state.mm,
                form,
                "ExtractionError",
                &format!("{msg} - {err:?}"),
                elapsed_time(start_time),
                user_id,
            )
            .await;
            error!(?err, ?user_id, "Failed to connect to API");
            state.hide_broadcast(user_id, messages).await;
            toast.error(&msg).await;
            Err(Error::FailFetch)
        }
    }
}

async fn verify_recipe(
    recipe: &Recipe,
    state: &AppState,
    form: &DigitiseAiForm,
    start_time: Instant,
    user_id: Uuid,
    messages: &Messages,
) -> Result<()> {
    let toast = ToastCtx::<AuthenticatedState>::new(state, user_id, messages);

    if recipe.name.is_empty() {
        let msg = messages.failed_extract_recipe_using_llm(&form.model);
        insert_error_report(
            &state.mm,
            form,
            &messages.recipe_missing_name(),
            &msg,
            elapsed_time(start_time),
            user_id,
        )
        .await;
        error!(?user_id, "Recipe is invalid because of missing name");
        state.hide_broadcast(user_id, messages).await;
        toast.error(&msg).await;
        return Err(Error::InvalidPayload);
    }

    if recipe.ingredients.is_empty() && recipe.recipe_ingredient.is_empty() {
        let msg = messages.failed_extract_recipe_using_llm(&form.model);
        insert_error_report(
            &state.mm,
            form,
            &messages.recipe_missing_ingredients(),
            &msg,
            elapsed_time(start_time),
            user_id,
        )
        .await;
        error!(?user_id, "Recipe is invalid because of missing ingredients");
        state.hide_broadcast(user_id, messages).await;
        toast.error(&msg).await;
        return Err(Error::InvalidPayload);
    }

    if recipe.recipe_instructions.is_empty() {
        let msg = messages.failed_extract_recipe_using_llm(&form.model);
        insert_error_report(
            &state.mm,
            form,
            &messages.recipe_missing_instructions(),
            &msg,
            elapsed_time(start_time),
            user_id,
        )
        .await;
        error!(
            ?user_id,
            "Recipe is invalid because of missing instructions"
        );
        state.hide_broadcast(user_id, messages).await;
        toast.error(&msg).await;
        return Err(Error::InvalidPayload);
    }

    Ok(())
}

async fn insert_success_report(
    mm: &ModelManager,
    form: &DigitiseAiForm,
    recipe_id: i64,
    elapsed_time: i64,
    user_id: Uuid,
) {
    let report_logs = vec![ReportLogForCreate::success(
        1,
        &log_entity(&form.provider, &form.model),
        Some(recipe_id),
        elapsed_time,
    )];
    let items = Items::from(report_logs.as_slice());

    let report = ReportForCreate::new(
        ReportTypeFull::ai(tertiary_report_type(&form.provider)),
        report_logs,
        items,
        elapsed_time,
        user_id,
    );

    if let Err(err) = report.insert(mm).await {
        error!(?err, "Error inserting success report into the database");
    }
}

async fn insert_duplicate_report(
    mm: &ModelManager,
    form: &DigitiseAiForm,
    recipe_name: &str,
    recipe_id: i64,
    elapsed_time: i64,
    user_id: Uuid,
    messages: &Messages,
) {
    let log = ReportLogForCreate::warning(
        1,
        &format!(
            "{} ({recipe_name})",
            log_entity(&form.provider, &form.model)
        ),
        Some(recipe_id),
        &messages.fetch_recipes_exists(),
        elapsed_time,
    );
    let logs = vec![log];

    let items = Items::from(logs.as_slice());
    let report = ReportForCreate::new(
        ReportTypeFull::ai(tertiary_report_type(&form.provider)),
        logs,
        items,
        elapsed_time,
        user_id,
    );

    if let Err(err) = report.insert(mm).await {
        error!(?err, "Error inserting error report into the database");
    }
}

async fn insert_error_report(
    mm: &ModelManager,
    form: &DigitiseAiForm,
    error_code: &str,
    error_reason: &str,
    elapsed_time: i64,
    user_id: Uuid,
) {
    let log = ReportLogForCreate::error(
        1,
        &log_entity(&form.provider, &form.model),
        None,
        error_code,
        error_reason,
        elapsed_time,
    );
    let logs = vec![log];

    let items = Items::from(logs.as_slice());
    let report = ReportForCreate::new(
        ReportTypeFull::ai(tertiary_report_type(&form.provider)),
        logs,
        items,
        elapsed_time,
        user_id,
    );

    if let Err(err) = report.insert(mm).await {
        error!(?err, "Error inserting error report into the database");
    }
}

fn log_entity(provider: &SupportedProvider, model: &str) -> String {
    format!("{LOG_ENTITY_NAME}:{provider:?}:{model}")
}

fn elapsed_time(start_time: Instant) -> i64 {
    start_time
        .elapsed()
        .as_millis()
        .to_i64()
        .unwrap_or_default()
}

async fn broadcast_done(
    state: &AppState,
    recipe_ids: &[i64],
    num_recipes: i64,
    import_source: &str,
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
}

const fn tertiary_report_type(provider: &SupportedProvider) -> TertiaryReportType<Digitise, AI> {
    match provider {
        SupportedProvider::Anthropic => TertiaryReportType::anthropic(),
        SupportedProvider::DeepSeek => TertiaryReportType::deepseek(),
        SupportedProvider::Fireworks => TertiaryReportType::fireworks(),
        SupportedProvider::Gemini => TertiaryReportType::gemini(),
        SupportedProvider::GitHubCopilot => TertiaryReportType::github_copilot(),
        SupportedProvider::LlamaCpp => TertiaryReportType::llama_cpp(),
        SupportedProvider::Ollama => TertiaryReportType::ollama(),
        SupportedProvider::OllamaCloud => TertiaryReportType::ollama_cloud(),
        SupportedProvider::Omlx => TertiaryReportType::omlx(),
        SupportedProvider::OpenAI => TertiaryReportType::openai(),
        SupportedProvider::Together => TertiaryReportType::together(),
        SupportedProvider::Xai => TertiaryReportType::xai(),
    }
}
