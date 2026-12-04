use std::{collections::BTreeMap, fmt, marker::PhantomData};

use zeroize::{Zeroize, ZeroizeOnDrop};

use support::states::InitialState;

use crate::types::NonEmptyString;

/// Providers that have been set up, keyed by provider and mapped to their credentials.
pub type ConfigureProviders = BTreeMap<Provider, AnyProviderCredentials>;

/// Providers that have not yet been set up.
pub type UnconfiguredProviders = Vec<Provider>;

/// The categories of API providers supported by the application.
pub enum ProviderCategory {
    Ai,
}

impl ProviderCategory {
    /// Returns the lowercase string identifier for this category.
    pub const fn as_str(&self) -> &str {
        match self {
            Self::Ai => "ai",
        }
    }
}

/// An AI provider that is supported by the application.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SupportedProvider {
    Anthropic,
    DeepSeek,
    Fireworks,
    Gemini,
    GitHubCopilot,
    LlamaCpp,
    Ollama,
    OllamaCloud,
    Omlx,
    OpenAI,
    Together,
    Xai,
}

/// Pieces of information a provider needs in order to be configured.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum CredentialComponents {
    ApiKeyOnly,
    EndpointOnly,
    ApiKeyAndEndpoint,
}

impl From<&str> for SupportedProvider {
    fn from(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "anthropic" => Self::Anthropic,
            "deepseek" => Self::DeepSeek,
            "fireworks" => Self::Fireworks,
            "gemini" => Self::Gemini,
            "github copilot" => Self::GitHubCopilot,
            "llama.cpp" => Self::LlamaCpp,
            "ollama" => Self::Ollama,
            "ollama cloud" => Self::OllamaCloud,
            "omlx" => Self::Omlx,
            "openai" => Self::OpenAI,
            "together" => Self::Together,
            "xai" => Self::Xai,
            _ => unreachable!(
                "all providers from the `api_providers` should be covered, not covered '{name}'"
            ),
        }
    }
}

impl SupportedProvider {
    /// Returns which credentials this provider needs.
    pub const fn credential_components(&self) -> CredentialComponents {
        match self {
            Self::Anthropic
            | Self::DeepSeek
            | Self::Fireworks
            | Self::Gemini
            | Self::GitHubCopilot
            | Self::OllamaCloud
            | Self::OpenAI
            | Self::Together
            | Self::Xai => CredentialComponents::ApiKeyOnly,
            Self::LlamaCpp | Self::Ollama => CredentialComponents::EndpointOnly,
            Self::Omlx => CredentialComponents::ApiKeyAndEndpoint,
        }
    }
}

impl fmt::Display for SupportedProvider {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            Self::Anthropic => "Anthropic",
            Self::DeepSeek => "DeepSeek",
            Self::Fireworks => "Fireworks",
            Self::Gemini => "Gemini",
            Self::GitHubCopilot => "GitHub Copilot",
            Self::LlamaCpp => "llama.cpp",
            Self::Ollama => "Ollama",
            Self::OllamaCloud => "Ollama Cloud",
            Self::Omlx => "OMLX",
            Self::OpenAI => "OpenAI",
            Self::Together => "Together",
            Self::Xai => "xAI",
        };
        write!(f, "{name}")
    }
}

/// Identifies an API provider.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Provider {
    id: i64,
    name: SupportedProvider,
}

impl Provider {
    /// Creates a new instance of `Provider`.
    pub fn new(id: i64, name: &str) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }

    /// Returns the provider's id.
    pub const fn id(&self) -> i64 {
        self.id
    }

    /// Returns the provider's name.
    pub fn name(&self) -> String {
        self.name.to_string()
    }

    /// Returns the credential components of the provider.
    pub const fn credential_components(&self) -> CredentialComponents {
        self.name.credential_components()
    }
}

/// Marker type for the `ProviderCredentialsState` API when only an API key is defined.
#[derive(Debug)]
pub struct ApiKeyOnlyState;

/// Marker type for the `ProviderCredentialsState` API when only an endpoint key is defined.
#[derive(Debug)]
pub struct EndpointOnlyState;

/// Marker type for the `ProviderCredentialsState` API when both the api key and endpoint are defined.
#[derive(Debug)]
pub struct ApiKeyAndEndpointState;

/// Marker trait for the states a provider credentials can be in.
pub trait ProviderCredentialsState {}
impl ProviderCredentialsState for InitialState {}
impl ProviderCredentialsState for ApiKeyOnlyState {}
impl ProviderCredentialsState for EndpointOnlyState {}
impl ProviderCredentialsState for ApiKeyAndEndpointState {}

/// A wrapper around [`ProviderCredentials`] in any of its valid states.
///
/// Secrets are zeroized on drop by the inner [`ProviderCredentials`].
#[derive(Debug)]
pub enum AnyProviderCredentials {
    ApiKeyOnly(ProviderCredentials<ApiKeyOnlyState>),
    EndpointOnly(ProviderCredentials<EndpointOnlyState>),
    ApiKeyAndEndpoint(ProviderCredentials<ApiKeyAndEndpointState>),
}

