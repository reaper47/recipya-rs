use url::Url;

use crate::{Error, Result};

/// The base URL of the server.
#[derive(Clone)]
pub struct Host(String);

impl Host {
    /// Creates a new `Host` instance.
    pub fn new(base_url: impl Into<String>) -> Self {
        let mut host = base_url.into();
        if host.ends_with('/') {
            host.pop();
        }
        Self(host)
    }

    /// Assembles the URL to fetch a login token.
    pub fn login_url(&self) -> Result<Url> {
        let url = format!("{}/api-token-auth/", self.0);
        Url::parse(&url).map_err(|_| Error::InvalidUrl(url))
    }

    /// Assembles the URL to fetch recipes.
    pub fn recipes_url(&self) -> Result<Url> {
        let url = format!("{}/api/recipe/", self.0);
        Url::parse(&url).map_err(|_| Error::InvalidUrl(url))
    }

    /// Assembles the URL to fetch a recipe.
    pub fn recipe_url(&self, id: u32) -> Result<Url> {
        let url = format!("{}/api/recipe/{}/", self.0, id);
        Url::parse(&url).map_err(|_| Error::InvalidUrl(url))
    }
}
