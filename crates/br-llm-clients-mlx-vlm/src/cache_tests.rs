use br_llm_clients_core::{CacheRequirement, Client};
use serde_json::{Value, json};

use crate::test_support::{build, settings};
use crate::test_wire::{Capture, IgnoreSink, hello};
use crate::{Capabilities, MlxVlmBuildError};

async fn body_for(section: Option<(&str, Value)>, cache: CacheRequirement) -> Value {
    let capture = Capture::start();
    let client = build(
        settings(section, cache),
        Some(&capture),
        Capabilities::everything(),
    )
    .expect("client");
    let _ = client.call(&hello(vec![]), &mut IgnoreSink).await;
    capture.only_body()
}

#[tokio::test]
async fn given_an_empty_own_section_when_called_then_the_body_is_the_one_of_settings_with_none() {
    for cache in [CacheRequirement::Required, CacheRequirement::NotRequired] {
        let with = body_for(Some(("mlx-vlm", json!({}))), cache).await;
        let without = body_for(None, cache).await;
        assert_eq!(with, without);
    }
}

#[tokio::test]
async fn given_the_section_of_another_provider_when_called_then_it_is_ignored_even_if_invalid() {
    for section in [json!("nonsense"), json!({"responses": 3})] {
        let with = body_for(Some(("openai", section)), CacheRequirement::Required).await;
        let without = body_for(None, CacheRequirement::Required).await;
        assert_eq!(with, without);
    }
}

#[test]
fn given_a_section_that_is_not_an_object_or_holds_a_member_when_built_then_invalid_cache_options_whatever_the_requirement()
 {
    for section in [
        json!("text"),
        json!([]),
        json!(null),
        json!({"responses": {}}),
        json!({"key": "k"}),
    ] {
        for cache in [CacheRequirement::Required, CacheRequirement::NotRequired] {
            let result = build(
                settings(Some(("mlx-vlm", section.clone())), cache),
                None,
                Capabilities::everything(),
            );
            assert!(
                matches!(result, Err(MlxVlmBuildError::InvalidCacheOptions { .. })),
                "{section}"
            );
        }
    }
}

#[test]
fn given_a_refused_member_when_reported_then_the_reason_names_it_and_holds_no_value() {
    let section = json!({"secret-member": "secret-value"});
    let Err(MlxVlmBuildError::InvalidCacheOptions { reason }) = build(
        settings(Some(("mlx-vlm", section)), CacheRequirement::Required),
        None,
        Capabilities::everything(),
    ) else {
        panic!("expected a refusal");
    };
    assert!(reason.contains("secret-member"));
    assert!(!reason.contains("secret-value"));
}
