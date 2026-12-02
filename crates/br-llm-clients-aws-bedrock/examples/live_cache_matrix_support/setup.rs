use std::sync::Arc;
use std::time::Duration;

use br_llm_clients_api_anthropic_messages::{AnthropicMessages, MessagesOptions};
use br_llm_clients_aws_bedrock::{
    AwsCredentials, BedrockCache, BedrockClient, BedrockConfig, BedrockCredential, CACHE_ENV,
    Endpoint, HttpClient, PROVIDER_NAME, Secret, StaticCredentials,
};
use br_llm_clients_common_call::{CallSpec, ObservedClient};
use br_llm_clients_common_http::{ApiKeyAuthorizer, HttpConfig};
use br_llm_clients_core::{
    CacheRequirement, Client, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::fail;
use crate::form::Form;
use crate::provider::{Provider, form_dialect};

// The variables the example `live_check` of this crate reads, and the cache variable of the
// crate (`AWS_BEDROCK_CACHE`, for example `{"messages":{"ttl":"1h"}}`).
const REGION: &str = "AWS_REGION";
const MODEL: &str = "BEDROCK_MODEL";
const ENDPOINT: &str = "BEDROCK_ENDPOINT";
const API_KEY: &str = "AWS_BEARER_TOKEN_BEDROCK";
const ACCESS_KEY_ID: &str = "AWS_ACCESS_KEY_ID";
const SECRET_ACCESS_KEY: &str = "AWS_SECRET_ACCESS_KEY";
const SESSION_TOKEN: &str = "AWS_SESSION_TOKEN";
const KEY_HEADER: &str = "x-api-key";
const ROUTE: [&str; 3] = ["anthropic", "v1", "messages"];
const MAX_OUTPUT_TOKENS: u32 = 2048;
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
// The only model of the table that takes no reasoning level above `Off`.
const OFF_ONLY: &str = "claude-haiku-4-5-20251001-v1:0";

pub struct Setup {
    model: String,
    region: String,
    base: Option<Endpoint>,
    credential: BedrockCredential,
    api_key: Option<Secret>,
    cache: BedrockCache,
    probe: HttpClient,
}

impl Provider for Setup {
    fn name(&self) -> &'static str {
        PROVIDER_NAME
    }

    fn describe(&self) -> String {
        format!(
            "model {}, region {}, credential {}, cache lifetime {}",
            self.model,
            self.region,
            if self.api_key.is_some() {
                "api key"
            } else {
                "sigv4"
            },
            self.cache.messages().ttl().as_str()
        )
    }

    fn client(&self, http: &HttpClient) -> Result<Box<dyn ObservedClient>, String> {
        Ok(Box::new(self.bedrock_client(http)?))
    }

    // The dialect as the client builds it: the cache lifetime of the configuration, and the
    // native compaction when the model has it. The default options: the model in the body, the
    // version in a header.
    fn dialect(&self) -> Result<AnthropicMessages, String> {
        let options = MessagesOptions::new().with_cache_ttl(self.cache.messages().ttl());
        let options = if self.compaction()? {
            options.with_native_compaction(PROVIDER_NAME)
        } else {
            options
        };
        Ok(AnthropicMessages::with_options(&self.settings()?, options))
    }

    // The reshaped calls need the API key: the SigV4 signer of the crate is not public.
    fn form_spec(&self, form: Form, http: &HttpClient) -> Result<CallSpec, String> {
        let Some(key) = &self.api_key else {
            return Err(format!(
                "the groups with a reshaped body (summary, loop_tail, loop_prevtail, \
                 loop_tail_only, the *_ordered groups) need {API_KEY}"
            ));
        };
        let authorizer = ApiKeyAuthorizer::new(KEY_HEADER, key.clone()).map_err(fail)?;
        Ok(CallSpec::new(
            Arc::new(form_dialect(self, form)?),
            self.endpoint()?,
            Arc::new(authorizer),
            http.clone(),
        )
        .with_secrets(vec![key.clone()])
        .with_provider(PROVIDER_NAME))
    }
}