/// Credentials for an AI provider, tracked with the type-state pattern.
#[derive(Zeroize, ZeroizeOnDrop)]
#[zeroize(bound = "")]
pub struct ProviderCredentials<S: ProviderCredentialsState> {
    pub api_key: Option<String>,
    pub endpoint: Option<String>,
    #[zeroize(skip)]
    marker: PhantomData<S>,
}

impl<S: ProviderCredentialsState> std::fmt::Debug for ProviderCredentials<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderCredentials")
            .field("api_key", &self.api_key.as_ref().map(|_| "[REDACTED]"))
            .field("endpoint", &self.endpoint)
            .finish()
    }
}

impl ProviderCredentials<InitialState> {
    /// Creates credentials that contain only an API key.
    pub fn new_api_key(key: &NonEmptyString) -> ProviderCredentials<ApiKeyOnlyState> {
        ProviderCredentials {
            api_key: Some(key.as_ref().to_string()),
            endpoint: None,
            marker: PhantomData,
        }
    }

    /// Creates credentials that contain only an endpoint.
    pub fn new_endpoint(endpoint: &NonEmptyString) -> ProviderCredentials<EndpointOnlyState> {
        ProviderCredentials {
            api_key: None,
            endpoint: Some(endpoint.as_ref().to_string()),
            marker: PhantomData,
        }
    }

    /// Creates credentials that contain both an API key and an endpoint.
    pub fn new_api_key_and_endpoint(
        key: &NonEmptyString,
        endpoint: &NonEmptyString,
    ) -> ProviderCredentials<ApiKeyAndEndpointState> {
        ProviderCredentials {
            api_key: Some(key.as_ref().to_string()),
            endpoint: Some(endpoint.as_ref().to_string()),
            marker: PhantomData,
        }
    }
}

impl From<ProviderCredentials<ApiKeyOnlyState>> for AnyProviderCredentials {
    fn from(value: ProviderCredentials<ApiKeyOnlyState>) -> Self {
        Self::ApiKeyOnly(value)
    }
}

impl From<ProviderCredentials<EndpointOnlyState>> for AnyProviderCredentials {
    fn from(value: ProviderCredentials<EndpointOnlyState>) -> Self {
        Self::EndpointOnly(value)
    }
}

impl From<ProviderCredentials<ApiKeyAndEndpointState>> for AnyProviderCredentials {
    fn from(value: ProviderCredentials<ApiKeyAndEndpointState>) -> Self {
        Self::ApiKeyAndEndpoint(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod provider_credentials {
        use std::assert_matches;

        use super::*;

        #[test]
        fn test_api_key_only() {
            let key = NonEmptyString::try_from("hello").unwrap();

            let got = ProviderCredentials::new_api_key(&key);

            assert_eq!(got.api_key, Some("hello".to_string()));
            assert_eq!(got.endpoint, None);
            let any: AnyProviderCredentials = got.into();
            assert_matches!(any, AnyProviderCredentials::ApiKeyOnly(_));
        }

        #[test]
        fn test_endpoint_only() {
            let endpoint = NonEmptyString::try_from("http://localhost:11434/api").unwrap();

            let got = ProviderCredentials::new_endpoint(&endpoint);

            assert_eq!(got.api_key, None);
            assert_eq!(got.endpoint, Some("http://localhost:11434/api".to_string()));
            let any: AnyProviderCredentials = got.into();
            assert_matches!(any, AnyProviderCredentials::EndpointOnly(_));
        }

        #[test]
        fn test_api_key_and_endpoint() {
            let key = NonEmptyString::try_from("hello").unwrap();
            let endpoint = NonEmptyString::try_from("http://localhost:11434/api").unwrap();

            let got = ProviderCredentials::new_api_key_and_endpoint(&key, &endpoint);

            assert_eq!(got.api_key, Some("hello".to_string()));
            assert_eq!(got.endpoint, Some("http://localhost:11434/api".to_string()));
            let any: AnyProviderCredentials = got.into();
            assert_matches!(any, AnyProviderCredentials::ApiKeyAndEndpoint(_));
        }
    }

    #[test]
    fn test_api_category_str() {
        let got = ProviderCategory::Ai.as_str();

        assert_eq!(got, "ai");
    }

    #[test]
    fn test_display_round_trips_through_from_str_supported_provider() {
        for provider in [
            SupportedProvider::Anthropic,
            SupportedProvider::DeepSeek,
            SupportedProvider::Fireworks,
            SupportedProvider::Gemini,
            SupportedProvider::GitHubCopilot,
            SupportedProvider::LlamaCpp,
            SupportedProvider::Ollama,
            SupportedProvider::OllamaCloud,
            SupportedProvider::Omlx,
            SupportedProvider::OpenAI,
            SupportedProvider::Together,
            SupportedProvider::Xai,
        ] {
            let name = provider.to_string();

            assert_eq!(
                SupportedProvider::from(name.as_str()),
                provider,
                "name: {name}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "not covered 'OpenSI'")]
    fn test_map_unknown_provider_str_to_supported_provider() {
        let _ = SupportedProvider::from("OpenSI");
    }
}
