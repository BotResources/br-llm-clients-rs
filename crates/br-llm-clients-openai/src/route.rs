use br_llm_clients_common_call::Endpoint;
use br_llm_clients_common_http::ConfigError;

use crate::build_error::OpenAiBuildError;

const DEFAULT_BASE: &str = "https://api.openai.com";

fn invalid(error: ConfigError) -> OpenAiBuildError {
    let reason = match error {
        ConfigError::InvalidEndpoint { text } => text,
        other => other.to_string(),
    };
    OpenAiBuildError::InvalidEndpoint { reason }
}

pub(crate) fn base_of(base: Option<Endpoint>) -> Result<Endpoint, OpenAiBuildError> {
    match base {
        Some(base) => Ok(base),
        None => Endpoint::https(DEFAULT_BASE).map_err(invalid),
    }
}

pub(crate) fn responses_endpoint(base: Endpoint) -> Result<Endpoint, OpenAiBuildError> {
    base.join_segment("v1")
        .and_then(|versioned| versioned.join_segment("responses"))
        .map_err(invalid)
}
