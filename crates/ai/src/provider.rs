use std::{
    collections::{BTreeMap, HashMap, btree_map},
    fmt,
    marker::PhantomData,
    sync::LazyLock,
};

use futures::future::try_join_all;
use genai::{Client, adapter::AdapterKind};
use secrets::EncryptedPayload;
use zeroize::{Zeroize, ZeroizeOnDrop};

use support::{regexp::time::DATE_REGEX, states::InitialState, types::nonempty::NonEmptyString};

use crate::{Error, Result};

static EXLUCDED_MODELS: LazyLock<HashMap<SupportedProvider, &[&str]>> = LazyLock::new(|| {
    HashMap::from([
        (SupportedProvider::DeepSeek, &["deepseek-v4-pro"][..]),
        (
            SupportedProvider::Gemini,
            &[
                "lyria",
                "tts",
                "nano-banana",
                "omni",
                "transcribe",
                "preview",
                "gemini-2.5-computer-use-preview-10-2025",
                "gemini-2.5-pro",
                "gemini-2.5-flash",
                "gemini-2.5-flash-lite",
                "gemini-2.5-flash-image",
                "gemini-3-pro-image-preview",
                "gemini-3-pro-image",
                "gemini-3.1-flash-image-preview",
                "gemini-3.1-flash-image",
                "gemini-3.1-flash-lite-image",
                "gemini-4-helium",
                "gemini-robotics-er-2-preview",
                "antigravity-preview-05-2026",
                "antigravity-preview-09-2026",
                "antigravity-preview-latest",
                "deep-research-max-preview-04-2026",
                "gemini-3.1-pro-preview-customtools",
                "gemma-4-26b-a4b-it",
                "gemma-4-31b-it",
            ][..],
        ),
        (
            SupportedProvider::OpenAI,
            &[
                "tts",
                "audio",
                "embedding",
                "healthcare",
                "image",
                "live",
                "moderation",
                "realtime",
                "search-api",
                "transcribe",
                "whisper",
            ][..],
        ),
        (
            SupportedProvider::OllamaCloud,
            &[
                "beam",
                "clef",
                "deepseek-v4-pro",
                "gpt-oss",
                "nemotron",
                "ergo",
                "glm-5.2",
                "glm-5.3",
            ][..],
        ),
        (SupportedProvider::Xai, &["grok-imagine", "multi-agent"][..]),
    ])
});

/// Providers that have been set up, keyed by provider and mapped to their credentials.
pub struct ConfiguredProviders(BTreeMap<Provider, AnyProviderCredentials>);

/// Providers that have been set up, keyed by provider and mapped to their model names.
#[derive(Clone, Default)]
pub struct ConfiguredProvidersWithModels(BTreeMap<Provider, Vec<String>>);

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

impl ConfiguredProviders {
    /// Creates a new `ConfiguredProviders` from a map of providers to their credentials.
    pub const fn new(map: BTreeMap<Provider, AnyProviderCredentials>) -> Self {
        Self(map)
    }

    /// Returns `true` if no providers have been configured.
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns an iterator over the configured providers and their credentials.
    pub fn iter(&self) -> impl Iterator<Item = (&Provider, &AnyProviderCredentials)> {
        self.0.iter()
    }

    /// Returns the number of providers.
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Looks up the stored credentials for the provider matching the given adapter
    /// kind, comparing against the provider's lowercase name.
    pub fn find_encrypted_credentials(
        &self,
        kind: &AdapterKind,
    ) -> (Option<EncryptedPayload>, Option<&str>) {
        let name = kind.as_lower_str();
        let name = if name == "custom" && matches!(kind, AdapterKind::Custom(1)) {
            SupportedProvider::LlamaCpp.as_str_lowercase()
        } else {
            name
        };

        self.0
            .iter()
            .find_map(|(provider, creds)| {
                (provider.name().as_str_lowercase() == name).then_some(creds)
            })
            .map_or_else(
                || (None, None),
                |creds| match creds {
                    AnyProviderCredentials::ApiKeyOnly(ProviderCredentials {
                        api_key: Some(payload),
                        ..
                    }) => (Some(payload.clone()), None),
                    AnyProviderCredentials::EndpointOnly(ProviderCredentials {
                        endpoint: Some(endpoint),
                        ..
                    }) => (None, Some(endpoint.as_str())),
                    AnyProviderCredentials::ApiKeyAndEndpoint(ProviderCredentials {
                        api_key: Some(payload),
                        endpoint: Some(endpoint),
                        ..
                    }) => (Some(payload.clone()), Some(endpoint.as_str())),
                    _ => (None, None),
                },
            )
    }

