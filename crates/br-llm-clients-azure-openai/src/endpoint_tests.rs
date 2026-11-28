use std::time::Duration;

use br_llm_clients_common_call::{Endpoint, HttpClient, ObservedClient, Secret};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;

use crate::{
    AzureOpenAiApi, AzureOpenAiClient, AzureOpenAiConfig, AzureOpenAiVersion,
    ChatCompletionsOptions, PROVIDER_NAME, ReasoningTable, ResponsesOptions,
};

fn client(api: AzureOpenAiApi, version: AzureOpenAiVersion) -> AzureOpenAiClient {
    let settings = ClientSettings::new(
        ModelName::new("gpt-6-1-sol").expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http");
    let config = AzureOpenAiConfig::new(
        Endpoint::https("https://res.openai.azure.com/").expect("endpoint"),
        Secret::new("azure-key-0123456789").expect("key"),
        api,
        version,
    );
    AzureOpenAiClient::new(settings, config, http).expect("client")
}

fn chat() -> AzureOpenAiApi {
    AzureOpenAiApi::ChatCompletions(ChatCompletionsOptions::new(ReasoningTable::openai_effort()))
}

fn responses() -> AzureOpenAiApi {
    AzureOpenAiApi::Responses(ResponsesOptions::default())
}

fn dated() -> AzureOpenAiVersion {
    AzureOpenAiVersion::Dated("2024-12-01-preview".to_owned())
}

#[test]
fn given_the_responses_route_when_built_then_the_endpoint_is_the_resource_with_the_responses_dialect()
 {
    for version in [AzureOpenAiVersion::V1, dated()] {
        let client = client(responses(), version);
        let endpoint = client.endpoint();
        assert_eq!(endpoint.provider(), "azure-openai");
        assert_eq!(endpoint.dialect(), "openai-responses");
        assert_eq!(endpoint.base_url(), "https://res.openai.azure.com/");
        assert_eq!(endpoint.region(), None);
    }
}

#[test]
fn given_the_chat_completions_route_when_built_on_either_form_then_the_dialect_is_chat_completions()
{
    for version in [AzureOpenAiVersion::V1, dated()] {
        let client = client(chat(), version);
        assert_eq!(client.endpoint().dialect(), "openai-chat-completions");
        assert_eq!(
            client.endpoint().base_url(),
            "https://res.openai.azure.com/"
        );
        assert_eq!(client.endpoint().region(), None);
    }
}

#[test]
fn given_a_client_when_debugged_then_its_text_is_unchanged() {
    let client = client(chat(), AzureOpenAiVersion::V1);
    assert_eq!(
        format!("{client:?}"),
        "AzureOpenAiClient { deployment: ModelName(\"gpt-6-1-sol\"), endpoint: \"https://res.openai.azure.com/openai/v1/chat/completions\", .. }"
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_azure_openai() {
    assert_eq!(PROVIDER_NAME, "azure-openai");
}
