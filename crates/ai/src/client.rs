use std::collections::{BTreeMap, HashMap};

use genai::{
    Client, ModelIden,
    adapter::AdapterKind,
    resolver::{AuthData, AuthResolver},
};
use uuid::Uuid;

use secrets::AppSecrets;

use crate::provider::{ConfiguredProviders, ConfiguredProvidersWithModels, Provider};
use crate::{Error, Result};

/// A client for interacting with AI providers.
pub trait AiClient: Send + Sync {
    /// Returns the models available from each configured provider.
    fn models(&self) -> ConfiguredProvidersWithModels;
}

/// An [`AiClient`] that talks to the real AI providers through `genai`.
pub struct RealAiClient {
    client: Client,
    models: ConfiguredProvidersWithModels,
}

/// An [`AiClient`] that returns fixed sample data without making any network requests.
pub struct MockAiClient {
    models: ConfiguredProvidersWithModels,
}

impl RealAiClient {
    /// Creates a new `RealAiClient` for the given configured providers.
    pub async fn new(
        providers: &ConfiguredProviders,
        secrets: &AppSecrets,
        user_id: Uuid,
    ) -> Result<Self> {
        let mut auth: HashMap<AdapterKind, AuthData> = HashMap::new();

        for (provider, _) in providers.iter() {
            let name = provider.name().as_str_lowercase();
            let kind = AdapterKind::from_lower_str(name)
                .ok_or_else(|| Error::FailResolveAdapterKind(name.into()))?;

            let (encrypted_key, _endpoint) = providers.find_encrypted_credentials(&kind);

            if let Some(encrypted_key) = encrypted_key {
                let key = secrets.decrypt_with_master_key(&encrypted_key, user_id)?;
                auth.insert(kind, AuthData::from_single(key));
            }
        }

        let auth_resolver = AuthResolver::from_resolver_fn(
            move |model_iden: ModelIden| -> std::result::Result<Option<AuthData>, genai::resolver::Error> {
                Ok(auth.get(&model_iden.adapter_kind).cloned())
            },
        );

        let client = Client::builder()
            .with_auth_resolver(auth_resolver)
            .build()?;

        let models = providers.to_models(&client).await?;

        Ok(Self { client, models })
    }
}

impl MockAiClient {
    /// Creates a new instance of [`MockAiClient`] with a couple of models.
    pub fn new(providers: &ConfiguredProviders) -> Self {
        let models: BTreeMap<Provider, Vec<String>> = providers
            .iter()
            .enumerate()
            .map(|(idx, (provider, _))| (provider.clone(), vec![format!("model-{}", idx + 1)]))
            .collect();

        Self {
            models: ConfiguredProvidersWithModels::new(models),
        }
    }
}

impl Default for MockAiClient {
    fn default() -> Self {
        Self::new(&ConfiguredProviders::new(BTreeMap::new()))
    }
}

impl AiClient for RealAiClient {
    fn models(&self) -> ConfiguredProvidersWithModels {
        self.models.clone()
    }
}

impl AiClient for MockAiClient {
    fn models(&self) -> ConfiguredProvidersWithModels {
        println!("{}", self.models.iter().len());
        self.models.clone()
    }
}
