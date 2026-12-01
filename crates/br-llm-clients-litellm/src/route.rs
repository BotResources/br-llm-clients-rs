use std::sync::Arc;

use br_llm_clients_api_anthropic_messages::AnthropicMessages;
use br_llm_clients_api_openai_chat_completions::ChatCompletionsDialect;
use br_llm_clients_api_openai_responses::OpenAiResponses;
use br_llm_clients_common_call::Dialect;
use br_llm_clients_common_http::Endpoint;
use br_llm_clients_core::ClientSettings;

use crate::api_family::ApiFamily;
use crate::build_error::LiteLlmBuildError;
use crate::cache_section::CacheSection;

pub(crate) fn route_endpoint(
    base: &Endpoint,
    family: &ApiFamily,
) -> Result<Endpoint, LiteLlmBuildError> {
    family
        .route()
        .iter()
        .try_fold(base.clone(), |endpoint, segment| {
            endpoint.join_segment(segment)
        })
        .map_err(|_| LiteLlmBuildError::InvalidEndpoint {
            reason: "the endpoint of the route is longer than the limit of an endpoint".to_owned(),
        })
}

pub(crate) fn route_dialect(
    settings: &ClientSettings,
    family: &ApiFamily,
    cache: &CacheSection,
) -> Result<Arc<dyn Dialect>, LiteLlmBuildError> {
    match family {
        ApiFamily::ChatCompletions(options) => {
            ChatCompletionsDialect::new(settings.clone(), options.clone())
                .map(|dialect| Arc::new(dialect) as Arc<dyn Dialect>)
                .map_err(|error| LiteLlmBuildError::InvalidDialectOptions {
                    reason: error.to_string(),
                })
        }
        ApiFamily::Responses(options) => {
            let mut options = options.clone();
            if let Some(responses) = &cache.responses {
                options.prompt_cache_key = responses.key().map(str::to_owned);
                options.cache_mode = responses.mode();
            }
            Ok(Arc::new(OpenAiResponses::new(settings, options)))
        }
        ApiFamily::Messages(options) => {
            let options = match &cache.messages {
                Some(messages) => options.clone().with_cache_ttl(messages.ttl()),
                None => options.clone(),
            };
            Ok(Arc::new(AnthropicMessages::with_options(settings, options)))
        }
    }
}
