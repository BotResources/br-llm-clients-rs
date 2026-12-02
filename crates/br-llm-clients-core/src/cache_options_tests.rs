use std::collections::BTreeMap;

use br_llm_messages::ModelName;
use serde_json::{Value, json};

use crate::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};

fn settings() -> ClientSettings {
    ClientSettings::new(
        ModelName::new("model-x").unwrap(),
        ReasoningLevel::Off,
        CacheRequirement::Required,
        MaxOutputTokens::new(4096).unwrap(),
    )
}

fn options(sections: Value) -> BTreeMap<String, Value> {
    serde_json::from_value(sections).unwrap()
}

const PREVIOUS: &str = r#"{"schema":"br-llm-clients-core/2","model":"model-x","reasoning":"off","cache":"required","max_output_tokens":4096}"#;

#[test]
fn given_settings_built_with_new_when_asked_then_they_hold_no_cache_options() {
    assert!(settings().cache_options().is_empty());
}

#[test]
fn given_settings_with_cache_options_when_asked_then_each_section_is_given_back_as_given() {
    let given = options(json!({
        "anthropic": {"messages": {"ttl": "1h"}},
        "aws-bedrock": [1, "two", null, 3.5],
        "a-provider-no-library-knows": null,
        "other": "text"
    }));
    let built = settings().with_cache_options(given.clone());
    assert_eq!(built.cache_options(), &given);
}

#[test]
fn given_settings_with_cache_options_when_asked_then_the_four_required_fields_are_unchanged() {
    let built = settings().with_cache_options(options(json!({"anthropic": {}})));
    assert_eq!(built.model(), settings().model());
    assert_eq!(built.reasoning(), settings().reasoning());
    assert_eq!(built.cache(), settings().cache());
    assert_eq!(built.max_output_tokens(), settings().max_output_tokens());
}

#[test]
fn given_two_settings_that_differ_only_in_cache_options_when_compared_then_they_are_not_equal() {
    let with = settings().with_cache_options(options(json!({"anthropic": {"messages": {}}})));
    assert_ne!(with, settings());
    assert_eq!(with.clone(), with);
}

#[test]
fn given_settings_with_cache_options_when_stored_then_the_key_holds_one_member_per_provider_name() {
    let built = settings().with_cache_options(options(json!({
        "anthropic": {"messages": {"ttl": "1h"}},
        "aws-bedrock": {"messages": {"ttl": "5m"}}
    })));
    assert_eq!(
        serde_json::to_value(built).unwrap(),
        json!({
            "schema": "br-llm-clients-core/3",
            "model": "model-x",
            "reasoning": "off",
            "cache": "required",
            "max_output_tokens": 4096,
            "cache_options": {
                "anthropic": {"messages": {"ttl": "1h"}},
                "aws-bedrock": {"messages": {"ttl": "5m"}}
            }
        })
    );
}

#[test]
fn given_settings_with_no_section_when_stored_then_the_key_is_omitted() {
    let json = serde_json::to_value(settings().with_cache_options(BTreeMap::new())).unwrap();
    assert!(json.get("cache_options").is_none());
}

#[test]
fn given_settings_with_cache_options_when_round_tripped_then_identical() {
    let built = settings().with_cache_options(options(json!({
        "anthropic": {"messages": {"ttl": "1h"}, "n": [1, -2, 2.5, true, null]},
    })));
    let text = serde_json::to_string(&built).unwrap();
    assert_eq!(
        serde_json::from_str::<ClientSettings>(&text).unwrap(),
        built
    );
    let value = serde_json::to_value(&built).unwrap();
    assert_eq!(
        serde_json::from_value::<ClientSettings>(value).unwrap(),
        built
    );
}

#[test]
fn given_settings_of_the_previous_schema_when_loaded_then_they_load_with_no_cache_options() {
    let loaded = serde_json::from_str::<ClientSettings>(PREVIOUS).unwrap();
    assert_eq!(loaded, settings());
    assert!(loaded.cache_options().is_empty());
}

#[test]
fn given_settings_of_the_previous_schema_when_loaded_and_written_back_then_they_carry_the_current_schema()
 {
    let loaded = serde_json::from_str::<ClientSettings>(PREVIOUS).unwrap();
    assert_eq!(
        serde_json::to_value(loaded).unwrap()["schema"],
        json!("br-llm-clients-core/3")
    );
}

#[test]
fn given_settings_of_the_previous_schema_with_cache_options_when_loaded_then_refused_naming_the_key()
 {
    let document = r#"{"schema":"br-llm-clients-core/2","model":"model-x","reasoning":"off","cache":"required","max_output_tokens":4096,"cache_options":{"anthropic":{}}}"#;
    let text = serde_json::from_str::<ClientSettings>(document)
        .unwrap_err()
        .to_string();
    assert!(text.contains("cache_options"), "{text}");
    let value: Value = serde_json::from_str(document).unwrap();
    assert!(serde_json::from_value::<ClientSettings>(value).is_err());
}

#[test]
fn given_cache_options_that_are_null_or_not_an_object_when_loaded_then_refused() {
    for stored in [json!(null), json!([]), json!("anthropic"), json!(1)] {
        let mut json = serde_json::to_value(settings()).unwrap();
        json["cache_options"] = stored.clone();
        assert!(
            serde_json::from_value::<ClientSettings>(json).is_err(),
            "{stored}"
        );
    }
}

#[test]
fn given_stored_cache_options_with_no_member_when_loaded_then_the_settings_hold_no_section() {
    let mut json = serde_json::to_value(settings()).unwrap();
    json["cache_options"] = json!({});
    let loaded = serde_json::from_value::<ClientSettings>(json).unwrap();
    assert_eq!(loaded, settings());
}

#[test]
fn given_a_requirement_of_not_required_when_cache_options_are_set_then_they_are_kept_as_given() {
    let built = ClientSettings::new(
        ModelName::new("model-x").unwrap(),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(4096).unwrap(),
    )
    .with_cache_options(options(json!({"anthropic": {"messages": {"ttl": "1h"}}})));
    assert_eq!(
        built.cache_options().get("anthropic"),
        Some(&json!({"messages": {"ttl": "1h"}}))
    );
}
