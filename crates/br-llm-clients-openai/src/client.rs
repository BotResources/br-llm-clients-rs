use std::fmt;
use std::sync::Arc;

use br_llm_clients_api_openai_responses::{DIALECT_NAME, OpenAiResponses};
use br_llm_clients_common_call::{
    CallEndpoint, CallSpec, HttpClient, Layered, ObservedClient, RawUsageCell, run, run_observed,
};
use br_llm_clients_common_http::BearerAuthorizer;
use br_llm_clients_core::{
    BoxFuture, CallOutcome, Capabilities, CapabilitiesSpec, Client, ClientRequest, ClientSettings,
    StreamSink,
};

use crate::PROVIDER_NAME;
use crate::build_error::OpenAiBuildError;
use crate::cache_section::responses_options;
use crate::config::OpenAiConfig;
use crate::hooks::OpenAiHooks;
use crate::options::{OptionInputs, dialect_options};
use crate::route::{base_of, responses_endpoint};
use crate::validate;

const ORGANIZATION_HEADER: &str = "OpenAI-Organization";
const PROJECT_HEADER: &str = "OpenAI-Project";

#[derive(Clone)]
pub struct OpenAiClient {
    observed: CallEndpoint,
    spec: Arc<CallSpec>,
    settings: ClientSettings,
    capabilities: Capabilities,
    endpoint: String,
}

impl OpenAiClient {
    pub fn new(
        settings: ClientSettings,
        config: OpenAiConfig,
        http: HttpClient,
    ) -> Result<Self, OpenAiBuildError> {
        let OpenAiConfig {
            key,
            profile,
            base,
            organization,
            project,
            service_tier,
            extra_body,
            id_source,
        } = config;
        validate::credential(&key)?;
        validate::header_value(organization.as_deref(), |reason| {
            OpenAiBuildError::InvalidOrganization { reason }
        })?;
        validate::header_value(project.as_deref(), |reason| {
            OpenAiBuildError::InvalidProject { reason }
        })?;
        let base = base_of(base)?;
        let observed = CallEndpoint::new(PROVIDER_NAME, DIALECT_NAME, &base);
        let endpoint = responses_endpoint(base)?;
        let options = dialect_options(OptionInputs {
            profile: &profile,
            cache: responses_options(&settings)?,
            service_tier,
            extra_body,
        })?;
        let endpoint_text = endpoint.to_string();
        let mut headers = Vec::new();
        if let Some(value) = organization {
            headers.push((ORGANIZATION_HEADER.to_owned(), value));
        }
        if let Some(value) = project {
            headers.push((PROJECT_HEADER.to_owned(), value));
        }
        let capabilities = without_compaction(&profile.into_capabilities());
        let dialect = Layered::new(
            Arc::new(OpenAiResponses::new(&settings, options)),
            OpenAiHooks::new(capabilities.clone(), settings.clone()),
        );
        let spec = CallSpec::new(
            Arc::new(dialect),
            endpoint,
            Arc::new(BearerAuthorizer::new(&key)),
            http,
        )
        .with_provider(PROVIDER_NAME)
        .with_extra_headers(headers)
        .with_secrets(vec![key]);
        let spec = match id_source {
            Some(ids) => spec.with_id_source(ids),
            None => spec,
        };
        Ok(Self {
            spec: Arc::new(spec),
            settings,
            capabilities,
            endpoint: endpoint_text,
            observed,
        })
    }
}

impl Client for OpenAiClient {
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

impl ObservedClient for OpenAiClient {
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

impl fmt::Debug for OpenAiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAiClient")
            .field("model", self.settings.model())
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
