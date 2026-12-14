use std::fmt;
use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::{
    AnthropicMessages, DIALECT_NAME, MessagesOptions, ModelPlacement, VersionPlacement,
};
use br_llm_clients_common_auth::{TokenAuthorizer, TokenCache};
use br_llm_clients_common_call::{
    CallEndpoint, CallSpec, Endpoint, HttpClient, Layered, ObservedClient, RawUsageCell, Secret,
    SecretLog, run, run_observed,
};
use br_llm_clients_core::{
    BoxFuture, CallOutcome, Capabilities, Client, ClientRequest, ClientSettings, StreamSink,
};

use crate::PROVIDER_NAME;
use crate::build_error::VertexBuildError;
use crate::cache::VertexCache;
use crate::capabilities;
use crate::config::VertexConfig;
use crate::credential::VertexCredential;
use crate::google_token::GoogleTokenSource;
use crate::hooks::VertexHooks;
use crate::location;
use crate::project;
use crate::route::{base_of, predict_endpoint};
use crate::settings_cache::cache_of;

const VERTEX_VERSION: &str = "vertex-2023-10-16";

#[derive(Clone)]
pub struct VertexClient {
    observed: CallEndpoint,
    spec: Arc<CallSpec>,
    settings: ClientSettings,
    capabilities: Capabilities,
    project: String,
    location: String,
    base_override: bool,
}

struct Authorization {
    authorizer: TokenAuthorizer,
    secrets: Vec<Secret>,
    log: SecretLog,
}

impl VertexClient {
    pub fn new(
        settings: ClientSettings,
        config: VertexConfig,
        http: HttpClient,
    ) -> Result<Self, VertexBuildError> {
        let VertexConfig {
            project,
            location,
            credential,
            base,
            id_source,
            cache,
        } = config;
        project::check(&project)?;
        location::check(&location)?;
        let base_override = base.is_some();
        let base = base_of(&location, base)?;
        let observed = observed_endpoint(&location, &base);
        let endpoint = predict_endpoint(&project, &location, settings.model().as_str(), base)?;
        let authorization = authorization(credential, &http);
        let cache = cache_of(&settings, cache)?;
        let capabilities = capabilities::of_model(settings.model().as_str());
        let spec = CallSpec::new(
            Arc::new(vertex_dialect(&settings, cache, &capabilities)),
            endpoint,
            Arc::new(authorization.authorizer),
            http,
        )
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
            project,
            location,
            base_override,
            observed,
        })
    }
}

pub(crate) fn observed_endpoint(location: &str, base: &Endpoint) -> CallEndpoint {
    CallEndpoint::new(PROVIDER_NAME, DIALECT_NAME, base).with_region(location)
}

// The Anthropic dialect with the Vertex options, under the Vertex hooks: the dialect of
// every call of the client.
pub(crate) fn vertex_dialect(
    settings: &ClientSettings,
    cache: VertexCache,
    capabilities: &Capabilities,
) -> Layered<VertexHooks> {
    Layered::new(
        Arc::new(AnthropicMessages::with_options(
            settings,
            dialect_options(cache, capabilities.compaction()),
        )),
        VertexHooks::new(capabilities.clone(), settings.clone()),
    )
}

pub(crate) fn dialect_options(cache: VertexCache, native_compaction: bool) -> MessagesOptions {
    let options = MessagesOptions::new()
        .with_model_placement(ModelPlacement::Omitted)
        .with_version_placement(VersionPlacement::Body(VERTEX_VERSION.to_owned()))
        .with_cache_ttl(cache.messages().ttl());
    if native_compaction {
        options.with_native_compaction(PROVIDER_NAME)
    } else {
        options
    }
}

fn authorization(credential: VertexCredential, http: &HttpClient) -> Authorization {
    let log = SecretLog::new();
    match credential {
        VertexCredential::ServiceAccount(key) => {
            let source = GoogleTokenSource::new(key, http.clone(), log.clone());
            let cache = TokenCache::new(Arc::new(source));
            let secrets = cache.secrets();
            let observed = log.clone();
            let authorizer = TokenAuthorizer::bearer(cache)
                .with_token_observer(Arc::new(move |token: &Secret| observed.record(token)));
            Authorization {
                authorizer,
                secrets,
                log,
            }
        }
    }
}

impl Client for VertexClient {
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

impl ObservedClient for VertexClient {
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

impl fmt::Debug for VertexClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VertexClient")
            .field("model", self.settings.model())
            .field("project", &self.project)
            .field("location", &self.location)
            .field("base_override", &self.base_override)
            .finish()
    }
}