    /// Removes and returns the first provider in the struct.
    pub fn pop_first(&mut self) -> Option<(Provider, AnyProviderCredentials)> {
        self.0.pop_first()
    }

    /// Converts the providers into a [`ConfiguredProvidersWithModels`] by fetching the available model names from each provider.
    pub async fn to_models(&self, client: &Client) -> Result<ConfiguredProvidersWithModels> {
        let models = try_join_all(self.0.keys().cloned().map(|provider| {
            let client = client.clone();
            let provider_name = provider.name().as_str_lowercase();

            async move {
                let Ok(kind) = provider.adapter_kind() else {
                    return Err(Error::FailResolveAdapterKind(provider_name.into()));
                };

                let mut models = client.all_model_names(kind, None).await?;
                skip_unused_models(&provider, &mut models);
                models.sort();

                Ok((provider, models))
            }
        }))
        .await?;

        Ok(ConfiguredProvidersWithModels(models.into_iter().collect()))
    }
}

impl IntoIterator for ConfiguredProviders {
    type Item = (Provider, AnyProviderCredentials);
    type IntoIter = btree_map::IntoIter<Provider, AnyProviderCredentials>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

fn skip_unused_models(provider: &Provider, models: &mut Vec<String>) {
    let provider_name = provider.name();
    let excluded = EXLUCDED_MODELS
        .get(provider_name)
        .copied()
        .unwrap_or_default();

    match provider_name {
        SupportedProvider::DeepSeek
        | SupportedProvider::Gemini
        | SupportedProvider::OllamaCloud
        | SupportedProvider::Xai => {
            models.retain(|m| {
                let id = m.as_str();
                !excluded.iter().any(|s| id.contains(s))
            });
        }
        SupportedProvider::OpenAI => {
            models.retain(|m| {
                let id = m.as_str();
                !excluded.iter().any(|s| id.contains(s)) && !DATE_REGEX.is_match(id)
            });
        }
        SupportedProvider::Anthropic
        | SupportedProvider::Fireworks
        | SupportedProvider::GitHubCopilot
        | SupportedProvider::LlamaCpp
        | SupportedProvider::Ollama
        | SupportedProvider::Omlx
        | SupportedProvider::Together => {}
    }
}

impl ConfiguredProvidersWithModels {
    /// Creates a new `ConfiguredProvidersWithModels` from a map of providers to
    /// the names of the models they offer.
    pub const fn new(map: BTreeMap<Provider, Vec<String>>) -> Self {
        Self(map)
    }

    /// Returns `true` if there are no providers in the collection.
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns an iterator over the configured providers and their model names.
    pub fn iter(&self) -> btree_map::Iter<'_, Provider, Vec<String>> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a ConfiguredProvidersWithModels {
    type Item = (&'a Provider, &'a Vec<String>);
    type IntoIter = btree_map::Iter<'a, Provider, Vec<String>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// An AI provider that is supported by the application.
#[derive(Default, Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum SupportedProvider {
    #[default]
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
            "github_copilot" | "github copilot" => Self::GitHubCopilot,
            "llama.cpp" => Self::LlamaCpp,
            "ollama" => Self::Ollama,
            "ollama_cloud" | "ollama cloud" => Self::OllamaCloud,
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
    /// Returns the string representation of `SupportedProvider`.
    pub fn as_str_lowercase(&self) -> &'static str {
        match self {
            Self::LlamaCpp => "llama.cpp",
            _ => self.adapter_kind().as_lower_str(),
        }
    }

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

