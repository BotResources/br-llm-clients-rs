use std::collections::BTreeMap;

use br_llm_clients_api_anthropic_messages::{CacheTtl, MessagesCacheOptions};
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;
use serde_json::{Value, json};

use crate::PROVIDER_NAME;
use crate::build_error::AnthropicBuildError;
use crate::cache::AnthropicCache;
use crate::settings_cache::cache_of;

const SECRET_LOOKING: &str = "ttl-sk-0123456789";

fn settings(cache: CacheRequirement, sections: Vec<(&str, Value)>) -> ClientSettings {
    let sections: BTreeMap<String, Value> = sections
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    ClientSettings::new(
        ModelName::new("claude-haiku-5-5").expect("model"),
        ReasoningLevel::Off,
        cache,
        MaxOutputTokens::new(64).expect("max"),
    )
    .with_cache_options(sections)
}

fn config_of(ttl: CacheTtl) -> AnthropicCache {
    AnthropicCache::new(MessagesCacheOptions::new(ttl))
}

fn ttl_of(settings: &ClientSettings, config: AnthropicCache) -> CacheTtl {
    cache_of(settings, config)
        .expect("cache options")
        .messages()
        .ttl()
}

fn reason_of(section: Value, cache: CacheRequirement) -> String {
    let settings = settings(cache, vec![(PROVIDER_NAME, section)]);
    match cache_of(&settings, config_of(CacheTtl::FiveMinutes)) {
        Err(AnthropicBuildError::InvalidCacheOptions { reason }) => reason,
        other => panic!("expected InvalidCacheOptions, got {other:?}"),
    }
}

#[test]
fn given_a_section_of_this_provider_when_built_then_the_section_wins_over_the_config() {
    let settings = settings(
        CacheRequirement::Required,
        vec![(PROVIDER_NAME, json!({"messages": {"ttl": "1h"}}))],
    );
    assert_eq!(
        ttl_of(&settings, config_of(CacheTtl::FiveMinutes)),
        CacheTtl::OneHour
    );
}

#[test]
fn given_an_empty_section_when_built_then_the_default_of_the_section_wins_over_the_config() {
    let settings = settings(CacheRequirement::Required, vec![(PROVIDER_NAME, json!({}))]);
    assert_eq!(
        ttl_of(&settings, config_of(CacheTtl::OneHour)),
        CacheTtl::FiveMinutes
    );
}

#[test]
fn given_no_section_when_built_then_the_config_value_is_used() {
    let settings = settings(CacheRequirement::Required, vec![]);
    assert_eq!(
        ttl_of(&settings, config_of(CacheTtl::OneHour)),
        CacheTtl::OneHour
    );
}

#[test]
fn given_only_the_section_of_another_provider_when_built_then_it_is_ignored() {
    let settings = settings(
        CacheRequirement::Required,
        vec![("aws-bedrock", json!({"messages": {"ttl": SECRET_LOOKING}}))],
    );
    assert_eq!(
        ttl_of(&settings, config_of(CacheTtl::OneHour)),
        CacheTtl::OneHour
    );
}

#[test]
fn given_a_section_that_is_not_an_object_when_built_then_it_is_refused() {
    let reason = reason_of(json!(SECRET_LOOKING), CacheRequirement::Required);
    assert!(reason.contains(PROVIDER_NAME), "{reason}");
    assert!(reason.contains("not a JSON object"), "{reason}");
    assert!(!reason.contains(SECRET_LOOKING), "{reason}");
}

#[test]
fn given_an_unknown_member_when_built_then_the_reason_names_the_member() {
    let reason = reason_of(
        json!({"responses": SECRET_LOOKING}),
        CacheRequirement::Required,
    );
    assert!(reason.contains("`responses`"), "{reason}");
    assert!(!reason.contains(SECRET_LOOKING), "{reason}");
}

#[test]
fn given_a_bad_ttl_when_built_then_the_reason_names_the_member_and_not_the_value() {
    let reason = reason_of(
        json!({"messages": {"ttl": SECRET_LOOKING}}),
        CacheRequirement::Required,
    );
    assert!(reason.contains("`messages.ttl`"), "{reason}");
    assert!(!reason.contains(SECRET_LOOKING), "{reason}");
}

#[test]
fn given_an_invalid_section_and_no_cache_required_when_built_then_it_is_still_refused() {
    let reason = reason_of(
        json!({"messages": {"ttl": SECRET_LOOKING}}),
        CacheRequirement::NotRequired,
    );
    assert!(reason.contains("`messages.ttl`"), "{reason}");
}

#[test]
fn given_the_refusal_when_displayed_then_it_reads_invalid_cache_options() {
    let error = AnthropicBuildError::cache_options("the reason");
    assert_eq!(error.to_string(), "invalid cache options: the reason");
}
