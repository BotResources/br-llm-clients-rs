use br_llm_clients_api_anthropic_messages::MessagesCacheOptions;
use br_llm_clients_api_openai_responses::ResponsesCacheOptions;
use br_llm_clients_core::{CacheRequirement, ClientSettings};

use crate::PROVIDER_NAME;
use crate::build_error::LiteLlmBuildError;

const MESSAGES_MEMBER: &str = "messages";
const RESPONSES_MEMBER: &str = "responses";

/// The members of the section of this library that a client uses.
/// Both members are validated at build; they are kept only when the cache is required.
#[derive(Debug, Default)]
pub(crate) struct CacheSection {
    pub(crate) messages: Option<MessagesCacheOptions>,
    pub(crate) responses: Option<ResponsesCacheOptions>,
}

pub(crate) fn read(settings: &ClientSettings) -> Result<CacheSection, LiteLlmBuildError> {
    let Some(section) = settings.cache_options().get(PROVIDER_NAME) else {
        return Ok(CacheSection::default());
    };
    let Some(members) = section.as_object() else {
        return Err(refused(format!(
            "the section `{PROVIDER_NAME}` is not a JSON object"
        )));
    };
    if let Some(unknown) = members
        .keys()
        .find(|name| name.as_str() != MESSAGES_MEMBER && name.as_str() != RESPONSES_MEMBER)
    {
        return Err(refused(format!(
            "the section `{PROVIDER_NAME}` holds the member `{unknown}`, which it does not define"
        )));
    }
    let messages = members
        .get(MESSAGES_MEMBER)
        .map(MessagesCacheOptions::from_json)
        .transpose()
        .map_err(|error| refused(format!("`{PROVIDER_NAME}.{MESSAGES_MEMBER}`: {error}")))?;
    let responses = members
        .get(RESPONSES_MEMBER)
        .map(ResponsesCacheOptions::from_json)
        .transpose()
        .map_err(|error| refused(format!("`{PROVIDER_NAME}.{RESPONSES_MEMBER}`: {error}")))?;
    Ok(match settings.cache() {
        CacheRequirement::Required => CacheSection {
            messages,
            responses,
        },
        _ => CacheSection::default(),
    })
}

fn refused(reason: String) -> LiteLlmBuildError {
    LiteLlmBuildError::InvalidCacheOptions { reason }
}
