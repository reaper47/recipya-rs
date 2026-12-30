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

    /// Assembles the URL to fetch recipes.
    pub fn recipes_url(&self) -> Result<Url> {
        let url = format!("{}/apps/cookbook/api/v1/recipes", self.0);
        Url::parse(&url).map_err(|_| Error::InvalidUrl(url))
    }

    /// Assembles the URL to fetch the details of a recipe.
    pub fn recipe_url(&self, id: &str) -> Result<Url> {
        let url = format!("{}/apps/cookbook/api/v1/recipes/{id}", self.0);
        Url::parse(&url).map_err(|_| Error::InvalidUrl(url))
    }

    /// Assembles the URL to fetch the main image of a recipes.
    pub fn recipe_image_url(&self, id: &str) -> Result<Url> {
        let url = format!("{}/apps/cookbook/api/v1/recipes/{id}/image", self.0);
        Url::parse(&url).map_err(|_| Error::InvalidUrl(url))
    }
}
