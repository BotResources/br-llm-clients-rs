use br_llm_clients_common_call::ProviderEvent;
use serde_json::{Map, Value, json};

use crate::test_recordings::TEXT;
use crate::test_support::{content_chunk, feed, feed_raw, plain_decoder, usage_chunk};

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

fn raws(events: &[ProviderEvent]) -> Vec<Map<String, Value>> {
    events
        .iter()
        .filter_map(|event| match event {
            ProviderEvent::RawUsage(raw) => Some(raw.clone()),
            _ => None,
        })
        .collect()
}

fn decode_raw(chunks: &[String]) -> Vec<ProviderEvent> {
    let mut decoder = plain_decoder();
    chunks
        .iter()
        .flat_map(|data| feed_raw(decoder.as_mut(), data).expect("a readable chunk"))
        .collect()
}

fn full_usage() -> Value {
    json!({
        "prompt_tokens": 13,
        "completion_tokens": 7,
        "total_tokens": 20,
        "prompt_tokens_details": {"cached_tokens": 0, "audio_tokens": 0},
        "completion_tokens_details": {"reasoning_tokens": 0, "audio_tokens": 0}
    })
}

#[test]
fn given_a_last_chunk_with_no_choice_and_a_usage_when_decoded_then_one_raw_usage_equals_it_after_its_usage_event()
 {
    let events = decode_raw(&[content_chunk("hi"), usage_chunk(full_usage())]);
    assert_eq!(raws(&events), vec![object(full_usage())]);
    let tail: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            ProviderEvent::Usage(_) => Some("usage"),
            ProviderEvent::RawUsage(_) => Some("raw"),
            _ => None,
        })
        .collect();
    assert_eq!(tail, vec!["usage", "raw"]);
}

#[test]
fn given_a_usage_on_two_chunks_when_decoded_then_two_raw_usages_are_given_and_the_last_wins_unmerged()
 {
    let first = json!({"prompt_tokens": 5, "x_first_only": 1});
    let second = json!({"prompt_tokens": 9, "completion_tokens": 2});
    let events = decode_raw(&[usage_chunk(first.clone()), usage_chunk(second.clone())]);
    assert_eq!(raws(&events), vec![object(first), object(second)]);
}

#[test]
fn given_a_usage_with_an_unknown_member_when_decoded_then_it_is_kept() {
    let usage =
        json!({"prompt_tokens": 3, "completion_tokens": 1, "cost": 0.00012, "is_byok": false});
    let events = decode_raw(&[usage_chunk(usage.clone())]);
    assert_eq!(raws(&events), vec![object(usage)]);
}

#[test]
fn given_a_usage_with_no_count_when_decoded_then_a_raw_usage_is_given_without_a_usage_event() {
    let usage = json!({"cost": 0.5});
    let events = decode_raw(&[usage_chunk(usage.clone())]);
    assert_eq!(raws(&events), vec![object(usage)]);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, ProviderEvent::Usage(_)))
    );
}

#[test]
fn given_a_null_usage_when_decoded_then_no_raw_usage_is_given() {
    let events = decode_raw(&[usage_chunk(Value::Null), content_chunk("x")]);
    assert!(raws(&events).is_empty());
}

#[test]
fn given_a_usage_that_is_not_an_object_when_decoded_then_it_is_a_payload_error_as_before() {
    let mut decoder = plain_decoder();
    assert!(feed(decoder.as_mut(), &usage_chunk(json!(4))).is_err());
}

#[test]
fn given_the_recorded_text_stream_when_decoded_then_its_raw_usage_is_the_usage_chunk() {
    let chunks: Vec<String> = TEXT
        .body
        .lines()
        .filter_map(|line| line.strip_prefix("data: "))
        .filter(|data| *data != "[DONE]")
        .map(str::to_owned)
        .collect();
    let events = decode_raw(&chunks);
    assert_eq!(
        raws(&events),
        vec![object(json!({
            "prompt_tokens": 13,
            "completion_tokens": 7,
            "total_tokens": 20,
            "prompt_tokens_details": {"cached_tokens": 0, "audio_tokens": 0},
            "completion_tokens_details": {
                "reasoning_tokens": 0,
                "audio_tokens": 0,
                "accepted_prediction_tokens": 0,
                "rejected_prediction_tokens": 0
            }
        }))]
    );
}

#[test]
fn given_the_dialect_name_when_read_then_it_is_openai_chat_completions() {
    assert_eq!(crate::DIALECT_NAME, "openai-chat-completions");
}
