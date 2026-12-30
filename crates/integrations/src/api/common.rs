use std::fmt;

use uuid::Uuid;
use wreq::header::{AUTHORIZATION, HeaderMap, HeaderValue};

use crate::{Error, Result};

pub type FailedRecipes = Vec<(Uuid, Error)>;

/// Maximum number of retry attempts for fetching a single recipe.
pub const MAX_RETRY_ATTEMPTS: usize = 3;

/// The login details for a user account on a remote service.
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl Credentials {
    /// Creates a new set of credentials.
    pub const fn new(username: String, password: String) -> Self {
        Self { username, password }
    }
}

/// Assembles a token header for authentication.
pub fn assemble_token_header(auth_type: &AuthType, token: &str) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(&format!("{auth_type} {token}"))
            .map_err(|err| Error::ApiError(format!("Invalid token: {err}")))?,
    );
    Ok(headers)
}

/// The HTTP authentication scheme used to authorize requests.
pub enum AuthType {
    /// HTTP Basic authentication, using a username and password.
    Basic,
    /// Bearer authentication, using an access token.
    Bearer,
}

impl fmt::Display for AuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Basic => "Basic",
                Self::Bearer => "Bearer",
            }
        )
    }
}
