mod digitise;
mod import_api;
mod import_app;
mod import_preview;
mod manual;
mod raw;
mod website;

pub use digitise::*;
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

use app::state::AppState;
use config::States;
use models::data::{AiData, Data};

use crate::{
    Result,
    handlers::{get_settings, recipes::common::new_ai_client},
    middleware::mw_auth::RequireAuth,
};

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
    let ai_client = new_ai_client(&state, &user, &messages).await?;

    Ok(templates::recipes::render_digitise_dialog_content(
        &messages,
        &AiData {
            configured_providers: ai_client.models(),
        },
    ))
}
