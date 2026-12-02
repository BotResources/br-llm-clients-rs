use br_llm_clients_api_openai_responses::{
    Map, Options, ReasoningParameter, ReasoningSummary, ResponsesCacheOptions, ServiceTier, Value,
};

use crate::build_error::OpenAiBuildError;
use crate::profile::ModelProfile;

pub(crate) struct OptionInputs<'a> {
    pub(crate) profile: &'a ModelProfile,
    pub(crate) cache: Option<ResponsesCacheOptions>,
    pub(crate) service_tier: Option<ServiceTier>,
    pub(crate) extra_body: Map<String, Value>,
}

pub(crate) fn dialect_options(inputs: OptionInputs<'_>) -> Result<Options, OpenAiBuildError> {
    let reasoning_parameter = inputs.profile.reasoning_parameter();
    let reasoning_summary = match reasoning_parameter {
        ReasoningParameter::Omitted => ReasoningSummary::None,
        _ => inputs.profile.reasoning_summary(),
    };
    let mut options = Options::default();
    options.reasoning_parameter = reasoning_parameter;
    options.reasoning_summary = reasoning_summary;
    if let Some(cache) = inputs.cache {
        options.prompt_cache_key = cache.key().map(str::to_owned);
        options.cache_mode = cache.mode();
    }
    options.service_tier = inputs.service_tier;
    options
        .with_extra_body(inputs.extra_body)
        .map_err(|error| OpenAiBuildError::InvalidExtraBody {
            reason: error.to_string(),
        })
}
