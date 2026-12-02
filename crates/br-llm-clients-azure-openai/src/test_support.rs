use std::time::Duration;

use br_llm_clients_common_call::{HttpClient, Secret};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use serde_json::Value;

use crate::test_wire::{Capture, model};
use crate::{
    AzureOpenAiApi, AzureOpenAiBuildError, AzureOpenAiClient, AzureOpenAiConfig,
    AzureOpenAiVersion, Capabilities, ChatCompletionsOptions, ReasoningTable, ResponsesOptions,
};

pub(crate) fn http() -> HttpClient {
    HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http")
}

pub(crate) fn chat() -> AzureOpenAiApi {
    AzureOpenAiApi::ChatCompletions(ChatCompletionsOptions::new(ReasoningTable::openai_effort()))
}

pub(crate) fn responses(options: ResponsesOptions) -> AzureOpenAiApi {
    AzureOpenAiApi::Responses(options)
}

pub(crate) fn settings(cache: CacheRequirement, section: Option<(&str, Value)>) -> ClientSettings {
    let settings = ClientSettings::new(
        model("gpt-6-1-sol"),
        ReasoningLevel::Off,
        cache,
        MaxOutputTokens::new(64).expect("max"),
    );
    match section {
        Some((name, value)) => {
            settings.with_cache_options([(name.to_owned(), value)].into_iter().collect())
        }
        None => settings,
    }
}

pub(crate) fn build(
    settings: ClientSettings,
    api: AzureOpenAiApi,
    capture: Option<&Capture>,
    capabilities: Option<Capabilities>,
) -> Result<AzureOpenAiClient, AzureOpenAiBuildError> {
    let endpoint = match capture {
        Some(capture) => capture.base(),
        None => br_llm_clients_common_call::Endpoint::https("https://res.openai.azure.com/")
            .expect("endpoint"),
    };
    let mut config = AzureOpenAiConfig::new(
        endpoint,
        Secret::new("azure-key-0123456789").expect("key"),
        api,
        AzureOpenAiVersion::V1,
    );
    if let Some(capabilities) = capabilities {
        config = config.with_capabilities(capabilities);
    }
    AzureOpenAiClient::new(settings, config, http())
}
