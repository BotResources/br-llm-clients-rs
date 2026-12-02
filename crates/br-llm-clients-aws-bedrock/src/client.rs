use std::fmt;
use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::{AnthropicMessages, DIALECT_NAME, MessagesOptions};
use br_llm_clients_common_call::{
    Authorizer, CallEndpoint, CallSpec, HttpClient, Layered, ObservedClient, RawUsageCell, Secret,
    SecretLog, run, run_observed,
};
use br_llm_clients_common_http::ApiKeyAuthorizer;
use br_llm_clients_core::{
    BoxFuture, CallOutcome, Capabilities, Client, ClientRequest, ClientSettings, StreamSink,
};

use crate::PROVIDER_NAME;
use crate::build_error::BedrockBuildError;
use crate::capabilities;
use crate::config::BedrockConfig;
use crate::credential::BedrockCredential;
use crate::hooks::BedrockHooks;
use crate::region;
use crate::route::{base_of, messages_endpoint};
use crate::settings_cache::cache_of;
use crate::sigv4::Sigv4Authorizer;
use crate::visible::is_visible;

const API_KEY_HEADER: &str = "x-api-key";

#[derive(Clone)]
pub struct BedrockClient {
    observed: CallEndpoint,
    spec: Arc<CallSpec>,
    settings: ClientSettings,
    capabilities: Capabilities,
    region: String,
    base_override: bool,
}

struct Authorization {
    authorizer: Arc<dyn Authorizer>,
    secrets: Vec<Secret>,
    log: SecretLog,
}

impl BedrockClient {
    pub fn new(
        settings: ClientSettings,
        config: BedrockConfig,
        http: HttpClient,
    ) -> Result<Self, BedrockBuildError> {
        let BedrockConfig {
            region,
            credential,
            base,
            id_source,
            cache,
        } = config;
        region::check(&region)?;
        check_credential(&credential)?;
        let base_override = base.is_some();
        let base = base_of(&region, base)?;
        let observed =
            CallEndpoint::new(PROVIDER_NAME, DIALECT_NAME, &base).with_region(region.clone());
        let endpoint = messages_endpoint(base)?;
        let authorization = authorization(credential, &region)?;
        let cache = cache_of(&settings, cache)?;
        let capabilities = capabilities::of_model(settings.model().as_str());
        let options = MessagesOptions::new().with_cache_ttl(cache.messages().ttl());
        let options = if capabilities.compaction() {
            options.with_native_compaction(PROVIDER_NAME)
        } else {
            options
        };
        let dialect = Layered::new(
            Arc::new(AnthropicMessages::with_options(&settings, options)),
            BedrockHooks::new(capabilities.clone(), settings.clone()),
        );
        let spec = CallSpec::new(Arc::new(dialect), endpoint, authorization.authorizer, http)
            .with_secrets(authorization.secrets)
            .with_secret_log(authorization.log)
            .with_provider(PROVIDER_NAME);
        let spec = match id_source {
            Some(ids) => spec.with_id_source(ids),
            None => spec,
        };
        Ok(Self {
            spec: Arc::new(spec),
            settings,
            capabilities,
            region,
            base_override,
            observed,
        })
    }
}

fn check_credential(credential: &BedrockCredential) -> Result<(), BedrockBuildError> {
    match credential {
        BedrockCredential::ApiKey(key) if !is_visible(key.expose()) => {
            Err(BedrockBuildError::credential(
                "the API key holds a character outside the visible ASCII range",
            ))
        }
        BedrockCredential::ApiKey(_) | BedrockCredential::Sigv4(_) => Ok(()),
    }
}

fn authorization(
    credential: BedrockCredential,
    region: &str,
) -> Result<Authorization, BedrockBuildError> {
    let log = SecretLog::new();
    match credential {
        BedrockCredential::ApiKey(key) => {
            let authorizer = ApiKeyAuthorizer::new(API_KEY_HEADER, key.clone()).map_err(|_| {
                BedrockBuildError::credential("the API key authorizer cannot be built")
            })?;
            Ok(Authorization {
                authorizer: Arc::new(authorizer),
                secrets: vec![key],
                log,
            })
        }
        BedrockCredential::Sigv4(source) => Ok(Authorization {
            authorizer: Arc::new(Sigv4Authorizer::new(source, region.to_owned(), log.clone())),
            secrets: Vec::new(),
            log,
        }),
    }
}

impl Client for BedrockClient {
    fn call<'a>(
        &'a self,
        request: &'a ClientRequest,
        sink: &'a mut dyn StreamSink,
    ) -> BoxFuture<'a, CallOutcome> {
        Box::pin(run(&self.spec, request, sink))
    }

    fn settings(&self) -> &ClientSettings {
        &self.settings
    }

    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }
}

impl ObservedClient for BedrockClient {
    fn endpoint(&self) -> &CallEndpoint {
        &self.observed
    }

    fn call_observed<'a>(
        &'a self,
        request: &'a ClientRequest,
        sink: &'a mut dyn StreamSink,
        raw_usage: &'a RawUsageCell,
    ) -> BoxFuture<'a, CallOutcome> {
        Box::pin(run_observed(&self.spec, request, sink, raw_usage))
    }
}

impl fmt::Debug for BedrockClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BedrockClient")
            .field("model", self.settings.model())
            .field("region", &self.region)
            .field("base_override", &self.base_override)
            .finish()
    }
}
