use std::time::Duration;

use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{
    CacheRequirement, Client, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::capabilities::of_model;
use crate::{BedrockClient, BedrockConfig, BedrockCredential, HttpClient, Secret};

const WITH_COMPACTION: [&str; 6] = [
    "global.anthropic.claude-fable-5-1",
    "eu.anthropic.claude-opus-5-5",
    "us.anthropic.claude-sonnet-5-5",
    "anthropic.claude-haiku-5-5",
    "eu.anthropic.claude-opus-4-8",
    "anthropic.claude-opus-4-7",
];

const WITHOUT_COMPACTION: [&str; 2] = [
    "eu.anthropic.claude-haiku-4-5-20251001-v1:0",
    "eu.anthropic.claude-unlisted-9-9",
];

fn client_of(model: &str) -> BedrockClient {
    let settings = ClientSettings::new(
        ModelName::new(model).expect("model"),
        ReasoningLevel::Low,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let second = Duration::from_secs(5);
    let http = HttpClient::new(HttpConfig::new(second, second, second)).expect("http");
    let key = Secret::new("bedrock-api-key-0123456789").expect("key");
    let config = BedrockConfig::new("eu-north-1", BedrockCredential::ApiKey(key));
    BedrockClient::new(settings, config, http).expect("client")
}

#[test]
fn given_each_row_that_declares_compaction_when_read_then_compaction_is_true() {
    for model in WITH_COMPACTION {
        assert!(of_model(model).compaction(), "{model}");
    }
}

#[test]
fn given_haiku_4_5_or_an_unlisted_model_when_read_then_compaction_is_false() {
    for model in WITHOUT_COMPACTION {
        assert!(!of_model(model).compaction(), "{model}");
    }
}

#[test]
fn given_a_client_when_its_capabilities_are_read_then_they_equal_the_declaration_of_its_model() {
    for model in WITH_COMPACTION.into_iter().chain(WITHOUT_COMPACTION) {
        assert_eq!(client_of(model).capabilities(), of_model(model), "{model}");
    }
}
