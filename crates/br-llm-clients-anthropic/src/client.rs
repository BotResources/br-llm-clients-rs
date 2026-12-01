use std::fmt;
use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::{AnthropicMessages, DIALECT_NAME, MessagesOptions};
use br_llm_clients_common_call::{
    CallEndpoint, CallSpec, Layered, ObservedClient, RawUsageCell, run, run_observed,
};
use br_llm_clients_common_http::{Endpoint, HttpClient};
use br_llm_clients_core::{
    BoxFuture, CallOutcome, Capabilities, Client, ClientRequest, ClientSettings, StreamSink,
};

use crate::PROVIDER_NAME;
use crate::build_error::AnthropicBuildError;
use crate::capabilities::capabilities_of;
use crate::config::AnthropicConfig;
use crate::credential::{authorizer, check_key, check_workspace_id};
use crate::hooks::AnthropicHooks;
use crate::settings_cache::cache_of;

const DEFAULT_BASE: &str = "https://api.anthropic.com/";
const WORKSPACE_HEADER: &str = "anthropic-workspace-id";
const ROUTE: [&str; 2] = ["v1", "messages"];

#[derive(Clone)]
pub struct AnthropicClient {
    spec: Arc<CallSpec>,
    settings: ClientSettings,
    capabilities: Capabilities,
    endpoint: Endpoint,
    observed: CallEndpoint,
}

impl AnthropicClient {
    pub fn new(
        settings: ClientSettings,
        config: AnthropicConfig,
        http: HttpClient,
    ) -> Result<Self, AnthropicBuildError> {
        let AnthropicConfig {
            api_key,
            base,
            workspace_id,
            cache,
            key_header,
            id_source,
        } = config;
        check_key(&api_key)?;
        check_workspace_id(workspace_id.as_deref())?;
        let base = base_of(base)?;
        let observed = CallEndpoint::new(PROVIDER_NAME, DIALECT_NAME, &base);
        let endpoint = call_endpoint(base)?;
        let authorizer = authorizer(key_header, &api_key)?;
        let cache = cache_of(&settings, cache)?;
        let capabilities = capabilities_of(settings.model().as_str());
        let hooks = AnthropicHooks::new(settings.clone(), capabilities.clone());
        let options = MessagesOptions::new().with_cache_ttl(cache.messages().ttl());
        let options = if capabilities.compaction() {
            options.with_native_compaction(PROVIDER_NAME)
        } else {
            options
        };
        let dialect = Layered::new(
            Arc::new(AnthropicMessages::with_options(&settings, options)),
            hooks,
        );
        let extra_headers = workspace_id
            .map(|id| vec![(WORKSPACE_HEADER.to_owned(), id)])
            .unwrap_or_default();
        let mut spec = CallSpec::new(Arc::new(dialect), endpoint.clone(), authorizer, http)
            .with_extra_headers(extra_headers)
            .with_secrets(vec![api_key])
            .with_provider(PROVIDER_NAME);
        if let Some(id_source) = id_source {
            spec = spec.with_id_source(id_source);
        }
        Ok(Self {
            spec: Arc::new(spec),
            settings,
            capabilities,
            endpoint,
            observed,
        })
    }
}

fn base_of(base: Option<Endpoint>) -> Result<Endpoint, AnthropicBuildError> {
    match base {
        Some(base) => Ok(base),
        None => Endpoint::https(DEFAULT_BASE)
            .map_err(|_| AnthropicBuildError::endpoint("the default base is not valid")),
    }
}

fn call_endpoint(base: Endpoint) -> Result<Endpoint, AnthropicBuildError> {
    let mut endpoint = base;
    for segment in ROUTE {
        endpoint = endpoint
            .join_segment(segment)
            .map_err(|_| AnthropicBuildError::endpoint("the endpoint of the call is too long"))?;
    }
    Ok(endpoint)
}

impl Client for AnthropicClient {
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

impl ObservedClient for AnthropicClient {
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

impl fmt::Debug for AnthropicClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AnthropicClient")
            .field("model", &self.settings.model().as_str())
            .field("endpoint", &format_args!("{}", self.endpoint))
            .finish_non_exhaustive()
    }
}
