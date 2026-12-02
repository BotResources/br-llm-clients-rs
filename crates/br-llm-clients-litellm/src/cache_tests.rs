use br_llm_clients_core::{CacheRequirement, Client};
use serde_json::{Value, json};

use crate::test_support::{build, chat, settings};
use crate::test_wire::{Capture, IgnoreSink, hello};
use crate::{ApiFamily, LiteLlmBuildError, MessagesOptions, Options, PromptCacheMode};

fn messages() -> ApiFamily {
    ApiFamily::Messages(MessagesOptions::default())
}

fn responses_with_caller_values() -> ApiFamily {
    let mut options = Options::default();
    options.prompt_cache_key = Some("caller-key".to_owned());
    options.cache_mode = Some(PromptCacheMode::Implicit);
    ApiFamily::Responses(options)
}

async fn body_for(
    family: ApiFamily,
    cache: CacheRequirement,
    section: Option<(&str, Value)>,
) -> Value {
    let capture = Capture::start();
    let client = build(settings(cache, section), family, Some(&capture), None).expect("client");
    let _ = client.call(&hello(vec![]), &mut IgnoreSink).await;
    capture.only_body()
}

#[tokio::test]
async fn given_required_and_a_responses_member_when_called_on_responses_then_it_replaces_both_caller_values()
 {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let body = body_for(
        responses_with_caller_values(),
        CacheRequirement::Required,
        Some(("litellm", section)),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("k-1"));
    assert_eq!(body["prompt_cache_options"], json!({"mode": "explicit"}));
}

#[tokio::test]
async fn given_a_responses_member_with_only_a_key_when_called_then_the_caller_mode_is_not_kept() {
    let section = json!({"responses": {"key": "k-1"}});
    let body = body_for(
        responses_with_caller_values(),
        CacheRequirement::Required,
        Some(("litellm", section)),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("k-1"));
    assert!(body.get("prompt_cache_options").is_none());
}

#[tokio::test]
async fn given_not_required_or_no_member_when_called_on_responses_then_the_caller_values_go_unchanged()
 {
    let section = json!({"responses": {"key": "k-1", "mode": "explicit"}});
    let not_required = body_for(
        responses_with_caller_values(),
        CacheRequirement::NotRequired,
        Some(("litellm", section)),
    )
    .await;
    let no_member = body_for(
        responses_with_caller_values(),
        CacheRequirement::Required,
        Some(("litellm", json!({"messages": {"ttl": "1h"}}))),
    )
    .await;
    let no_section = body_for(
        responses_with_caller_values(),
        CacheRequirement::Required,
        None,
    )
    .await;
    for body in [not_required, no_member, no_section] {
        assert_eq!(body["prompt_cache_key"], json!("caller-key"));
        assert_eq!(body["prompt_cache_options"], json!({"mode": "implicit"}));
    }
}

#[tokio::test]
async fn given_required_and_a_messages_member_when_called_on_messages_then_the_lifetime_replaces_the_caller_one()
 {
    let long = body_for(
        messages(),
        CacheRequirement::Required,
        Some(("litellm", json!({"messages": {"ttl": "1h"}}))),
    )
    .await;
    let default = body_for(messages(), CacheRequirement::Required, None).await;
    let not_required = body_for(
        messages(),
        CacheRequirement::NotRequired,
        Some(("litellm", json!({"messages": {"ttl": "1h"}}))),
    )
    .await;
    assert!(long.to_string().contains("\"ttl\":\"1h\""));
    assert!(!default.to_string().contains("\"ttl\":\"1h\""));
    assert_eq!(
        not_required,
        body_for(messages(), CacheRequirement::NotRequired, None).await
    );
}

#[tokio::test]
async fn given_an_accepted_section_when_called_on_the_chat_route_then_the_body_is_the_same() {
    let section = json!({"messages": {"ttl": "1h"}, "responses": {"key": "k-1"}});
    let with = body_for(
        chat(),
        CacheRequirement::Required,
        Some(("litellm", section)),
    )
    .await;
    let without = body_for(chat(), CacheRequirement::Required, None).await;
    assert_eq!(with, without);
}

#[tokio::test]
async fn given_the_section_of_another_provider_when_called_then_it_is_ignored_even_if_invalid() {
    let body = body_for(
        responses_with_caller_values(),
        CacheRequirement::Required,
        Some(("openai", json!("nonsense"))),
    )
    .await;
    assert_eq!(body["prompt_cache_key"], json!("caller-key"));
}

#[test]
fn given_an_invalid_own_section_when_built_then_invalid_cache_options_on_every_family_whatever_the_requirement()
 {
    let invalid = [
        json!("text"),
        json!({"chat": {}}),
        json!({"messages": []}),
        json!({"messages": {"ttl": "2h"}}),
        json!({"messages": {"key": "x"}}),
        json!({"responses": {"mode": "off"}}),
        json!({"responses": {"ttl": 1}}),
    ];
    for section in invalid {
        for cache in [CacheRequirement::Required, CacheRequirement::NotRequired] {
            for family in [chat(), messages(), responses_with_caller_values()] {
                let result = build(
                    settings(cache, Some(("litellm", section.clone()))),
                    family,
                    None,
                    None,
                );
                assert!(
                    matches!(result, Err(LiteLlmBuildError::InvalidCacheOptions { .. })),
                    "{section}"
                );
            }
        }
    }
}

#[test]
fn given_an_invalid_section_when_refused_then_the_reason_names_the_member_and_holds_no_value() {
    let section = json!({"responses": {"key": "secret-value", "ttl": 1}});
    let Err(LiteLlmBuildError::InvalidCacheOptions { reason }) = build(
        settings(CacheRequirement::Required, Some(("litellm", section))),
        chat(),
        None,
        None,
    ) else {
        panic!("expected a refusal");
    };
    assert!(reason.contains("ttl"));
    assert!(!reason.contains("secret-value"));
}
