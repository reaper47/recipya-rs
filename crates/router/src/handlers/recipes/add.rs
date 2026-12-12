mod import_api;
mod import_app;
mod import_preview;
mod manual;
mod raw;
mod website;

use std::sync::Arc;

pub use import_api::*;
pub use import_app::*;
pub use import_preview::*;
pub use manual::*;
pub use raw::*;
pub use website::*;

use axum::{
    extract::{OriginalUri, State},
    response::IntoResponse,
};
use axum_htmx::HxRequest;
use fluent_static::support::axum::RequestLanguage;
use tracing::error;

use ai::{
    client::{AiClient, MockAiClient, RealAiClient},
    provider::ProviderCategory,
};
use app::{message::ToastCtx, state::AppState};
use config::{AppEnvState, States};
use models::data::{AiData, Data};
use support::states::AuthenticatedState;

use crate::{Error, Result, handlers::get_settings, middleware::mw_auth::RequireAuth};

/// Handles the add recipe page.
pub async fn add_recipes_handler(
    HxRequest(is_hx_request): HxRequest,
    OriginalUri(uri): OriginalUri,
    RequestLanguage(messages): RequestLanguage<l10n::Messages>,
    RequireAuth(user): RequireAuth,
    State(state): State<AppState>,
) -> Result<impl IntoResponse> {
    let settings = get_settings(&state, user.id, &messages).await?;

    Ok(templates::recipes::add_page(
        uri.path(),
        &Data {
            is_admin: user.is_admin,
            is_authenticated: true,
            states: States {
                autologin: state.config.read().await.states.autologin,
                ..Default::default()
            },
            is_hx_request,
            ..Default::default()
        },
        &messages,
        &settings,
    )
    .into_response())
}

/// Handles rendering the content of the digitise recipes dialog's AI tab.
pub async fn digitise_dialog_content_handler(
    RequestLanguage(messages): RequestLanguage<l10n::Messages>,
    RequireAuth(user): RequireAuth,
    State(state): State<AppState>,
) -> Result<impl IntoResponse> {
    let env = state.config.read().await.states.app_env;
    let (owner_id, (providers, _)) = user.api_providers(&state.mm, &ProviderCategory::Ai).await?;

    let ai_client: Arc<dyn AiClient> = match env {
        AppEnvState::Dev | AppEnvState::Prod => {
            match RealAiClient::new(&providers, &state.secrets, owner_id).await {
                Ok(c) => Arc::new(c),
                Err(err) => {
                    let toast = ToastCtx::<AuthenticatedState>::new(&state, user.id, &messages);
                    error!(?err, user_id = %user.id, "Failed to initialise AI client");
                    toast.error(&messages.ai_failed_client_init()).await;
                    return Err(Error::FailFetch);
                }
            }
        }
        AppEnvState::Test => Arc::new(MockAiClient::new(&providers)),
    };

    Ok(templates::recipes::render_digitise_dialog_content(
        &messages,
        &AiData {
            configured_providers: ai_client.models(),
        },
    ))
}
