use std::time::Duration;

use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;

use crate::{
    BedrockClient, BedrockConfig, BedrockCredential, Endpoint, HttpClient, PROVIDER_NAME, Secret,
};

fn client(config: BedrockConfig) -> BedrockClient {
    let settings = ClientSettings::new(
        ModelName::new("eu.anthropic.claude-haiku-5-5").expect("model"),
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
    BedrockClient::new(settings, config, http).expect("client")
}

fn config() -> BedrockConfig {
    BedrockConfig::new(
        "eu-north-1",
        BedrockCredential::ApiKey(Secret::new("bedrock-api-key-0123456789").expect("key")),
    )
}

#[test]
fn given_a_region_and_no_base_when_built_then_the_endpoint_is_the_runtime_host_of_the_region() {
    let client = client(config());
    let endpoint = client.endpoint();
    assert_eq!(endpoint.provider(), "aws-bedrock");
    assert_eq!(endpoint.dialect(), "anthropic-messages");
    assert_eq!(
        endpoint.base_url(),
        "https://bedrock-runtime.eu-north-1.amazonaws.com/"
    );
    assert_eq!(endpoint.region(), Some("eu-north-1"));
}

#[test]
fn given_a_base_when_built_then_the_endpoint_gives_that_base_and_the_same_region() {
    let base = Endpoint::https("https://vpce.example/bedrock/").expect("base");
    let client = client(config().with_base(base));
    assert_eq!(
        client.endpoint().base_url(),
        "https://vpce.example/bedrock/"
    );
    assert_eq!(client.endpoint().region(), Some("eu-north-1"));
}

#[test]
fn given_a_client_when_debugged_then_its_text_is_unchanged() {
    let client = client(config());
    assert_eq!(
        format!("{client:?}"),
        "BedrockClient { model: ModelName(\"eu.anthropic.claude-haiku-5-5\"), region: \"eu-north-1\", base_override: false }"
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_aws_bedrock() {
    assert_eq!(PROVIDER_NAME, "aws-bedrock");
}
