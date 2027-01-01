use std::str::FromStr;

use axum::{
    Form,
    body::Body,
    extract::State,
    http::{HeaderName, Response, StatusCode},
    response::IntoResponse,
};
use axum_htmx::{HX_TRIGGER, HX_TRIGGER_AFTER_SETTLE, HxCurrentUrl, HxRequest};
use fluent_static::support::axum::RequestLanguage;
use jiff::civil::DateTime;
use serde_json::json;
use tower_cookies::Cookies;
use tracing::error;
use uuid::Uuid;

use ai::{
    client::RealAiClient,
    provider::{AnyProviderCredentials, ProviderCategory},
};
use app::{message::ToastCtx, state::AppState};
use config::{AppEnvState, DemoState};
use l10n::Messages;
use models::{
    Recipe,
    data::{AboutData, Data},
    download::{Download, DownloadForCreate},
    export::ExportData,
    language::Language,
    settings::UserSettingDetails,
    theme::Theme,
    user::User,
};
use nutrition::NutritionDataSource;
use repository::ModelManager;
use support::{states::AuthenticatedState, types::nonempty::NonEmptyString};
use templates::settings::{EmailSettingsForView, SettingsForView};

use crate::{
    Error,
    handlers::{
        common::export_options, general::render_ai_providers_config,
        recipes::common::fetch_categories_keywords,
    },
    middleware::mw_auth::RequireAuth,
    schemas::settings::{
        BoldIngredientsPayload, ExportDataPayload, LanguagePayload, NutritionSourcePayload,
        PaperSizeForm, ProviderCredentialsForm, ThemePayload, TzPayload,
        UseAdminCredentialsPayload,
    },
    settings_router::set_language_cookie,
};

enum ProviderCredentials {
    Endpoint(NonEmptyString),
    Key(NonEmptyString),
    KeyAndEndpoint(NonEmptyString, NonEmptyString),
}

impl ProviderCredentials {
    fn parse(key: Option<String>, endpoint: Option<String>) -> crate::Result<Self> {
        let non_empty =
            |s: String| NonEmptyString::from_str(s.as_str()).map_err(|_| Error::InvalidPayload);

        match (
            key.map(non_empty).transpose()?,
            endpoint.map(non_empty).transpose()?,
        ) {
            (None, None) => Err(Error::InvalidPayload),
            (None, Some(e)) => Ok(Self::Endpoint(e)),
            (Some(k), None) => Ok(Self::Key(k)),
            (Some(k), Some(e)) => Ok(Self::KeyAndEndpoint(k, e)),
        }
    }
}

/// Handles rendering the settings page.
pub async fn settings_handler(
    HxRequest(is_hx_request): HxRequest,
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let caller_user = user;
    let caller_user_id = caller_user.id;
    let toast = ToastCtx::<AuthenticatedState>::new(&state, caller_user_id, &messages);

    let settings = match UserSettingDetails::get(&state.mm, caller_user_id).await {
        Ok(settings) => settings,
        Err(err) => {
            error!(?caller_user_id, ?err, "Error fetching user settings");
            toast
                .error(&messages.toast_users_fetch_settings_failed())
                .await;
            return Error::Database.into_response();
        }
    };

    let categories = match fetch_categories_keywords(&state, caller_user_id, &messages).await {
        Ok((categories, _)) => categories
            .into_iter()
            .filter(|c| c.name != "uncategorized")
            .collect::<Vec<_>>(),
        Err(err) => {
            error!(?caller_user_id, ?err, "Error fetching categories");
            toast
                .error(&messages.toast_settings_fetch_categories_failed())
                .await;
            return Error::Database.into_response();
        }
    };

    let languages = match Language::get_all(&state.mm).await {
        Ok(l) => l,
        Err(err) => {
            error!(?caller_user_id, ?err, "Error fetching languages");
            toast
                .error(&messages.toast_settings_fetch_languages_failed())
                .await;
            return Error::Database.into_response();
        }
    };

    let config = state.config.read().await;
    let is_admin = caller_user.is_admin;

    let users = if is_admin {
        User::all(&state.mm).await.ok()
    } else {
        None
    };

    let email_config = if config.states.demo == DemoState::On {
        &email::Config {
            smtp_host: "smtp.gmail.com".into(),
            smtp_port: 587,
            smtp_username: "demo@demo.com".into(),
            smtp_password: "demo-password".into(),
            smtp_from_email: "demo@demo.com".into(),
        }
    } else {
        email::email_config()
    };

    templates::settings::settings(
        &Data {
            is_admin,
            is_authenticated: true,
            states: config.states.clone(),
            is_hx_request,
            // TODO: Populate AboutData with good values.
            about: AboutData::new(false, false, DateTime::default(), DateTime::default()),
            ..Default::default()
        },
        users,
        &settings,
        &categories,
        &languages,
        &SettingsForView {
            states: config.states.clone(),
            email: EmailSettingsForView {
                email_admin: email_config.smtp_from_email.clone(),
                host: email_config.smtp_host.clone(),
                username: email_config.smtp_username.clone(),
                is_connected: state.email_service.is_some_and(|s| s.is_connected),
            },
            azure_di_key: String::new(),
            azure_di_endpoint: String::new(),
        },
        &messages,
    )
    .into_response()
}

