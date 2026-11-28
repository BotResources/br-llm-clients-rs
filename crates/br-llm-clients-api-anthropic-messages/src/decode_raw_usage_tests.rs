use br_llm_clients_common_call::ProviderEvent;
use serde_json::{Map, Value, json};

use crate::test_decode::{Session, decode_stream, decode_stream_all};
use crate::test_recorded::{BEDROCK_CACHE_WRITE, REDACTED_THINKING_REAL};

fn raws(events: &[ProviderEvent]) -> Vec<Map<String, Value>> {
    events
        .iter()
        .filter_map(|event| match event {
            ProviderEvent::RawUsage(raw) => Some(raw.clone()),
            _ => None,
        })
        .collect()
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

fn start(usage: &str) -> String {
    format!(r#"{{"type":"message_start","message":{{"model":"m","usage":{usage}}}}}"#)
}

fn delta(usage: &str) -> String {
    format!(r#"{{"type":"message_delta","delta":{{"stop_reason":"end_turn"}},"usage":{usage}}}"#)
}

fn last_raw(stream: &str) -> Map<String, Value> {
    raws(&decode_stream_all(false, stream))
        .pop()
        .expect("a raw usage")
}

#[test]
fn given_a_bedrock_stream_whose_split_is_only_in_message_start_when_decoded_then_the_last_raw_usage_keeps_it()
 {
    let last = last_raw(BEDROCK_CACHE_WRITE);
    assert_eq!(
        last,
        object(json!({
            "input_tokens": 10,
            "cache_creation_input_tokens": 7211,
            "cache_read_input_tokens": 0,
            "cache_creation": {"ephemeral_5m_input_tokens": 0, "ephemeral_1h_input_tokens": 7211},
            "output_tokens": 4,
            "service_tier": "standard",
            "output_tokens_details": {"thinking_tokens": 0}
        }))
    );
}

#[test]
fn given_a_bedrock_stream_when_decoded_then_a_raw_usage_follows_each_usage_that_changed_it() {
    let events = decode_stream_all(false, BEDROCK_CACHE_WRITE);
    let places: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            ProviderEvent::Usage(_) => Some("usage"),
            ProviderEvent::RawUsage(_) => Some("raw"),
            _ => None,
        })
        .collect();
    assert_eq!(places, vec!["usage", "raw", "usage", "raw"]);
}

#[test]
fn given_a_recorded_first_party_stream_when_decoded_then_the_raw_usage_holds_every_start_member_and_the_delta_counts()
 {
    let last = last_raw(REDACTED_THINKING_REAL);
    assert_eq!(
        last,
        object(json!({
            "input_tokens": 93,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 0,
            "cache_creation": {"ephemeral_5m_input_tokens": 0, "ephemeral_1h_input_tokens": 0},
            "output_tokens": 99,
            "service_tier": "standard",
            "inference_geo": "global",
            "speed": "standard",
            "output_tokens_details": {"thinking_tokens": 41}
        }))
    );
}

#[test]
fn given_a_recorded_stream_when_decoded_then_its_other_events_are_those_without_raw_usage() {
    for stream in [BEDROCK_CACHE_WRITE, REDACTED_THINKING_REAL] {
        let all = decode_stream_all(false, stream);
        let others: Vec<ProviderEvent> = all
            .into_iter()
            .filter(|event| !matches!(event, ProviderEvent::RawUsage(_)))
            .collect();
        assert_eq!(others, decode_stream(false, stream));
    }
}

#[test]
fn given_a_null_input_count_in_message_delta_when_decoded_then_the_start_count_stays() {
    let mut session = Session::plain();
    session.ok(&start(r#"{"input_tokens":10,"output_tokens":1}"#));
    let events = session
        .feed_all(&delta(r#"{"input_tokens":null,"output_tokens":5}"#))
        .expect("readable");
    assert_eq!(
        raws(&events),
        vec![object(json!({"input_tokens": 10, "output_tokens": 5}))]
    );
}

#[test]
fn given_a_nested_member_in_message_delta_when_decoded_then_it_is_merged_member_by_member() {
    let mut session = Session::plain();
    session.ok(&start(
        r#"{"input_tokens":1,"cache_creation":{"ephemeral_5m_input_tokens":3,"ephemeral_1h_input_tokens":0}}"#,
    ));
    let events = session
        .feed_all(&delta(
            r#"{"cache_creation":{"ephemeral_1h_input_tokens":7}}"#,
        ))
        .expect("readable");
    assert_eq!(
        raws(&events),
        vec![object(json!({
            "input_tokens": 1,
            "cache_creation": {"ephemeral_5m_input_tokens": 3, "ephemeral_1h_input_tokens": 7}
        }))]
    );
}

#[test]
fn given_an_unknown_member_when_decoded_then_it_is_kept_as_given() {
    let mut session = Session::plain();
    let events = session
        .feed_all(&start(
            r#"{"input_tokens":2,"x_future":{"a":1},"rate":1.5}"#,
        ))
        .expect("readable");
    assert_eq!(
        raws(&events),
        vec![object(
            json!({"input_tokens": 2, "x_future": {"a": 1}, "rate": 1.5})
        )]
    );
}

#[test]
fn given_a_stream_with_no_usage_when_decoded_then_no_raw_usage_is_given() {
    let mut session = Session::plain();
    let mut events = session
        .feed_all(r#"{"type":"message_start","message":{"model":"m"}}"#)
        .expect("readable");
    events.extend(
        session
            .feed_all(r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#)
            .expect("readable"),
    );
    events.extend(session.feed_all(&delta("null")).expect("readable"));
    assert!(raws(&events).is_empty());
}

#[test]
fn given_a_message_delta_whose_usage_equals_the_stored_raw_usage_when_decoded_then_no_second_raw_usage_is_given()
 {
    let mut session = Session::plain();
    let first = session
        .feed_all(&start(r#"{"input_tokens":4,"output_tokens":2}"#))
        .expect("readable");
    assert_eq!(raws(&first).len(), 1);
    let again = session
        .feed_all(&delta(r#"{"input_tokens":4,"output_tokens":2}"#))
        .expect("readable");
    assert!(raws(&again).is_empty());
    let subset = session
        .feed_all(&delta(r#"{"output_tokens":2}"#))
        .expect("readable");
    assert!(raws(&subset).is_empty());
}

#[test]
fn given_a_usage_that_breaks_a_usage_check_when_decoded_then_the_payload_error_is_as_before() {
    let mut session = Session::plain();
    session.rejected(&start(r#"{"input_tokens":"ten"}"#));
    let mut other = Session::plain();
    other.rejected(&start(r#"[1]"#));
}

#[test]
fn given_the_dialect_name_when_read_then_it_is_anthropic_messages() {
    assert_eq!(crate::DIALECT_NAME, "anthropic-messages");
}
