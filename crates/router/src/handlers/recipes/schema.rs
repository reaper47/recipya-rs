use axum::Json;

use crate::{Result, middleware::mw_auth::RequireAuth};

/// Handles the recipe schema endpoint.
pub async fn recipe_schema_handler(RequireAuth(_): RequireAuth) -> Result<Json<serde_json::Value>> {
    Ok(Json(schema_org::Recipe::schema()))
}