/// Handles exporting data for the target user.
pub async fn export_data_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    HxCurrentUrl(hx_current_url): HxCurrentUrl,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    let recipes = match Recipe::all(&state.mm, user.id).await {
        Ok(recipes) => recipes,
        Err(err) => {
            error!(user = ?user.id, ?err, "Failed to retrieve recipes");
            toast.error(&messages.toast_recipes_fetch_failed()).await;
            return Error::Database.into_response();
        }
    };

    if recipes.is_empty() {
        toast.warning(&messages.toast_recipes_none_found()).await;
        return StatusCode::NOT_FOUND.into_response();
    }

    let current_url = hx_current_url.map_or_else(
        || "/".into(),
        |u| {
            format!(
                "{}://{}{}",
                u.scheme_str().unwrap_or_default(),
                u.host().unwrap_or_default(),
                u.port().map_or_default(|p| format!(":{p}"))
            )
        },
    );

    templates::settings::dialogs::render_export_data_dialog_recipes(
        &current_url,
        recipes,
        &messages,
    )
    .into_response()
}

/// Handles exporting data for the target user.
pub async fn export_data_post_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    axum_extra::extract::Form(payload): axum_extra::extract::Form<ExportDataPayload>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    if payload.recipe_ids.is_empty() {
        toast
            .warning(&messages.toast_recipes_none_selected_export())
            .await;
        return StatusCode::BAD_REQUEST.into_response();
    }

    let recipes = match Recipe::get_many(&state.mm, user.id, &payload.recipe_ids).await {
        Ok(r) => r,
        Err(err) => {
            error!(user = ?user.id, ?payload, ?err, "Failed to fetch recipes");
            toast.error(&messages.toast_recipes_fetch_failed()).await;
            return Error::Database.into_response();
        }
    };

    if recipes.is_empty() {
        toast.error(&messages.toast_recipes_fetch_failed()).await;
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let options = export_options(&state, user.id, &messages)
        .await
        .unwrap_or_default();

    let data = ExportData::new(
        payload.r#type,
        recipes,
        &state.data_dir.images.root,
        options,
    );

    let file_path = match data.export().await {
        Ok(file) => file,
        Err(err) => {
            error!(user = ?user.id, ?err, "Failed to export recipes");
            toast.error(&messages.toast_recipes_export_failed()).await;
            return Error::Fs.into_response();
        }
    };

    let token = Uuid::new_v4();
    let dl_c = DownloadForCreate::new(user.id, token, &file_path);

    if let Err(err) = Download::create(&state.mm, dl_c).await {
        error!(user = ?user.id, ?err, "Failed to create download");
        toast.error(&messages.toast_export_data_failed()).await;
        return Error::Database.into_response();
    }

    match Response::builder()
        .header(
            HX_TRIGGER,
            json!({
                "downloadReady": {
                    "url": format!("/download?token={}", token)
                }
            })
            .to_string(),
        )
        .body(Body::empty())
    {
        Ok(res) => res,
        Err(err) => {
            error!(user = ?user.id, ?err, "Failed to create response");
            toast.error(&messages.toast_export_data_failed()).await;
            Error::Fs.into_response()
        }
    }
}

