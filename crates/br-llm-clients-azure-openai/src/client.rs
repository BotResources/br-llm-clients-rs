use std::fmt;
use std::sync::Arc;

use br_llm_clients_common_call::{
    CallEndpoint, CallSpec, HttpClient, Layered, ObservedClient, RawUsageCell, run, run_observed,
};
use br_llm_clients_core::{
    BoxFuture, CallOutcome, Capabilities, CapabilitiesSpec, Client, ClientRequest, ClientSettings,
    StreamSink,
};

use crate::build_error::AzureOpenAiBuildError;
use crate::cache_section::responses_options;
use crate::config::AzureOpenAiConfig;
use crate::dialect::route_dialect;
use crate::hooks::AzureOpenAiHooks;
use crate::route::route_endpoint;
use crate::validate;
use crate::{PROVIDER_NAME, api::Route};

#[derive(Clone)]
pub struct AzureOpenAiClient {
    observed: CallEndpoint,
    spec: Arc<CallSpec>,
    settings: ClientSettings,
    capabilities: Capabilities,
    endpoint: String,
}

impl AzureOpenAiClient {
    pub fn new(
        settings: ClientSettings,
        config: AzureOpenAiConfig,
        http: HttpClient,
    ) -> Result<Self, AzureOpenAiBuildError> {
        let AzureOpenAiConfig {
            endpoint,
            key,
            api,
            version,
            capabilities,
            id_source,
        } = config;
        let authorizer = validate::key_authorizer(&key)?;
        let api_version = validate::api_version(&version)?;
        let route = api.route();
        let observed = CallEndpoint::new(PROVIDER_NAME, dialect_name(route), &endpoint);
        let endpoint = route_endpoint(endpoint, route, api_version, settings.model().as_str())?;
        let parsed = responses_options(&settings);
        let dialect = route_dialect(&settings, api, parsed.clone().ok().flatten())?;
        parsed?;
        let endpoint_text = endpoint.to_string();
        let declared = match &capabilities {
            Some(capabilities) => without_compaction(capabilities),
            None => Capabilities::nothing(),
        };
        let layered = Layered::new(
            dialect,
            AzureOpenAiHooks::new(
                capabilities.as_ref().map(without_compaction),
                settings.clone(),
                route,
            ),
        );
        let spec = CallSpec::new(Arc::new(layered), endpoint, Arc::new(authorizer), http)
            .with_provider(PROVIDER_NAME)
            .with_secrets(vec![key]);
        let spec = match id_source {
            Some(ids) => spec.with_id_source(ids),
            None => spec,
        };
        Ok(Self {
            spec: Arc::new(spec),
            settings,
            capabilities: declared,
            endpoint: endpoint_text,
            observed,
        })
    }
}

fn dialect_name(route: Route) -> &'static str {
    match route {
        Route::ChatCompletions => br_llm_clients_api_openai_chat_completions::DIALECT_NAME,
        Route::Responses => br_llm_clients_api_openai_responses::DIALECT_NAME,
    }
}

impl Client for AzureOpenAiClient {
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

impl ObservedClient for AzureOpenAiClient {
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

impl fmt::Debug for AzureOpenAiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AzureOpenAiClient")
            .field("deployment", self.settings.model())
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

fn without_compaction(capabilities: &Capabilities) -> Capabilities {
    Capabilities::normalized(CapabilitiesSpec {
        compaction: false,
        ..capabilities.spec().clone()
    })
}
