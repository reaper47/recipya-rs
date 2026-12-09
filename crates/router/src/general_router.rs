use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware::from_fn_with_state;
use axum::routing::{delete, get, post};

use app::state::AppState;

use crate::handlers::general as h;
use crate::middleware::mw_auth::mw_refresh_token;

/// Defines the routes for general endpoints of the web application.
pub fn general_routes(state: &AppState) -> Router<AppState> {
    let routes_with_refresh_mw = Router::new()
        .route("/", get(h::index_handler))
        .route("/download", get(h::download_handler))
        .route("/fetch", get(h::fetch_handler))
        .route("/paper-sizes", get(h::paper_sizes_handler))
        .route("/providers/ai", get(h::providers_ai_handler))
        .route(
            "/providers/api-keys",
            post(h::providers_api_keys_post_handler),
        )
        .route(
            "/providers/api-keys/{provider_id}",
            delete(h::providers_api_keys_delete_handler).put(h::providers_api_keys_put_handler),
        )
        .route("/search-suggestions", get(h::search_suggestions_handler))
        .route("/sse", get(h::sse_handler))
        .route(
            "/upload/note-image",
            post(h::upload_note_image).layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        )
        .route("/user-initials", get(h::user_initials_handler))
        .layer(from_fn_with_state(state.clone(), mw_refresh_token));

    Router::new()
        .route("/health/live", get(h::health_live_handler))
        .route("/health/ready", get(h::health_ready_handler))
        .merge(routes_with_refresh_mw)
}
