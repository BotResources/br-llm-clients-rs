use serde_json::json;

use crate::test_requests::{dialect_with, encode_body, hello};
use crate::{Options, OptionsError, PromptCacheMode, ResponsesCacheOptions};
use br_llm_clients_core::ReasoningLevel;

fn parsed(value: serde_json::Value) -> Result<ResponsesCacheOptions, OptionsError> {
    ResponsesCacheOptions::from_json(&value)
}

fn invalid(member: Option<&str>) -> OptionsError {
    OptionsError::InvalidCacheOption {
        member: member.map(str::to_owned),
    }
}

#[test]
fn given_an_empty_object_when_parsed_then_both_fields_are_none() {
    let options = parsed(json!({})).expect("parsed");
    assert_eq!(options.key(), None);
    assert_eq!(options.mode(), None);
    assert_eq!(options, ResponsesCacheOptions::default());
}

#[test]
fn given_a_key_when_parsed_then_the_key_is_set_as_it_is() {
    let options = parsed(json!({"key": "k1"})).expect("parsed");
    assert_eq!(options.key(), Some("k1"));
    assert_eq!(options.mode(), None);
}

#[test]
fn given_a_mode_when_parsed_then_the_mode_is_set() {
    let explicit = parsed(json!({"mode": "explicit"})).expect("parsed");
    assert_eq!(explicit.mode(), Some(PromptCacheMode::Explicit));
    let implicit = parsed(json!({"mode": "implicit"})).expect("parsed");
    assert_eq!(implicit.mode(), Some(PromptCacheMode::Implicit));
}

#[test]
fn given_both_members_when_parsed_then_both_fields_are_set() {
    let options = parsed(json!({"key": "k", "mode": "explicit"})).expect("parsed");
    assert_eq!(
        options,
        ResponsesCacheOptions::new(Some("k".to_owned()), Some(PromptCacheMode::Explicit))
    );
}

#[test]
fn given_an_empty_key_when_parsed_then_it_is_kept_unchecked() {
    assert_eq!(parsed(json!({"key": ""})).expect("parsed").key(), Some(""));
}

#[test]
fn given_a_value_that_is_not_an_object_when_parsed_then_refused_with_no_member() {
    for value in [json!(null), json!("x"), json!(3), json!([]), json!(true)] {
        assert_eq!(parsed(value), Err(invalid(None)));
    }
}

#[test]
fn given_an_unknown_member_when_parsed_then_refused_naming_it() {
    assert_eq!(parsed(json!({"ttl": "1h"})), Err(invalid(Some("ttl"))));
}

#[test]
fn given_a_key_that_is_a_number_when_parsed_then_refused_naming_key() {
    assert_eq!(parsed(json!({"key": 5})), Err(invalid(Some("key"))));
}

#[test]
fn given_a_mode_that_is_not_one_of_the_two_texts_when_parsed_then_refused_naming_mode() {
    assert_eq!(parsed(json!({"mode": "off"})), Err(invalid(Some("mode"))));
    assert_eq!(parsed(json!({"mode": 1})), Err(invalid(Some("mode"))));
}

#[test]
fn given_a_refusal_when_displayed_then_it_names_the_member_and_shows_no_value() {
    let text = invalid(Some("key")).to_string();
    assert!(text.contains("key"));
    let secret = parsed(json!({"key": "secret-value", "ttl": 1}))
        .unwrap_err()
        .to_string();
    assert!(!secret.contains("secret-value"));
}

#[test]
fn given_a_key_when_debugged_then_the_text_is_not_shown() {
    let options = ResponsesCacheOptions::new(Some("secret-key".to_owned()), None);
    assert!(!format!("{options:?}").contains("secret-key"));
}

#[test]
fn given_a_parsed_section_when_set_on_options_then_the_body_equals_the_one_set_by_hand() {
    let section = parsed(json!({"key": "k", "mode": "explicit"})).expect("parsed");
    let from_section = Options {
        prompt_cache_key: section.key().map(str::to_owned),
        cache_mode: section.mode(),
        ..Options::default()
    };
    let by_hand = Options {
        prompt_cache_key: Some("k".to_owned()),
        cache_mode: Some(PromptCacheMode::Explicit),
        ..Options::default()
    };
    let one = encode_body(&dialect_with(ReasoningLevel::Off, from_section), &hello());
    let two = encode_body(&dialect_with(ReasoningLevel::Off, by_hand), &hello());
    assert_eq!(one, two);
}
