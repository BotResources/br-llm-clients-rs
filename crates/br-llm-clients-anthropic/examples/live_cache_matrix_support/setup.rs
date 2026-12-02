use std::sync::Arc;
use std::time::Duration;

use br_llm_clients_anthropic::{AnthropicCache, AnthropicClient, AnthropicConfig, PROVIDER_NAME};
use br_llm_clients_api_anthropic_messages::{AnthropicMessages, MessagesOptions};
use br_llm_clients_common_call::{CallSpec, ObservedClient};
use br_llm_clients_common_http::{
    ApiKeyAuthorizer, Authorizer, BearerAuthorizer, Endpoint, HttpClient, HttpConfig, Secret,
};
use br_llm_clients_core::{
    CacheRequirement, Client, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::fail;
use crate::form::Form;
use crate::provider::{Provider, form_dialect};

// The variables the example `live_check` of this crate reads.
const KEY: &str = "ANTHROPIC_API_KEY";
const BASE_URL: &str = "ANTHROPIC_BASE_URL";
const MODEL: &str = "ANTHROPIC_MODEL";
const WORKSPACE_ID: &str = "ANTHROPIC_WORKSPACE_ID";
const AUTH: &str = "ANTHROPIC_AUTH";
const DEFAULT_BASE: &str = "https://api.anthropic.com/";
const ROUTE: [&str; 2] = ["v1", "messages"];
const KEY_HEADER: &str = "x-api-key";
const WORKSPACE_HEADER: &str = "anthropic-workspace-id";
const DEFAULT_MODEL: &str = "claude-opus-5-5";
const ALWAYS_THINKING: [&str; 3] = ["claude-fable-5-1", "claude-opus-5-5", "claude-sonnet-5-5"];
const MAX_OUTPUT_TOKENS: u32 = 2048;
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Setup {
    model: String,
    key: Secret,
    base: Endpoint,
    bearer: bool,
    workspace_id: Option<String>,
    probe: HttpClient,
}

impl Provider for Setup {
    fn name(&self) -> &'static str {
        PROVIDER_NAME
    }

    fn describe(&self) -> String {
        format!(
            "model {}, base {}, key header {}, workspace id {}",
            self.model,
            self.base,
            if self.bearer {
                "authorization"
            } else {
                KEY_HEADER
            },
            if self.workspace_id.is_some() {
                "set"
            } else {
                "not set"
            }
        )
    }

    fn client(&self, http: &HttpClient) -> Result<Box<dyn ObservedClient>, String> {
        Ok(Box::new(self.anthropic_client(http)?))
    }

    // The dialect as the client builds it: the cache lifetime of the configuration, and the
    // native compaction when the model has it.
    fn dialect(&self) -> Result<AnthropicMessages, String> {
        let settings = self.settings()?;
        let options =
            MessagesOptions::new().with_cache_ttl(AnthropicCache::default().messages().ttl());
        let options = if self.compaction()? {
            options.with_native_compaction(PROVIDER_NAME)
        } else {
            options
        };
        Ok(AnthropicMessages::with_options(&settings, options))
    }

    fn form_spec(&self, form: Form, http: &HttpClient) -> Result<CallSpec, String> {
        let authorizer: Arc<dyn Authorizer> = if self.bearer {
            Arc::new(BearerAuthorizer::new(&self.key))
        } else {
            Arc::new(ApiKeyAuthorizer::new(KEY_HEADER, self.key.clone()).map_err(fail)?)
        };
        let headers = self
            .workspace_id
            .iter()
            .map(|id| (WORKSPACE_HEADER.to_owned(), id.clone()))
            .collect();
        Ok(CallSpec::new(
            Arc::new(form_dialect(self, form)?),
            self.endpoint()?,
            authorizer,
            http.clone(),
        )
        .with_extra_headers(headers)
        .with_secrets(vec![self.key.clone()])
        .with_provider(PROVIDER_NAME))
    }
}

impl Setup {
    fn anthropic_client(&self, http: &HttpClient) -> Result<AnthropicClient, String> {
        let mut config = AnthropicConfig::new(self.key.clone())
            .with_base(self.base.clone())
            .with_cache(AnthropicCache::default());
        if let Some(id) = &self.workspace_id {
            config = config.with_workspace_id(id.clone());
        }
        if self.bearer {
            config = config.with_bearer_auth();
        }
        AnthropicClient::new(self.settings()?, config, http.clone()).map_err(fail)
    }

    // Whether the client of the model sends a native compaction (its capabilities say so).
    // Building the client sends nothing.
    fn compaction(&self) -> Result<bool, String> {
        Ok(self
            .anthropic_client(&self.probe)?
            .capabilities()
            .compaction())
    }

    fn settings(&self) -> Result<ClientSettings, String> {
        let reasoning = if ALWAYS_THINKING.contains(&self.model.as_str()) {
            ReasoningLevel::Low
        } else {
            ReasoningLevel::Off
        };
        Ok(ClientSettings::new(
            ModelName::new(self.model.clone()).map_err(fail)?,
            reasoning,
            CacheRequirement::Required,
            MaxOutputTokens::new(MAX_OUTPUT_TOKENS).map_err(fail)?,
        ))
    }

    fn endpoint(&self) -> Result<Endpoint, String> {
        let mut endpoint = self.base.clone();
        for segment in ROUTE {
            endpoint = endpoint.join_segment(segment).map_err(fail)?;
        }
        Ok(endpoint)
    }
}

pub fn setup() -> Result<Setup, String> {
    let key = Secret::new(required(KEY)?).map_err(|_| format!("{KEY} is not a valid key"))?;
    let base = optional(BASE_URL).unwrap_or_else(|| DEFAULT_BASE.to_owned());
    let base =
        Endpoint::https(&base).map_err(|_| format!("{BASE_URL} is not a valid full https URL"))?;
    let bearer = match optional(AUTH).as_deref() {
        None | Some("x-api-key") => false,
        Some("bearer") => true,
        Some(_) => return Err(format!("{AUTH} must be `x-api-key` or `bearer`")),
    };
    Ok(Setup {
        model: optional(MODEL).unwrap_or_else(|| DEFAULT_MODEL.to_owned()),
        key,
        base,
        bearer,
        workspace_id: optional(WORKSPACE_ID),
        probe: HttpClient::new(HttpConfig::new(PROBE_TIMEOUT, PROBE_TIMEOUT, PROBE_TIMEOUT))
            .map_err(fail)?,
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