/// Handles setting the default language for the target user.
pub async fn language_post_handler(
    cookies: Cookies,
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(form): Form<LanguagePayload>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    match user.update_language(&state.mm, form.locale).await {
        Ok(locale) => {
            set_language_cookie(&cookies, &locale, state.config.read().await.is_env_prod());

            (
                StatusCode::NO_CONTENT,
                [(HeaderName::from_static("hx-trigger"), "language-changed")],
            )
                .into_response()
        }
        Err(err) => {
            error!(?form, user = ?user.id, ?err, "Error updating language");
            toast
                .error(&messages.toast_settings_update_language_failed())
                .await;
            Error::Database.into_response()
        }
    }
}

/// Handles adding an API key for the caller.
pub async fn providers_api_keys_post_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(form): Form<ProviderCredentialsForm>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    let endpoint = form.endpoint.map(|s| s.to_string());
    let Ok(credentials) = ProviderCredentials::parse(form.key, endpoint) else {
        toast.error(&messages.toast_payload_empty()).await;
        return Error::InvalidPayload.into_response();
    };

    let (mm, secrets, id) = (&state.mm, &state.secrets, form.provider_id);

    let Ok(mut conn) = mm.pool.get().await else {
        toast
            .error(&messages.toast_failed_get_database_connection())
            .await;
        return Error::Database.into_response();
    };

    let res = match credentials {
        ProviderCredentials::Endpoint(endpoint) => {
            user.configure_api_provider_with_endpoint(&mut conn, id, &endpoint)
                .await
        }
        ProviderCredentials::Key(key) => {
            user.configure_api_provider_with_key(&mut conn, secrets, id, &key)
                .await
        }
        ProviderCredentials::KeyAndEndpoint(key, endpoint) => {
            user.configure_api_provider_with_key_and_endpoint(
                &mut conn, secrets, id, &key, &endpoint,
            )
            .await
        }
    };
    drop(conn);

    if let Err(err) = res {
        error!(?err, ?user, provider = %id, "Failed to insert provider credentials");
        toast
            .error(&messages.toast_settings_insert_provider_credentials_failed())
            .await;
        return Error::Database.into_response();
    }

    toast.success(&messages.toast_add_provider_success()).await;

    let mut res = render_ai_providers_config(&messages, &toast, &state, user).await;
    *res.status_mut() = StatusCode::CREATED;
    res
}

/// Handles deleting the provider's credentials associated with the caller.
pub async fn providers_api_keys_delete_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    axum::extract::Path(provider_id): axum::extract::Path<i64>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    let Ok(mut conn) = state.mm.pool.get().await else {
        toast
            .error(&messages.toast_failed_get_database_connection())
            .await;
        return Error::Database.into_response();
    };

    match user.delete_provider(&mut conn, provider_id).await {
        Ok(()) => {
            drop(conn);

            toast
                .success(&messages.toast_delete_provider_success())
                .await;

            render_ai_providers_config(&messages, &toast, &state, user).await
        }
        Err(err) => {
            error!(?err, user = %user.id, "Failed to delete the user's AI providers");
            toast
                .error(&messages.toast_settings_failed_delete_provider())
                .await;
            Error::Database.into_response()
        }
    }
}

