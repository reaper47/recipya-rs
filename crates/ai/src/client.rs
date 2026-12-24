use std::collections::{BTreeMap, HashMap};

use async_trait::async_trait;
use genai::{
    Client, ModelIden, ServiceTarget,
    adapter::AdapterKind::{self, GeminiIx, OpenAIResp},
    chat::{ChatMessage, ChatOptions, ChatRequest, ChatResponseFormat, ContentPart},
    resolver::{AuthData, AuthResolver, Endpoint, ServiceTargetResolver},
};
use tracing::error;
use uuid::Uuid;

use schema_org::{
    Recipe,
    field::{RecipeRecipeIngredientFieldEnum, RecipeRecipeInstructionsFieldEnum},
};
use secrets::AppSecrets;

use crate::{Error, Result};
use crate::{
    file::BinaryFile,
    provider::{ConfiguredProviders, ConfiguredProvidersWithModels, Provider},
};

const EXTRACT_RECIPE_SYSTEM_PROMPT: &str =
    include_str!("../prompts/extract-recipe-system-prompt.txt");

const EXTRACT_RECIPE_USER_PROMPT: &str = include_str!("../prompts/extract-recipe-user-prompt.txt");

/// A client for interacting with AI providers.
#[async_trait]
pub trait AiClient: Send + Sync {
    /// Returns the models available from each configured provider.
    fn models(&self) -> ConfiguredProvidersWithModels;
    /// Extracts a single recipe from one or more files using an LLM.
    async fn extract_recipe(&self, model: &str, files: &[BinaryFile]) -> Result<Recipe>;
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
        let mut endpoints: HashMap<AdapterKind, Endpoint> = HashMap::new();

        for (provider, _) in providers.iter() {
            let kind = provider.adapter_kind()?;

            let (encrypted_key, endpoint) = providers.find_encrypted_credentials(&kind);

            if let Some(encrypted_key) = encrypted_key {
                let key = secrets.decrypt_with_master_key(&encrypted_key, user_id)?;
                auth.insert(kind, AuthData::from_single(key));
            }

            if let Some(endpoint) = endpoint {
                endpoints.insert(kind, Endpoint::from_owned(endpoint));
            }

            if let Some((_, v)) = auth.get_key_value(&AdapterKind::OpenAI) {
                auth.insert(OpenAIResp, v.clone());
            }

            if let Some((_, v)) = auth.get_key_value(&AdapterKind::Gemini) {
                auth.insert(GeminiIx, v.clone());
            }
        }

        let auth_clone = auth.clone();
        let auth_resolver = AuthResolver::from_resolver_fn(
            move |model_iden: ModelIden| -> std::result::Result<Option<AuthData>, genai::resolver::Error> {
                Ok(auth_clone.get(&model_iden.adapter_kind).cloned())
            },
        );

        let auth_clone = auth.clone();
        let target_resolver = ServiceTargetResolver::from_resolver_fn(
            move |service_target: ServiceTarget| -> std::result::Result<ServiceTarget, genai::resolver::Error> {
                let model = service_target.model;
                let endpoint = endpoints.get(&model.adapter_kind).cloned().unwrap_or(service_target.endpoint);
                let auth = auth_clone.get(&model.adapter_kind).cloned().unwrap_or(service_target.auth);
                let model = ModelIden::new(AdapterKind::OpenAI, model.model_name);

                Ok(ServiceTarget {
                    endpoint,
                    auth,
                    model,
                })
            },
        );

        let client = Client::builder()
            .with_auth_resolver(auth_resolver)
            .with_service_target_resolver(target_resolver)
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

#[async_trait]
impl AiClient for RealAiClient {
    fn models(&self) -> ConfiguredProvidersWithModels {
        self.models.clone()
    }

    async fn extract_recipe(&self, model: &str, files: &[BinaryFile]) -> Result<Recipe> {
        let parts = std::iter::once(ContentPart::from_text(EXTRACT_RECIPE_USER_PROMPT))
            .chain(files.iter().map(|f| {
                ContentPart::from_binary_base64(
                    &f.content_type,
                    f.b64_content.as_str(),
                    Some(f.name.clone()),
                )
            }))
            .collect::<Vec<_>>();

        let chat_req = ChatRequest::new(vec![
            ChatMessage::system(EXTRACT_RECIPE_SYSTEM_PROMPT),
            ChatMessage::user(parts),
        ]);

        let opts = ChatOptions::default().with_response_format(ChatResponseFormat::JsonMode);

        let res = self.client.exec_chat(model, chat_req, Some(&opts)).await?;
        let text_response = strip_code_fence(res.first_text().unwrap_or_default());

        let recipe: Recipe = serde_json::from_str(text_response).map_err(|err| {
            error!(
                ?err,
                ?model,
                ?text_response,
                "Failed to extract recipe from LLM response"
            );
            Error::ExtractRecipeFromText
        })?;

        Ok(recipe)
    }
}

fn strip_code_fence(s: &str) -> &str {
    let s = s.trim();
    let Some(rest) = s.strip_prefix("```") else {
        return s;
    };

    let rest = rest.split_once('\n').map_or(rest, |(_, body)| body);
    rest.trim_end().strip_suffix("```").unwrap_or(rest).trim()
}

#[async_trait]
impl AiClient for MockAiClient {
    fn models(&self) -> ConfiguredProvidersWithModels {
        self.models.clone()
    }

    async fn extract_recipe(&self, _model: &str, _files: &[BinaryFile]) -> Result<Recipe> {
        Ok(Recipe {
            name: vec!["Guacamole".into()],
            recipe_ingredient: vec![
                RecipeRecipeIngredientFieldEnum::Text("1 avocado".into()),
                RecipeRecipeIngredientFieldEnum::Text("0.5 teaspoon salt".into()),
            ],
            recipe_instructions: vec![
                RecipeRecipeInstructionsFieldEnum::Text(
                    "Remove flesh from avocado and roughly mash with fork. Season to taste with salt, pepper and lemon juice.".into()
                ),
                RecipeRecipeInstructionsFieldEnum::Text("Eat, mix and sleep!".into()),
            ],
            ..Default::default()
        })
    }
}
