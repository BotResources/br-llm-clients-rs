use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::{
    AnthropicMessages, MessagesOptions, ModelPlacement, VersionPlacement,
};
use br_llm_clients_common_auth::{TokenAuthorizer, TokenCache};
use br_llm_clients_common_call::{CallSpec, Endpoint};
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_clients_gcp_vertex::{
    HttpClient, PROVIDER_NAME, ServiceAccountKey, VertexCache, VertexClient, VertexConfig,
    VertexCredential,
};
use br_llm_messages::ModelName;

use crate::fail;
use crate::form::{Form, FormDialect};
use crate::google_token::{GoogleKey, GoogleTokenSource};

const PROJECT: &str = "VERTEX_AI_PROJECT_ID";
const LOCATION: &str = "VERTEX_AI_LOCATION";
const MODEL: &str = "VERTEX_AI_MODEL";
const CREDENTIALS_FILE: &str = "VERTEX_AI_CREDENTIALS_FILE";
const GROUPS: &str = "MATRIX_GROUPS";
const NOTHINK_MODEL: &str = "VERTEX_AI_NOTHINK_MODEL";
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
    groups: Option<Vec<String>>,
    nothink_model: Option<String>,
}

impl Setup {
    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn location(&self) -> &str {
        &self.location
    }

    pub fn runs(&self, group: &str) -> bool {
        self.groups
            .as_ref()
            .is_none_or(|groups| groups.iter().any(|name| name == group))
    }

    /// The client as the platform builds it: cache required, lifetime of the configuration.
    pub fn client(&self, http: &HttpClient) -> Result<VertexClient, String> {
        self.client_with(http, self.settings()?)
    }

    /// The client of the group with no thinking: thinking `Off`, on the model that
    /// `VERTEX_AI_NOTHINK_MODEL` names, or on the model of the matrix.
    pub fn nothink_client(&self, http: &HttpClient) -> Result<VertexClient, String> {
        self.client_with(http, self.nothink_settings()?)
    }

    pub fn nothink_dialect(&self) -> Result<AnthropicMessages, String> {
        Ok(AnthropicMessages::with_options(
            &self.nothink_settings()?,
            self.options(),
        ))
    }

    fn client_with(
        &self,
        http: &HttpClient,
        settings: ClientSettings,
    ) -> Result<VertexClient, String> {
        let config = VertexConfig::new(
            self.project.clone(),
            self.location.clone(),
            VertexCredential::ServiceAccount(self.key.clone()),
        )
        .with_cache(VertexCache::default());
        VertexClient::new(settings, config, http.clone()).map_err(fail)
    }

    /// A call spec that sends what the dialect encodes, reshaped by `form`.
    pub fn form_spec(&self, form: Form, http: &HttpClient) -> Result<CallSpec, String> {
        let inner = Arc::new(self.dialect()?);
        let source = GoogleTokenSource::new(Arc::clone(&self.google_key), http.clone())?;
        let cache = TokenCache::new(Arc::new(source));
        let secrets = cache.secrets();
        let authorizer = TokenAuthorizer::bearer(cache);
        Ok(CallSpec::new(
            Arc::new(FormDialect::new(inner, form)),
            self.endpoint()?,
            Arc::new(authorizer),
            http.clone(),
        )
        .with_secrets(secrets)
        .with_provider(PROVIDER_NAME))
    }

    /// The dialect as the client builds it for a model with no native compaction: the bytes
    /// of a request with no compaction are the ones the client sends.
    pub fn dialect(&self) -> Result<AnthropicMessages, String> {
        Ok(AnthropicMessages::with_options(
            &self.settings()?,
            self.options(),
        ))
    }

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

    fn nothink_settings(&self) -> Result<ClientSettings, String> {
        let model = self.nothink_model.as_deref().unwrap_or(&self.model);
        settings_of(model, ReasoningLevel::Off)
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
    let groups = optional(GROUPS).map(|list| {
        list.split(',')
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .collect()
    });
    Ok(Setup {
        model,
        project,
        location,
        key,
        google_key,
        groups,
        nothink_model: optional(NOTHINK_MODEL),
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
