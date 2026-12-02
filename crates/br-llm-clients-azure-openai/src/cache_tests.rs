use br_llm_clients_core::{CacheRequirement, Client};
use serde_json::{Value, json};

use crate::test_support::{build, chat, responses, settings};
use crate::test_wire::{Capture, IgnoreSink, hello};
use crate::{AzureOpenAiApi, AzureOpenAiBuildError, PromptCacheMode, ResponsesOptions};

fn caller_options() -> ResponsesOptions {
    let mut options = ResponsesOptions::default();
    options.prompt_cache_key = Some("caller-key".to_owned());
    options.cache_mode = Some(PromptCacheMode::Implicit);
    options
}

async fn body_for(
    api: AzureOpenAiApi,
    cache: CacheRequirement,
    section: Option<(&str, Value)>,
) -> Value {
    let capture = Capture::start();
    let client = build(settings(cache, section), api, Some(&capture), None).expect("client");
    let _ = client.call(&hello(vec![]), &mut IgnoreSink).await;
    capture.only_body()
}

#[tokio::test]
async fn given_required_and_a_section_when_called_on_responses_then_the_member_replaces_both_caller_values()
 {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let body = body_for(
        responses(caller_options()),
        CacheRequirement::Required,
        Some(("azure-openai", section)),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("k-1"));
    assert_eq!(body["prompt_cache_options"], json!({"mode": "explicit"}));
}

#[tokio::test]
async fn given_a_member_with_only_a_key_when_called_then_the_mode_of_the_caller_is_not_kept() {
    let section = json!({"responses": {"key": "k-1"}});
    let body = body_for(
        responses(caller_options()),
        CacheRequirement::Required,
        Some(("azure-openai", section)),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("k-1"));
    assert!(body.get("prompt_cache_options").is_none());
}

#[tokio::test]
async fn given_not_required_when_called_then_the_caller_options_go_unchanged() {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let body = body_for(
        responses(caller_options()),
        CacheRequirement::NotRequired,
        Some(("azure-openai", section)),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("caller-key"));
    assert_eq!(body["prompt_cache_options"], json!({"mode": "implicit"}));
}

#[tokio::test]
async fn given_no_section_when_called_then_the_caller_options_are_the_default() {
    let body = body_for(
        responses(caller_options()),
        CacheRequirement::Required,
        None,
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("caller-key"));
    assert_eq!(body["prompt_cache_options"], json!({"mode": "implicit"}));
}

#[tokio::test]
async fn given_a_section_with_no_responses_member_when_called_then_the_caller_options_are_kept() {
    let body = body_for(
        responses(caller_options()),
        CacheRequirement::Required,
        Some(("azure-openai", json!({}))),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("caller-key"));
}

#[tokio::test]
async fn given_an_accepted_section_when_called_on_the_chat_route_then_the_body_is_the_same() {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let with = body_for(
        chat(),
        CacheRequirement::Required,
        Some(("azure-openai", section)),
    )
    .await;
    let without = body_for(chat(), CacheRequirement::Required, None).await;
    assert_eq!(with, without);
}

#[tokio::test]
async fn given_the_section_of_another_provider_when_called_then_it_is_ignored_even_if_invalid() {
    let body = body_for(
        responses(caller_options()),
        CacheRequirement::Required,
        Some(("openai", json!("nonsense"))),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("caller-key"));
}

#[test]
fn given_an_invalid_own_section_when_built_then_invalid_cache_options_on_both_routes_whatever_the_requirement()
 {
    let invalid = [
        json!("text"),
        json!({"messages": {}}),
        json!({"responses": []}),
        json!({"responses": {"ttl": 1}}),
        json!({"responses": {"mode": "off"}}),
    ];
    for section in invalid {
        for cache in [CacheRequirement::Required, CacheRequirement::NotRequired] {
            for api in [chat(), responses(ResponsesOptions::default())] {
                let result = build(
                    settings(cache, Some(("azure-openai", section.clone()))),
                    api,
                    None,
                    None,
                );
                assert!(
                    matches!(
                        result,
                        Err(AzureOpenAiBuildError::InvalidCacheOptions { .. })
                    ),
                    "{section}"
                );
            }
        }
    }
}

#[test]
fn given_an_invalid_section_when_refused_then_the_reason_names_the_member_and_holds_no_value() {
    let section = json!({"responses": {"key": "secret-value", "ttl": 1}});
    let Err(AzureOpenAiBuildError::InvalidCacheOptions { reason }) = build(
        settings(CacheRequirement::Required, Some(("azure-openai", section))),
        chat(),
        None,
        None,
    ) else {
        panic!("expected a refusal");
    };
    assert!(reason.contains("ttl"));
    assert!(!reason.contains("secret-value"));
}