    /// Returns the [`AdapterKind`] for the [`SupportedProvider`].
    pub const fn adapter_kind(&self) -> AdapterKind {
        match self {
            Self::Anthropic => AdapterKind::Anthropic,
            Self::DeepSeek => AdapterKind::DeepSeek,
            Self::Fireworks => AdapterKind::Fireworks,
            Self::Gemini => AdapterKind::Gemini,
            Self::GitHubCopilot => AdapterKind::GithubCopilot,
            Self::LlamaCpp => AdapterKind::Custom(1),
            Self::Ollama => AdapterKind::Ollama,
            Self::OllamaCloud => AdapterKind::OllamaCloud,
            Self::Omlx => AdapterKind::Omlx,
            Self::OpenAI => AdapterKind::OpenAI,
            Self::Together => AdapterKind::Together,
            Self::Xai => AdapterKind::Xai,
        }
    }

    /// Adjusts the model name with the adapter, if applicable.
    pub fn adjust_model(&self, model: &str) -> String {
        match self {
            Self::Anthropic
            | Self::DeepSeek
            | Self::Fireworks
            | Self::Gemini
            | Self::GitHubCopilot
            | Self::LlamaCpp
            | Self::Ollama
            | Self::Omlx
            | Self::OpenAI
            | Self::Together
            | Self::Xai => model.to_string(),
            Self::OllamaCloud => format!("ollama_cloud::{model}"),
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
        f.pad(name)
    }
}

/// Identifies an API provider.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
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
    pub const fn name(&self) -> &SupportedProvider {
        &self.name
    }

    /// Returns the credential components of the provider.
    pub const fn credential_components(&self) -> CredentialComponents {
        self.name.credential_components()
    }

