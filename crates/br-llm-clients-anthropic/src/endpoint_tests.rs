use std::time::Duration;

use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_common_http::{Endpoint, HttpClient, HttpConfig, Secret};
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;

use crate::{AnthropicClient, AnthropicConfig, PROVIDER_NAME};

fn client(config: AnthropicConfig) -> AnthropicClient {
    let settings = ClientSettings::new(
        ModelName::new("claude-haiku-5-5").expect("model"),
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
    AnthropicClient::new(settings, config, http).expect("client")
}

fn key() -> Secret {
    Secret::new("sk-ant-test-0123456789").expect("key")
}

#[test]
fn given_no_base_when_built_then_the_endpoint_is_the_default_base_with_no_region() {
    let client = client(AnthropicConfig::new(key()));
    let endpoint = client.endpoint();
    assert_eq!(endpoint.provider(), "anthropic");
    assert_eq!(endpoint.dialect(), "anthropic-messages");
    assert_eq!(endpoint.base_url(), "https://api.anthropic.com/");
    assert_eq!(endpoint.region(), None);
}

#[test]
fn given_a_base_when_built_then_the_endpoint_gives_that_base() {
    let base = Endpoint::https("https://gw.example/anthropic/").expect("base");
    let client = client(AnthropicConfig::new(key()).with_base(base));
    assert_eq!(
        client.endpoint().base_url(),
        "https://gw.example/anthropic/"
    );
}

#[test]
fn given_a_client_when_debugged_then_its_text_is_unchanged() {
    let client = client(AnthropicConfig::new(key()));
    assert_eq!(
        format!("{client:?}"),
        "AnthropicClient { model: \"claude-haiku-5-5\", endpoint: https://api.anthropic.com/v1/messages, .. }"
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_anthropic() {
    assert_eq!(PROVIDER_NAME, "anthropic");
}
