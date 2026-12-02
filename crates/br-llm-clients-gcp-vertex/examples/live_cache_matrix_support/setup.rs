use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::{
    AnthropicMessages, MessagesOptions, ModelPlacement, VersionPlacement,
};
use br_llm_clients_common_auth::{TokenAuthorizer, TokenCache};
use br_llm_clients_common_call::{CallSpec, Endpoint, ObservedClient};
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_clients_gcp_vertex::{
    HttpClient, PROVIDER_NAME, ServiceAccountKey, VertexCache, VertexClient, VertexConfig,
    VertexCredential,
};
use br_llm_messages::ModelName;

use crate::fail;
use crate::form::Form;
use crate::google_token::{GoogleKey, GoogleTokenSource};
use crate::provider::{Provider, form_dialect};

const PROJECT: &str = "VERTEX_AI_PROJECT_ID";
const LOCATION: &str = "VERTEX_AI_LOCATION";
const MODEL: &str = "VERTEX_AI_MODEL";
const CREDENTIALS_FILE: &str = "VERTEX_AI_CREDENTIALS_FILE";
const DEFAULT_MODEL: &str = "claude-opus-5-5";
const ALWAYS_THINKING: [&str; 3] = ["claude-fable-5-1", "claude-opus-5-5", "claude-sonnet-5-5"];
const MAX_OUTPUT_TOKENS: u32 = 2048;
const VERTEX_VERSION: &str = "vertex-2023-10-16";
const VERB: &str = "streamRawPredict";

pub struct Setup {
    model: String,
    project: String,
    location: String,
    key: ServiceAccountKey,
    google_key: Arc<GoogleKey>,
}

impl Provider for Setup {
    fn name(&self) -> &'static str {
        PROVIDER_NAME
    }

    fn describe(&self) -> String {
        format!("model {}, location {}", self.model, self.location)
    }

    fn client(&self, http: &HttpClient) -> Result<Box<dyn ObservedClient>, String> {
        let config = VertexConfig::new(
            self.project.clone(),
            self.location.clone(),
            VertexCredential::ServiceAccount(self.key.clone()),
        )
        .with_cache(VertexCache::default());
        let client = VertexClient::new(self.settings()?, config, http.clone()).map_err(fail)?;
        Ok(Box::new(client))
    }

    // The dialect as the client builds it for a model with no native compaction: the bytes of
    // a request with no compaction are the ones the client sends.
    fn dialect(&self) -> Result<AnthropicMessages, String> {
        Ok(AnthropicMessages::with_options(
            &self.settings()?,
            self.options(),
        ))
    }

    fn form_spec(&self, form: Form, http: &HttpClient) -> Result<CallSpec, String> {
        let source = GoogleTokenSource::new(Arc::clone(&self.google_key), http.clone())?;
        let cache = TokenCache::new(Arc::new(source));
        let secrets = cache.secrets();
        let authorizer = TokenAuthorizer::bearer(cache);
        Ok(CallSpec::new(
            Arc::new(form_dialect(self, form)?),
            self.endpoint()?,
            Arc::new(authorizer),
            http.clone(),
        )
        .with_secrets(secrets)
        .with_provider(PROVIDER_NAME))
    }
}

impl Setup {
    fn options(&self) -> MessagesOptions {
        MessagesOptions::new()
            .with_model_placement(ModelPlacement::Omitted)
            .with_version_placement(VersionPlacement::Body(VERTEX_VERSION.to_owned()))
            .with_cache_ttl(VertexCache::default().messages().ttl())
    }

    fn settings(&self) -> Result<ClientSettings, String> {
        let reasoning = if ALWAYS_THINKING.contains(&self.model.as_str()) {
            ReasoningLevel::Low
        } else {
            ReasoningLevel::Off
        };
        settings_of(&self.model, reasoning)
    }

    fn endpoint(&self) -> Result<Endpoint, String> {
        let host = match self.location.as_str() {
            "global" => "aiplatform.googleapis.com".to_owned(),
            "us" | "eu" => format!("aiplatform.{}.rep.googleapis.com", self.location),
            other => format!("{other}-aiplatform.googleapis.com"),
        };
        let url = format!(
            "https://{host}/v1/projects/{}/locations/{}/publishers/anthropic/models/{}:{VERB}",
            self.project, self.location, self.model
        );
        Endpoint::https(&url).map_err(fail)
    }
}

pub fn setup() -> Result<Setup, String> {
    let project = required(PROJECT)?;
    let location = required(LOCATION)?;
    let model = optional(MODEL).unwrap_or_else(|| DEFAULT_MODEL.to_owned());
    let path = required(CREDENTIALS_FILE)?;
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("the file named by {CREDENTIALS_FILE} cannot be read: {error}"))?;
    let key = ServiceAccountKey::from_json(&text).map_err(|error| {
        format!("the file named by {CREDENTIALS_FILE} is not a usable service account key: {error}")
    })?;
    let google_key = Arc::new(GoogleKey::from_json(&text)?);
    Ok(Setup {
        model,
        project,
        location,
        key,
        google_key,
    })
}

fn required(name: &str) -> Result<String, String> {
    optional(name).ok_or_else(|| format!("the environment variable {name} is not set or is empty"))
}

fn optional(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn settings_of(model: &str, reasoning: ReasoningLevel) -> Result<ClientSettings, String> {
    Ok(ClientSettings::new(
        ModelName::new(model.to_owned()).map_err(fail)?,
        reasoning,
        CacheRequirement::Required,
        MaxOutputTokens::new(MAX_OUTPUT_TOKENS).map_err(fail)?,
    ))
}
