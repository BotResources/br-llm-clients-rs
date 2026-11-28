use br_llm_clients_common_call::ProviderEvent;
use br_llm_clients_core::OutputMode;
use serde_json::{Map, Value, json};

use crate::test_decoder::{feed_all, feed_err, plain_decoder};
use crate::test_events::{completed, created, failed, incomplete, usage_object};
use crate::test_recorded::decode_recording_all;
use crate::test_recordings::TEXT;

// The usage block of a streamed Azure Responses call, captured on 2026-11-27, reshaped
// as the usage of a `response.completed` event.
fn azure_cache_write_usage() -> Value {
    json!({
        "input_tokens": 4519,
        "input_tokens_details": {
            "cache_write_tokens": 4516,
            "cache_write_tokens_details": {"ttl_12h_tokens": 4516, "ttl_30m_tokens": 0},
            "cached_tokens": 0
        },
        "output_tokens": 5,
        "output_tokens_details": {"reasoning_tokens": 0},
        "total_tokens": 4524
    })
}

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

fn names(events: &[ProviderEvent]) -> Vec<&'static str> {
    events
        .iter()
        .map(|event| match event {
            ProviderEvent::Usage(_) => "usage",
            ProviderEvent::RawUsage(_) => "raw",
            ProviderEvent::Model(_) => "model",
            ProviderEvent::Stop(_) => "stop",
            ProviderEvent::Complete => "complete",
            ProviderEvent::Error(_) => "error",
            _ => "other",
        })
        .collect()
}

#[test]
fn given_a_completed_response_with_cache_write_details_when_decoded_then_one_raw_usage_equals_the_usage_after_the_usage_event()
 {
    let mut decoder = plain_decoder();
    let events = feed_all(
        &mut decoder,
        &completed("gpt-6.1", azure_cache_write_usage()),
    );
    assert_eq!(raws(&events), vec![object(azure_cache_write_usage())]);
    assert_eq!(
        names(&events),
        vec!["usage", "raw", "model", "stop", "complete"]
    );
}

#[test]
fn given_an_incomplete_response_with_usage_when_decoded_then_the_raw_usage_is_at_its_place() {
    let mut decoder = plain_decoder();
    let usage = usage_object(10, 3);
    let events = feed_all(
        &mut decoder,
        &incomplete(Some("max_output_tokens"), usage.clone()),
    );
    assert_eq!(raws(&events), vec![object(usage)]);
    assert_eq!(
        names(&events),
        vec!["usage", "raw", "model", "stop", "complete"]
    );
}

#[test]
fn given_a_failed_response_with_usage_when_decoded_then_the_raw_usage_comes_before_the_error() {
    let mut decoder = plain_decoder();
    let mut event = failed("server_error", "boom");
    event["response"]["usage"] = usage_object(7, 0);
    let events = feed_all(&mut decoder, &event);
    assert_eq!(raws(&events), vec![object(usage_object(7, 0))]);
    assert_eq!(names(&events), vec!["usage", "raw", "model", "error"]);
}

#[test]
fn given_a_terminal_event_with_no_usage_when_decoded_then_no_raw_usage_is_given() {
    let mut decoder = plain_decoder();
    assert!(raws(&feed_all(&mut decoder, &completed("m", Value::Null))).is_empty());
    let mut decoder = plain_decoder();
    assert!(raws(&feed_all(&mut decoder, &failed("server_error", "boom"))).is_empty());
    let mut decoder = plain_decoder();
    let mut event = completed("m", Value::Null);
    if let Some(response) = event["response"].as_object_mut() {
        response.remove("usage");
    }
    assert!(raws(&feed_all(&mut decoder, &event)).is_empty());
}

#[test]
fn given_a_usage_on_response_created_when_decoded_then_no_raw_usage_is_given() {
    let mut decoder = plain_decoder();
    let mut event = created("m");
    event["response"]["usage"] = usage_object(1, 1);
    assert!(raws(&feed_all(&mut decoder, &event)).is_empty());
}

#[test]
fn given_a_usage_that_is_not_an_object_when_decoded_then_it_is_a_payload_error_as_before() {
    let mut decoder = plain_decoder();
    let _ = feed_err(&mut decoder, &completed("m", json!([1])));
}

#[test]
fn given_the_recorded_text_stream_when_decoded_then_its_raw_usage_is_the_usage_of_the_completed_event()
 {
    let events = decode_recording_all(&TEXT, &OutputMode::Plain);
    assert_eq!(
        raws(&events),
        vec![object(json!({
            "input_tokens": 13,
            "input_tokens_details": {"cache_write_tokens": 0, "cached_tokens": 0},
            "output_tokens": 8,
            "output_tokens_details": {"reasoning_tokens": 0},
            "total_tokens": 21
        }))]
    );
}

#[test]
fn given_the_dialect_name_when_read_then_it_is_openai_responses() {
    assert_eq!(crate::DIALECT_NAME, "openai-responses");
}