impl Setup {
    fn bedrock_client(&self, http: &HttpClient) -> Result<BedrockClient, String> {
        let config =
            BedrockConfig::new(self.region.clone(), self.credential.clone()).with_cache(self.cache);
        let config = match &self.base {
            Some(base) => config.with_base(base.clone()),
            None => config,
        };
        BedrockClient::new(self.settings()?, config, http.clone()).map_err(fail)
    }

    // Whether the client of the model sends a native compaction (its capabilities say so).
    // Building the client sends nothing.
    fn compaction(&self) -> Result<bool, String> {
        Ok(self
            .bedrock_client(&self.probe)?
            .capabilities()
            .compaction())
    }

    // Thinking on (`Low`) for every model that takes it, as on the other hosts of the matrix.
    fn settings(&self) -> Result<ClientSettings, String> {
        let reasoning = if self.model.ends_with(OFF_ONLY) {
            ReasoningLevel::Off
        } else {
            ReasoningLevel::Low
        };
        Ok(ClientSettings::new(
            ModelName::new(self.model.clone()).map_err(fail)?,
            reasoning,
            CacheRequirement::Required,
            MaxOutputTokens::new(MAX_OUTPUT_TOKENS).map_err(fail)?,
        ))
    }

    fn endpoint(&self) -> Result<Endpoint, String> {
        let base = match &self.base {
            Some(base) => base.clone(),
            None => Endpoint::https(&format!(
                "https://bedrock-runtime.{}.amazonaws.com/",
                self.region
            ))
            .map_err(fail)?,
        };
        ROUTE
            .iter()
            .try_fold(base, |endpoint, segment| endpoint.join_segment(segment))
            .map_err(fail)
    }
}

pub fn setup() -> Result<Setup, String> {
    let region = required(REGION)?;
    let model = required(MODEL)?;
    let base = optional(ENDPOINT).map(base).transpose()?;
    let api_key = optional(API_KEY)
        .map(|token| Secret::new(token).map_err(|_| format!("{API_KEY} is empty")))
        .transpose()?;
    let credential = match &api_key {
        Some(key) => BedrockCredential::ApiKey(key.clone()),
        None => sigv4()?,
    };
    let cache = BedrockCache::parse(optional(CACHE_ENV).as_deref()).map_err(fail)?;
    Ok(Setup {
        model,
        region,
        base,
        credential,
        api_key,
        cache,
        probe: HttpClient::new(HttpConfig::new(PROBE_TIMEOUT, PROBE_TIMEOUT, PROBE_TIMEOUT))
            .map_err(fail)?,
    })
}

fn sigv4() -> Result<BedrockCredential, String> {
    let secret_access_key = Secret::new(required(SECRET_ACCESS_KEY).map_err(|_| {
        format!("no credential: set {API_KEY}, or {ACCESS_KEY_ID} and {SECRET_ACCESS_KEY}")
    })?)
    .map_err(|_| format!("{SECRET_ACCESS_KEY} is empty"))?;
    let credentials = AwsCredentials::new(required(ACCESS_KEY_ID)?, secret_access_key)
        .map_err(|_| format!("{ACCESS_KEY_ID} is not a valid access key id"))?;
    let credentials = match optional(SESSION_TOKEN) {
        Some(token) => credentials.with_session_token(
            Secret::new(token).map_err(|_| format!("{SESSION_TOKEN} is empty"))?,
        ),
        None => credentials,
    };
    Ok(BedrockCredential::Sigv4(Arc::new(StaticCredentials::new(
        credentials,
    ))))
}

fn base(text: String) -> Result<Endpoint, String> {
    let parsed = if text.starts_with("http://") {
        Endpoint::plain_http(&text)
    } else {
        Endpoint::https(&text)
    };
    parsed.map_err(|error| format!("{ENDPOINT} is not a valid base: {error}"))
}

fn required(name: &str) -> Result<String, String> {
    optional(name).ok_or_else(|| format!("the environment variable {name} is not set or is empty"))
}

fn optional(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}
