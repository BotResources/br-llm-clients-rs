use std::time::Duration;

use br_llm_clients_common_call::{HttpClient, Secret};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{
    CacheRequirement, Client, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use serde_json::{Value, json};

use crate::test_wire::{Capture, IgnoreSink, hello, model};
use crate::{ModelProfile, OpenAiBuildError, OpenAiClient, OpenAiConfig};

fn http() -> HttpClient {
    HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http")
}

fn settings(cache: CacheRequirement, options: Option<(&str, Value)>) -> ClientSettings {
    let settings = ClientSettings::new(
        model("gpt-4.1-mini"),
        ReasoningLevel::Off,
        cache,
        MaxOutputTokens::new(64).expect("max"),
    );
    match options {
        Some((name, value)) => {
            settings.with_cache_options([(name.to_owned(), value)].into_iter().collect())
        }
        None => settings,
    }
}

fn build(
    settings: ClientSettings,
    capture: Option<&Capture>,
) -> Result<OpenAiClient, OpenAiBuildError> {
    let mut config = OpenAiConfig::new(
        Secret::new("sk-test-0123456789").expect("key"),
        ModelProfile::gpt_4_1_mini(),
    );
    if let Some(capture) = capture {
        config = config.with_base(capture.base());
    }
    OpenAiClient::new(settings, config, http())
}

async fn body_for(cache: CacheRequirement, options: Option<(&str, Value)>) -> Value {
    let capture = Capture::start();
    let client = build(settings(cache, options), Some(&capture)).expect("client");
    let _ = client.call(&hello(vec![]), &mut IgnoreSink).await;
    capture.only_body()
}

#[tokio::test]
async fn given_required_and_a_responses_section_when_called_then_the_body_holds_the_key_and_the_mode()
 {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let body = body_for(CacheRequirement::Required, Some(("openai", section))).await;
    assert_eq!(body["prompt_cache_key"], json!("k-1"));
    assert_eq!(body["prompt_cache_options"], json!({"mode": "explicit"}));
}

#[tokio::test]
async fn given_not_required_and_a_responses_section_when_called_then_the_body_holds_neither() {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let body = body_for(CacheRequirement::NotRequired, Some(("openai", section))).await;
    assert!(body.get("prompt_cache_key").is_none());
    assert!(body.get("prompt_cache_options").is_none());
}

#[tokio::test]
async fn given_no_section_when_called_then_the_body_holds_neither() {
    let body = body_for(CacheRequirement::Required, None).await;
    assert!(body.get("prompt_cache_key").is_none());
    assert!(body.get("prompt_cache_options").is_none());
}

#[tokio::test]
async fn given_a_section_with_only_a_key_when_called_then_no_mode_is_sent() {
    let section = json!({"responses": {"key": "k-2"}});
    let body = body_for(CacheRequirement::Required, Some(("openai", section))).await;
    assert_eq!(body["prompt_cache_key"], json!("k-2"));
    assert!(body.get("prompt_cache_options").is_none());
}

#[tokio::test]
async fn given_an_empty_section_when_called_then_the_body_holds_neither() {
    let body = body_for(CacheRequirement::Required, Some(("openai", json!({})))).await;
    assert!(body.get("prompt_cache_key").is_none());
}

#[tokio::test]
async fn given_the_section_of_another_provider_when_called_then_it_is_ignored_even_if_invalid() {
    for section in [
        json!("nonsense"),
        json!({"responses": 3}),
        json!({"key": "k"}),
    ] {
        let body = body_for(CacheRequirement::Required, Some(("azure-openai", section))).await;
        assert!(body.get("prompt_cache_key").is_none());
    }
}

#[test]
fn given_an_invalid_own_section_when_built_then_invalid_cache_options_whatever_the_requirement() {
    let invalid = [
        json!("text"),
        json!([]),
        json!({"messages": {}}),
        json!({"responses": "x"}),
        json!({"responses": {"ttl": 1}}),
        json!({"responses": {"key": 4}}),
        json!({"responses": {"mode": "off"}}),
    ];
    for section in invalid {
        for cache in [CacheRequirement::Required, CacheRequirement::NotRequired] {
            let result = build(settings(cache, Some(("openai", section.clone()))), None);
            assert!(
                matches!(result, Err(OpenAiBuildError::InvalidCacheOptions { .. })),
                "{section}"
            );
        }
    }
}

#[test]
fn given_an_invalid_section_when_refused_then_the_reason_names_the_member_and_holds_no_value() {
    let section = json!({"responses": {"key": "secret-value", "ttl": 1}});
    let Err(OpenAiBuildError::InvalidCacheOptions { reason }) = build(
        settings(CacheRequirement::Required, Some(("openai", section))),
        None,
    ) else {
        panic!("expected a refusal");
    };
    assert!(reason.contains("ttl"));
    assert!(!reason.contains("secret-value"));
}