/// Handles updating the provider's credentials.
pub async fn providers_api_keys_put_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    axum::extract::Path(provider_id): axum::extract::Path<i64>,
    State(state): State<AppState>,
    Form(form): Form<ProviderCredentialsForm>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    let endpoint = form.endpoint.map(|s| s.to_string());
    let Ok(credentials) = ProviderCredentials::parse(form.key, endpoint) else {
        toast.error(&messages.toast_payload_empty()).await;
        return Error::InvalidPayload.into_response();
    };

    let (mm, secrets, id) = (&state.mm, &state.secrets, provider_id);

    let res = match credentials {
        ProviderCredentials::Endpoint(endpoint) => {
            user.reconfigure_api_provider_with_endpoint(mm, id, &endpoint)
                .await
        }

        ProviderCredentials::Key(key) => {
            user.reconfigure_api_provider_with_key(mm, secrets, id, &key)
                .await
        }

        ProviderCredentials::KeyAndEndpoint(key, endpoint) => {
            user.reconfigure_api_provider_with_key_and_endpoint(mm, secrets, id, &key, &endpoint)
                .await
        }
    };

    let body = match res {
        Ok(any) => {
            toast.success(&messages.provider_reconfigured()).await;

            match any {
                AnyProviderCredentials::ApiKeyOnly(creds) => {
                    templates::settings::connections::render_provider_credentials_key_only(
                        &messages,
                        id,
                        &creds.api_key.as_ref().unwrap().key_hint,
                    )
                    .into_response()
                }
                AnyProviderCredentials::EndpointOnly(creds) => {
                    templates::settings::connections::render_provider_credentials_endpoint_only(
                        &messages,
                        id,
                        creds.endpoint.as_deref().unwrap(),
                    )
                    .into_response()
                }
                AnyProviderCredentials::ApiKeyAndEndpoint(creds) => {
                    templates::settings::connections::render_provider_credentials_key_and_endpoint(
                        &messages,
                        id,
                        &creds.api_key.as_ref().unwrap().key_hint,
                        creds.endpoint.as_deref().unwrap(),
                    )
                    .into_response()
                }
            }
        }
        Err(err) => {
            error!(?err, ?user, provider = %id, "Failed to update provider credentials");
            toast
                .error(&messages.toast_settings_edit_provider_credentials_failed())
                .await;
            Error::Database.into_response()
        }
    };

    let trigger = json!({
        "provider-saved": {
            "id": id
        }
    });
    ([(HX_TRIGGER_AFTER_SETTLE, trigger.to_string())], body).into_response()
}

/// Handles testing the connection of a provider the user set up.
pub async fn providers_api_keys_test_connection_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    axum::extract::Path(provider_id): axum::extract::Path<i64>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);
    let env = state.config.read().await.states.app_env;

    match user
        .fetch_provider(&state.mm, &ProviderCategory::Ai, provider_id)
        .await
    {
        Ok((owner_id, provider)) => match env {
            AppEnvState::Dev | AppEnvState::Prod => {
                match RealAiClient::new(&provider, &state.secrets, owner_id).await {
                    Ok(_) => StatusCode::NO_CONTENT.into_response(),
                    Err(err) => {
                        error!(?err, user_id = %user.id, "Failed to initialise AI client");
                        toast.error(&messages.ai_failed_client_init()).await;
                        Error::FailFetch.into_response()
                    }
                }
            }
            AppEnvState::Test => StatusCode::NO_CONTENT.into_response(),
        },
        Err(err) => {
            error!(?err, user_id = %user.id, "Failed to fetch AI provider");
            toast.error(&messages.failed_fetch_user_provider()).await;
            Error::FailFetch.into_response()
        }
    }
}

/// Handles setting the 'Use the providers admin credentials for all users' setting.
pub async fn providers_use_admin_credentials_post_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(form): Form<UseAdminCredentialsPayload>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    if !user.is_admin {
        toast.warning(&messages.admin_only()).await;
        return Error::AdminOnly.into_response();
    }

    if let Err(err) = user
        .update_use_admin_credentials_providers(
            &state.mm,
            form.apply_for_all.is_some_and(|s| &s == "on"),
        )
        .await
    {
        error!(user = ?user.id, ?err, "Error updating use admin credentials");
        toast.error(&messages.toast_bold_ingredients_failed()).await;
        return Error::Database.into_response();
    }

    StatusCode::NO_CONTENT.into_response()
}

/// Handles setting the bold ingredients preference for the target user.
pub async fn set_bold_ingredients_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(form): Form<BoldIngredientsPayload>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    if let Err(err) = user
        .update_bold_ingredients(
            &state.mm,
            form.is_bold_ingredients.is_some_and(|s| &s == "on"),
        )
        .await
    {
        error!(user = ?user.id, ?err, "Error updating set bold ingredients");
        toast.error(&messages.toast_bold_ingredients_failed()).await;
        return Error::Database.into_response();
    }

    StatusCode::NO_CONTENT.into_response()
}

