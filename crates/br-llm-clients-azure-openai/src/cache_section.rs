use br_llm_clients_api_openai_responses::ResponsesCacheOptions;
use br_llm_clients_core::{CacheRequirement, ClientSettings};

use crate::PROVIDER_NAME;
use crate::build_error::AzureOpenAiBuildError;

const RESPONSES_MEMBER: &str = "responses";

pub(crate) fn responses_options(
    settings: &ClientSettings,
) -> Result<Option<ResponsesCacheOptions>, AzureOpenAiBuildError> {
    let Some(section) = settings.cache_options().get(PROVIDER_NAME) else {
        return Ok(None);
    };
    let Some(members) = section.as_object() else {
        return Err(refused(format!(
            "the section `{PROVIDER_NAME}` is not a JSON object"
        )));
    };
    if let Some(unknown) = members
        .keys()
        .find(|name| name.as_str() != RESPONSES_MEMBER)
    {
        return Err(refused(format!(
            "the section `{PROVIDER_NAME}` holds the member `{unknown}`, which it does not define"
        )));
    }
    let Some(responses) = members.get(RESPONSES_MEMBER) else {
        return Ok(None);
    };
    let parsed = ResponsesCacheOptions::from_json(responses)
        .map_err(|error| refused(format!("`{PROVIDER_NAME}.{RESPONSES_MEMBER}`: {error}")))?;
    Ok(match settings.cache() {
        CacheRequirement::Required => Some(parsed),
        _ => None,
    })
}

fn refused(reason: String) -> AzureOpenAiBuildError {
    AzureOpenAiBuildError::InvalidCacheOptions { reason }
}