    /// Returns the [`AdapterKind`] of the provider.
    pub fn adapter_kind(&self) -> Result<AdapterKind> {
        let supported_provider = self.name();
        let name = supported_provider.as_str_lowercase();
        let kind = if supported_provider == &SupportedProvider::LlamaCpp {
            AdapterKind::from_lower_str("genai_1")
        } else {
            AdapterKind::from_lower_str(name)
        }
        .ok_or_else(|| Error::FailResolveAdapterKind(name.into()))?;
        Ok(kind)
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
    pub api_key: Option<EncryptedPayload>,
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
    pub const fn new_api_key(
        key_payload: EncryptedPayload,
    ) -> ProviderCredentials<ApiKeyOnlyState> {
        ProviderCredentials {
            api_key: Some(key_payload),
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
        payload: EncryptedPayload,
        endpoint: &NonEmptyString,
    ) -> ProviderCredentials<ApiKeyAndEndpointState> {
        ProviderCredentials {
            api_key: Some(payload),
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
    use std::assert_matches;
    use std::str::FromStr;

    use super::*;

    fn all_supported_providers() -> ConfiguredProviders {
        ConfiguredProviders::new(BTreeMap::from([
            (
                Provider::new(1, SupportedProvider::Anthropic.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload(
                    "anthropic",
                ))),
            ),
            (
                Provider::new(2, SupportedProvider::DeepSeek.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload(
                    "deepseek",
                ))),
            ),
            (
                Provider::new(3, SupportedProvider::Fireworks.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload(
                    "fireworks",
                ))),
            ),
            (
                Provider::new(4, SupportedProvider::Gemini.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload("gemini"))),
            ),
            (
                Provider::new(5, SupportedProvider::GitHubCopilot.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload(
                    "githubcopilot",
                ))),
            ),
            (
                Provider::new(6, SupportedProvider::LlamaCpp.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_endpoint(
                    &llamacpp_endpoint(),
                )),
            ),
            (
                Provider::new(7, SupportedProvider::Ollama.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_endpoint(&ollama_endpoint())),
            ),
            (
                Provider::new(8, SupportedProvider::OllamaCloud.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload(
                    "ollamacloud",
                ))),
            ),
            (
                Provider::new(9, SupportedProvider::Omlx.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key_and_endpoint(
                    a_payload("omlx"),
                    &ollama_endpoint(),
                )),
            ),
            (
                Provider::new(10, SupportedProvider::OpenAI.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload("openai"))),
            ),
            (
                Provider::new(11, SupportedProvider::Together.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload(
                    "together",
                ))),
            ),
            (
                Provider::new(12, SupportedProvider::Xai.as_str_lowercase()),
                AnyProviderCredentials::from(ProviderCredentials::new_api_key(a_payload("xai"))),
            ),
        ]))
    }

    fn a_payload(plaintext: &str) -> EncryptedPayload {
        EncryptedPayload {
            nonce: vec![1, 2, 3, 4, 5],
            ciphertext: plaintext.to_string().as_bytes().to_vec(),
            key_version: 1,
            key_hint: "ello".to_string(),
        }
    }

    fn llamacpp_endpoint() -> NonEmptyString {
        NonEmptyString::from_str("http://localhost:8036/api").unwrap()
    }

    fn ollama_endpoint() -> NonEmptyString {
        NonEmptyString::from_str("http://localhost:11434").unwrap()
    }

    #[test]
    fn test_provider_adapter_kind_ok() -> Result<()> {
        for (provider, want) in [
            (
                Provider::new(1, SupportedProvider::Anthropic.as_str_lowercase()),
                AdapterKind::Anthropic,
            ),
            (
                Provider::new(2, SupportedProvider::DeepSeek.as_str_lowercase()),
                AdapterKind::DeepSeek,
            ),
            (
                Provider::new(3, SupportedProvider::Fireworks.as_str_lowercase()),
                AdapterKind::Fireworks,
            ),
            (
                Provider::new(4, SupportedProvider::Gemini.as_str_lowercase()),
                AdapterKind::Gemini,
            ),
            (
                Provider::new(5, SupportedProvider::GitHubCopilot.as_str_lowercase()),
                AdapterKind::GithubCopilot,
            ),
            (
                Provider::new(6, SupportedProvider::LlamaCpp.as_str_lowercase()),
                AdapterKind::Custom(1),
            ),
            (
                Provider::new(7, SupportedProvider::Ollama.as_str_lowercase()),
                AdapterKind::Ollama,
            ),
            (
                Provider::new(8, SupportedProvider::OllamaCloud.as_str_lowercase()),
                AdapterKind::OllamaCloud,
            ),
            (
                Provider::new(9, SupportedProvider::Omlx.as_str_lowercase()),
                AdapterKind::Omlx,
            ),
            (
                Provider::new(10, SupportedProvider::OpenAI.as_str_lowercase()),
                AdapterKind::OpenAI,
            ),
            (
                Provider::new(11, SupportedProvider::Together.as_str_lowercase()),
                AdapterKind::Together,
            ),
            (
                Provider::new(12, SupportedProvider::Xai.as_str_lowercase()),
                AdapterKind::Xai,
            ),
        ] {
            let got = provider.adapter_kind()?;

            assert_eq!(got, want);
        }
        Ok(())
    }

    mod provider_category {
        use super::*;

        #[test]
        fn test_api_category_str() {
            let got = ProviderCategory::Ai.as_str();

            assert_eq!(got, "ai");
        }
    }

    mod provider_credentials {
        use super::*;

        #[test]
        fn test_api_key_only() {
            let payload = a_payload("hello");

            let got = ProviderCredentials::new_api_key(payload.clone());

            assert_eq!(got.api_key, Some(payload));
            assert_eq!(got.endpoint, None);
            let any: AnyProviderCredentials = got.into();
            assert_matches!(any, AnyProviderCredentials::ApiKeyOnly(_));
        }

        #[test]
        fn test_endpoint_only() {
            let endpoint = NonEmptyString::from_str("http://localhost:11434/api").unwrap();

            let got = ProviderCredentials::new_endpoint(&endpoint);

            assert_eq!(got.api_key, None);
            assert_eq!(got.endpoint, Some("http://localhost:11434/api".to_string()));
            let any: AnyProviderCredentials = got.into();
            assert_matches!(any, AnyProviderCredentials::EndpointOnly(_));
        }

        #[test]
        fn test_api_key_and_endpoint() {
            let payload = a_payload("hello");
            let endpoint = NonEmptyString::from_str("http://localhost:11434/api").unwrap();

            let got = ProviderCredentials::new_api_key_and_endpoint(payload.clone(), &endpoint);

            assert_eq!(got.api_key, Some(payload));
            assert_eq!(got.endpoint, Some("http://localhost:11434/api".to_string()));
            let any: AnyProviderCredentials = got.into();
            assert_matches!(any, AnyProviderCredentials::ApiKeyAndEndpoint(_));
        }
    }

    mod configured_providers {
        use super::*;

        #[test]
        fn test_configured_is_not_empty() {
            let endpoint = NonEmptyString::from_str("http://localhost:11434/api").unwrap();
            let providers = ConfiguredProviders::new(BTreeMap::from([(
                Provider::new(1, "Anthropic"),
                ProviderCredentials::new_endpoint(&endpoint).into(),
            )]));

            assert!(!providers.is_empty());
        }

        #[test]
        fn test_configured_is_empty() {
            let providers = ConfiguredProviders::new(BTreeMap::new());

            assert!(providers.is_empty());
        }

        #[test]
        fn test_configured_len() {
            let endpoint = NonEmptyString::from_str("http://localhost:11434/api").unwrap();
            let providers = ConfiguredProviders::new(BTreeMap::from([(
                Provider::new(1, "Anthropic"),
                ProviderCredentials::new_endpoint(&endpoint).into(),
            )]));

            let got_num = providers.len();

            assert_eq!(got_num, 1);
        }

        #[test]
        fn test_find_encrypted_credentials_not_found() {
            let endpoint = NonEmptyString::from_str("http://localhost:11434/api").unwrap();
            let providers = ConfiguredProviders::new(BTreeMap::from([(
                Provider::new(1, "Anthropic"),
                ProviderCredentials::new_endpoint(&endpoint).into(),
            )]));

            let got = providers.find_encrypted_credentials(&AdapterKind::Kimi);

            assert_matches!(got, (None, None));
        }

        #[test]
        fn test_find_encrypted_credentials_for_all_providers() {
            let providers = all_supported_providers();

            for (provider, want) in [
                (
                    SupportedProvider::Anthropic,
                    (Some(a_payload("anthropic")), None),
                ),
                (
                    SupportedProvider::DeepSeek,
                    (Some(a_payload("deepseek")), None),
                ),
                (
                    SupportedProvider::Fireworks,
                    (Some(a_payload("fireworks")), None),
                ),
                (SupportedProvider::Gemini, (Some(a_payload("gemini")), None)),
                (
                    SupportedProvider::GitHubCopilot,
                    (Some(a_payload("githubcopilot")), None),
                ),
                (
                    SupportedProvider::LlamaCpp,
                    (None, Some(llamacpp_endpoint().as_ref())),
                ),
                (
                    SupportedProvider::Ollama,
                    (None, Some(ollama_endpoint().as_ref())),
                ),
                (
                    SupportedProvider::OllamaCloud,
                    (Some(a_payload("ollamacloud")), None),
                ),
                (
                    SupportedProvider::Omlx,
                    (Some(a_payload("omlx")), Some(ollama_endpoint().as_ref())),
                ),
                (SupportedProvider::OpenAI, (Some(a_payload("openai")), None)),
                (
                    SupportedProvider::Together,
                    (Some(a_payload("together")), None),
                ),
                (SupportedProvider::Xai, (Some(a_payload("xai")), None)),
            ] {
                let got = providers.find_encrypted_credentials(&provider.adapter_kind());

                assert_eq!(got, want, "{provider}");
            }
        }

        #[test]
        fn test_pop_first_provider() {
            let mut providers = all_supported_providers();
            let len_before = providers.len();

            let got = providers.pop_first().unwrap();

            assert_eq!(got.0.name(), &SupportedProvider::Anthropic);
            assert_eq!(providers.len(), len_before - 1);
        }
    }

    mod support_provider {
        use super::*;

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
}
