use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::AnthropicMessages;
use br_llm_clients_common_call::{CallSpec, ObservedClient};
use br_llm_clients_common_http::HttpClient;

use crate::form::{Form, FormDialect};

/// What a provider gives the matrix. The groups (see `matrix`) are the same for every
/// provider; only the client, the dialect and the call spec of a reshaped body differ.
pub trait Provider {
    /// The provider name a native compaction records.
    fn name(&self) -> &'static str;

    /// The model and the place the calls go to, printed at the head of the run.
    fn describe(&self) -> String;

    /// The client as the platform builds it: cache required, lifetime of the configuration.
    fn client(&self, http: &HttpClient) -> Result<Box<dyn ObservedClient>, String>;

    /// The dialect as the client builds it, so that the bytes it encodes for a request with no
    /// compaction are the ones the client sends.
    fn dialect(&self) -> Result<AnthropicMessages, String>;

    /// A call spec to the endpoint of the client, with its authorization, whose dialect is
    /// the one of the client reshaped to `form`.
    fn form_spec(&self, form: Form, http: &HttpClient) -> Result<CallSpec, String>;
}

/// The dialect of the provider, with its body reshaped to `form`.
pub fn form_dialect(provider: &dyn Provider, form: Form) -> Result<FormDialect, String> {
    Ok(FormDialect::new(Arc::new(provider.dialect()?), form))
}
