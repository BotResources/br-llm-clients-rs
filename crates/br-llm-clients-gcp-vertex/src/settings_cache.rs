use br_llm_clients_api_anthropic_messages::{MessagesCacheOptions, OptionsError};
use br_llm_clients_core::ClientSettings;
use serde_json::Value;

use crate::PROVIDER_NAME;
use crate::build_error::VertexBuildError;
use crate::cache::VertexCache;

const MESSAGES: &str = "messages";

pub(crate) fn cache_of(
    settings: &ClientSettings,
    default: VertexCache,
) -> Result<VertexCache, VertexBuildError> {
    let Some(section) = settings.cache_options().get(PROVIDER_NAME) else {
        return Ok(default);
    };
    let Value::Object(members) = section else {
        return Err(VertexBuildError::cache_options(format!(
            "the section `{PROVIDER_NAME}` is not a JSON object"
        )));
    };
    if let Some(unknown) = members.keys().find(|member| member.as_str() != MESSAGES) {
        return Err(VertexBuildError::cache_options(format!(
            "the section `{PROVIDER_NAME}` holds the member `{unknown}`, which is not known"
        )));
    }
    match members.get(MESSAGES) {
        None => Ok(VertexCache::default()),
        Some(messages) => MessagesCacheOptions::from_json(messages)
            .map(VertexCache::new)
            .map_err(refused),
    }
}

fn refused(error: OptionsError) -> VertexBuildError {
    let at = match error {
        OptionsError::InvalidCacheOption {
            member: Some(member),
        } => format!("{MESSAGES}.{member}"),
        _ => MESSAGES.to_owned(),
    };
    VertexBuildError::cache_options(format!(
        "the section `{PROVIDER_NAME}` is refused at the member `{at}`"
    ))
}
