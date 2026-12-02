use std::time::Duration;

use br_llm_clients_common_http::{HttpClient, HttpConfig, Secret};
use br_llm_clients_core::{
    CacheRequirement, Client, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::capabilities::capabilities_of;
use crate::{AnthropicClient, AnthropicConfig};

const DECLARED: [&str; 4] = [
    "claude-fable-5-1",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
];

fn client_of(model: &str) -> AnthropicClient {
    let settings = ClientSettings::new(
        ModelName::new(model).expect("model"),
        ReasoningLevel::Low,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let second = Duration::from_secs(5);
    let http = HttpClient::new(HttpConfig::new(second, second, second)).expect("http");
    let key = Secret::new("sk-ant-test-0123456789").expect("key");
    AnthropicClient::new(settings, AnthropicConfig::new(key), http).expect("client")
}

#[test]
fn given_each_declared_model_when_its_capabilities_are_read_then_compaction_is_declared() {
    for model in DECLARED {
        assert!(capabilities_of(model).compaction(), "{model}");
    }
}

#[test]
fn given_a_model_the_table_does_not_hold_when_its_capabilities_are_read_then_compaction_is_false() {
    assert!(!capabilities_of("claude-unlisted-9-9").compaction());
}

#[test]
fn given_a_client_when_its_capabilities_are_read_then_they_equal_the_declaration_of_its_model() {
    for model in DECLARED.into_iter().chain(["claude-unlisted-9-9"]) {
        assert_eq!(
            client_of(model).capabilities(),
            capabilities_of(model),
            "{model}"
        );
    }
}
