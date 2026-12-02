use br_llm_clients_common_call::ProviderEvent;
use br_llm_messages::Usage;

use crate::test_decode::*;

fn usage_of(input: u64, output: u64) -> Usage {
    usage(input, output)
}

#[test]
fn given_input_and_output_in_message_start_when_decoded_then_one_usage_is_given() {
    let (_, events) = start_with(r#"{"input_tokens":10,"output_tokens":2}"#);
    assert_eq!(only_usage(events), usage(10, 2));
}

#[test]
fn given_the_three_input_fields_when_decoded_then_input_is_their_sum_and_cache_fields_are_kept() {
    let (_, events) = start_with(
        r#"{"input_tokens":10,"cache_read_input_tokens":5,"cache_creation_input_tokens":3,"output_tokens":2}"#,
    );
    assert_eq!(
        only_usage(events),
        usage(18, 2)
            .with_cache_read_input_tokens(5)
            .with_cache_creation_input_tokens(3)
    );
}

#[test]
fn given_a_cache_field_never_present_when_decoded_then_it_is_none_and_a_zero_is_some_zero() {
    let (_, events) = start_with(r#"{"input_tokens":1,"output_tokens":1}"#);
    let usage = only_usage(events);
    assert_eq!(usage.cache_read_input_tokens(), None);
    assert_eq!(usage.cache_creation_input_tokens(), None);
    let (_, events) = start_with(
        r#"{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}"#,
    );
    let usage = only_usage(events);
    assert_eq!(usage.cache_read_input_tokens(), Some(0));
    assert_eq!(usage.cache_creation_input_tokens(), Some(0));
}

#[test]
fn given_an_input_count_without_output_when_decoded_then_a_usage_with_the_input_only_is_given() {
    let (mut session, events) = start_with(r#"{"input_tokens":10}"#);
    assert_eq!(only_usage(events), Usage::of_input_tokens(10));
    assert_eq!(
        only_usage(delta_usage(&mut session, r#"{"output_tokens":7}"#)),
        usage(10, 7)
    );
}

#[test]
fn given_an_output_count_without_input_when_decoded_then_a_usage_with_the_output_only_is_given() {
    let (mut session, events) = start_with(r#"{"output_tokens":4}"#);
    assert_eq!(only_usage(events), Usage::of_output_tokens(4));
    assert_eq!(
        only_usage(delta_usage(&mut session, r#"{"input_tokens":9}"#)),
        usage(9, 4)
    );
}

#[test]
fn given_only_a_cache_field_when_decoded_then_it_is_an_input_count_and_the_cache_count_is_given() {
    let (_, events) = start_with(r#"{"cache_read_input_tokens":5}"#);
    assert_eq!(
        only_usage(events),
        Usage::of_input_tokens(5).with_cache_read_input_tokens(5)
    );
    let (_, events) = start_with(r#"{"cache_creation_input_tokens":0}"#);
    assert_eq!(
        only_usage(events),
        Usage::of_input_tokens(0).with_cache_creation_input_tokens(0)
    );
}

#[test]
fn given_a_record_with_no_input_and_no_output_count_when_a_payload_changes_it_then_no_usage_is_given()
 {
    let (mut session, events) = start_with(r#"{"output_tokens_details":{"thinking_tokens":3}}"#);
    assert!(events.is_empty());
    assert!(
        delta_usage(
            &mut session,
            r#"{"output_tokens_details":{"thinking_tokens":4}}"#
        )
        .is_empty()
    );
}

#[test]
fn given_cumulative_counts_when_a_message_delta_brings_numbers_then_they_replace_the_stored_ones() {
    let (mut session, _) = start_with(r#"{"input_tokens":10,"output_tokens":1}"#);
    assert_eq!(
        only_usage(delta_usage(&mut session, r#"{"output_tokens":15}"#)),
        usage(10, 15)
    );
    assert_eq!(
        only_usage(delta_usage(
            &mut session,
            r#"{"input_tokens":12,"output_tokens":20}"#
        )),
        usage(12, 20)
    );
}

#[test]
fn given_a_null_or_absent_number_when_decoded_then_the_stored_one_stays() {
    let (mut session, _) = start_with(r#"{"input_tokens":10,"output_tokens":1}"#);
    let events = delta_usage(&mut session, r#"{"input_tokens":null,"output_tokens":6}"#);
    assert_eq!(only_usage(events), usage(10, 6));
}

#[test]
fn given_a_usage_that_changes_nothing_when_decoded_then_no_event_is_given() {
    let (mut session, _) = start_with(r#"{"input_tokens":10,"output_tokens":5}"#);
    assert!(delta_usage(&mut session, r#"{"output_tokens":5}"#).is_empty());
    assert!(delta_usage(&mut session, r#"{}"#).is_empty());
    assert!(delta_usage(&mut session, "null").is_empty());
    assert!(
        delta_usage(
            &mut session,
            r#"{"server_tool_use":{"web_search_requests":2}}"#
        )
        .is_empty()
    );
    assert!(
        session
            .ok(r#"{"type":"message_delta","delta":{}}"#)
            .is_empty()
    );
}

#[test]
fn given_only_a_cache_field_changing_later_when_decoded_then_a_new_usage_is_given() {
    let (mut session, _) = start_with(r#"{"input_tokens":10,"output_tokens":5}"#);
    let events = delta_usage(&mut session, r#"{"cache_read_input_tokens":4}"#);
    let usage = only_usage(events);
    assert_eq!(usage.input_tokens(), Some(14));
    assert_eq!(usage.cache_read_input_tokens(), Some(4));
}

#[test]
fn given_a_message_delta_usage_when_message_start_had_none_then_it_gives_the_usage() {
    let mut session = Session::started();
    let events = delta_usage(&mut session, r#"{"input_tokens":3,"output_tokens":8}"#);
    assert_eq!(only_usage(events), usage(3, 8));
}

#[test]
fn given_other_usage_fields_when_decoded_then_they_are_ignored() {
    let (_, events) = start_with(
        r#"{"input_tokens":1,"output_tokens":2,"cache_creation":{"ephemeral_5m_input_tokens":0},"service_tier":"standard","server_tool_use":{"web_search_requests":0},"thinking_tokens":9}"#,
    );
    assert_eq!(only_usage(events), usage(1, 2));
}

#[test]
fn given_a_number_that_is_not_a_non_negative_integer_when_decoded_then_it_is_a_payload_error() {
    for field in [
        "input_tokens",
        "output_tokens",
        "cache_read_input_tokens",
        "cache_creation_input_tokens",
    ] {
        for value in ["-1", "1.5", "2.0", r#""7""#, "true", "[]", "{}", "1e3"] {
            let mut session = Session::plain();
            session.rejected(&format!(
                r#"{{"type":"message_start","message":{{"usage":{{"{field}":{value}}}}}}}"#
            ));
            let mut session = Session::started();
            session.rejected(&format!(
                r#"{{"type":"message_delta","delta":{{}},"usage":{{"{field}":{value}}}}}"#
            ));
        }
    }
}

#[test]
fn given_a_usage_that_is_not_an_object_when_decoded_then_it_is_a_payload_error() {
    for value in [r#""x""#, "5", "[]", "true"] {
        Session::plain().rejected(&format!(
            r#"{{"type":"message_start","message":{{"usage":{value}}}}}"#
        ));
        Session::started().rejected(&format!(
            r#"{{"type":"message_delta","delta":{{}},"usage":{value}}}"#
        ));
    }
}

#[test]
fn given_a_sum_that_overflows_when_decoded_then_it_is_a_payload_error() {
    for usage in [
        format!(
            r#"{{"input_tokens":{},"cache_read_input_tokens":1,"output_tokens":1}}"#,
            u64::MAX
        ),
        format!(
            r#"{{"cache_read_input_tokens":{},"cache_creation_input_tokens":1}}"#,
            u64::MAX
        ),
    ] {
        Session::plain().rejected(&format!(
            r#"{{"type":"message_start","message":{{"usage":{usage}}}}}"#
        ));
    }
}

#[test]
fn given_the_largest_exact_sum_when_decoded_then_it_is_accepted() {
    let (_, events) = start_with(&format!(
        r#"{{"input_tokens":{},"cache_read_input_tokens":1,"output_tokens":1}}"#,
        u64::MAX - 1
    ));
    assert_eq!(only_usage(events).input_tokens(), Some(u64::MAX));
}

#[test]
fn given_a_stream_with_no_usage_when_decoded_then_no_usage_event_is_given() {
    let events = decode_stream(false, crate::test_streams::THINKING);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, ProviderEvent::Usage(_)))
    );
}

// The shape of the documentation (on-demand compaction): the top-level fields are zero, the
// work is in the `compaction` entry of `usage.iterations`.
#[test]
fn given_a_native_compaction_whose_top_level_usage_is_zero_when_decoded_then_the_usage_is_the_compaction_iteration()
 {
    let (mut session, _) = start_with(r#"{"input_tokens":0,"output_tokens":0}"#);
    let usage = only_usage(delta_usage(
        &mut session,
        r#"{"input_tokens":0,"output_tokens":0,"iterations":[{"type":"compaction","input_tokens":144,"cache_read_input_tokens":4300,"cache_creation_input_tokens":20,"output_tokens":276}]}"#,
    ));
    assert_eq!(
        usage,
        usage_of(4464, 276)
            .with_cache_read_input_tokens(4300)
            .with_cache_creation_input_tokens(20)
    );
}

// Compaction then a reply in one call: the top-level fields hold the reply (the `message`
// iteration), so the call is the top level plus the compaction entry, never plus the message
// entry a second time.
#[test]
fn given_a_compaction_then_a_reply_in_one_call_when_decoded_then_the_usage_is_the_reply_plus_the_compaction()
 {
    let (mut session, _) = start_with(r#"{"input_tokens":0,"output_tokens":0}"#);
    let usage = only_usage(delta_usage(
        &mut session,
        r#"{"input_tokens":3000,"cache_read_input_tokens":20000,"cache_creation_input_tokens":0,"output_tokens":1000,"iterations":[{"type":"compaction","input_tokens":30000,"cache_read_input_tokens":150000,"output_tokens":3500},{"type":"message","input_tokens":3000,"cache_read_input_tokens":20000,"cache_creation_input_tokens":0,"output_tokens":1000}]}"#,
    ));
    assert_eq!(
        usage,
        usage_of(203000, 4500)
            .with_cache_read_input_tokens(170000)
            .with_cache_creation_input_tokens(0)
    );
}

#[test]
fn given_iterations_with_no_compaction_entry_when_decoded_then_the_usage_is_the_top_level() {
    let (_, events) = start_with(
        r#"{"input_tokens":10,"output_tokens":2,"iterations":[{"type":"message","input_tokens":10,"output_tokens":2}]}"#,
    );
    assert_eq!(only_usage(events), usage_of(10, 2));
}

#[test]
fn given_iterations_that_are_not_an_array_when_decoded_then_the_payload_is_refused() {
    let mut session = Session::plain();
    session.rejected(
        r#"{"type":"message_start","message":{"usage":{"input_tokens":1,"iterations":{}}}}"#,
    );
}