/// Handles setting the nutrition source for the target user.
pub async fn set_nutrition_source_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(payload): Form<NutritionSourcePayload>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    let Ok(source) = payload.nutrition_source.parse::<NutritionDataSource>() else {
        error!(
            payload = payload.nutrition_source,
            "Invalid nutrition source"
        );
        toast
            .error(&messages.toast_settings_invalid_nutrition_source(&payload.nutrition_source))
            .await;
        return Error::InvalidPayload.into_response();
    };

    if let Err(err) = source.save(&state.mm, user.id).await {
        error!(user = ?user.id, ?err, "Error saving selected nutrition source");
        toast
            .error(&messages.toast_settings_save_nutrition_source_failed())
            .await;
        return Error::Database.into_response();
    }

    (StatusCode::NO_CONTENT, "").into_response()
}

/// Handles setting the paper size for the target user.
pub async fn set_paper_size_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(form): Form<PaperSizeForm>,
) -> impl IntoResponse {
    if let Err(err) = user.update_paper_size(&state.mm, form.paper_size).await {
        let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);
        error!(user = ?user.id, ?err, "Error updating paper size");
        toast
            .error(&messages.toast_settings_update_paper_size_failed())
            .await;
        return Error::Database.into_response();
    }

    ().into_response()
}

/// Handles setting the default theme for the target user.
pub async fn set_default_theme_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(payload): Form<ThemePayload>,
) -> impl IntoResponse {
    handle_theme_request(
        user,
        state,
        payload,
        |theme, mm, user_id| async move { theme.save_default(&mm, user_id).await },
        &messages,
    )
    .await
    .into_response()
}

/// Handles setting the selected theme for the target user.
pub async fn set_selected_theme_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(payload): Form<ThemePayload>,
) -> impl IntoResponse {
    handle_theme_request(
        user,
        state,
        payload,
        |theme, mm, user_id| async move { theme.save_selected(&mm, user_id).await },
        &messages,
    )
    .await
}

/// Handles setting the selected timezone for the target user.
pub async fn set_selected_timezone_handler(
    RequireAuth(user): RequireAuth,
    RequestLanguage(messages): RequestLanguage<Messages>,
    State(state): State<AppState>,
    Form(payload): Form<TzPayload>,
) -> impl IntoResponse {
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);

    match user.update_timezone(&state.mm, &payload.tz).await {
        Ok(()) => ().into_response(),
        Err(models::Error::Time) => {
            error!(tz = ?payload.tz, "Selected tz is invalid");
            toast
                .error(&messages.toast_settings_invalid_timezone())
                .await;
            Error::InvalidPayload.into_response()
        }
        Err(err) => {
            error!(user = ?user.id, ?err, "Error updating timezone");
            toast
                .error(&messages.toast_settings_update_timezone_failed())
                .await;
            Error::Database.into_response()
        }
    }
}

async fn handle_theme_request<F, Fut>(
    user: User,
    state: AppState,
    payload: ThemePayload,
    save_operation: F,
    messages: &Messages,
) -> impl IntoResponse + use<F, Fut>
where
    F: FnOnce(Theme, ModelManager, Uuid) -> Fut,
    Fut: Future<Output = Result<(), models::Error>> + Send,
{
    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, messages);

    let Ok(theme) = payload.theme.parse::<Theme>() else {
        error!(theme = payload.theme, "Invalid theme");
        toast
            .error(&messages.toast_settings_invalid_theme(&payload.theme))
            .await;
        return Error::InvalidPayload.into_response();
    };

    if let Err(err) = save_operation(theme, state.mm.clone(), user.id).await {
        error!(user = ?user.id, ?err, "Error saving selected theme");
        toast
            .error(&messages.toast_settings_update_theme_failed())
            .await;
        return Error::Database.into_response();
    }

    (StatusCode::NO_CONTENT, "").into_response()
}
