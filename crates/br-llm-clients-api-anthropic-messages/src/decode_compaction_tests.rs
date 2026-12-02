use br_llm_clients_common_call::{Dialect, PayloadDecoder, ProviderEvent};
use br_llm_clients_core::OutputMode;
use br_llm_messages::{ContentBlock, ResponseEnding};

use crate::MessagesOptions;
use crate::replay_formats::{COMPACTION_FORMAT, replay_format};
use crate::test_call::{call_with, hello};
use crate::test_compaction::{SIGNATURE, SUMMARY};
use crate::test_decode::{data, payloads, without_raw_usage};
use crate::test_fixtures::{dialect, dialect_options};
use crate::test_server::http;
use crate::test_streams_constructed::NATIVE_COMPACTION;

fn native_decoder() -> Box<dyn PayloadDecoder> {
    dialect_options(MessagesOptions::new().with_native_compaction("anthropic"))
        .decoder(&OutputMode::Plain)
}

fn feed(decoder: &mut Box<dyn PayloadDecoder>, frames: &[&str]) -> Result<Vec<ProviderEvent>, ()> {
    let mut events = Vec::new();
    for frame in frames {
        events.extend(decoder.payload(data(frame)).map_err(|_| ())?);
    }
    Ok(without_raw_usage(events))
}

const START: &str = r#"{"type":"message_start","message":{"model":"m"}}"#;
const STOP: &str = r#"{"type":"content_block_stop","index":0}"#;

fn compactions(events: &[ProviderEvent]) -> Vec<ProviderEvent> {
    events
        .iter()
        .filter(|event| matches!(event, ProviderEvent::Compaction { .. }))
        .cloned()
        .collect()
}

fn expected(summary: &str, signature: Option<&str>) -> ProviderEvent {
    ProviderEvent::Compaction {
        summary: summary.to_owned(),
        replay: signature.map(|value| {
            (
                replay_format(COMPACTION_FORMAT).expect("format"),
                value.to_owned(),
            )
        }),
    }
}

#[test]
fn given_the_documented_stream_when_decoded_with_the_platform_then_one_compaction_event_comes_at_the_block_stop()
 {
    let mut decoder = native_decoder();
    let events: Vec<ProviderEvent> = payloads(NATIVE_COMPACTION)
        .into_iter()
        .flat_map(|payload| decoder.payload(payload).expect("a readable payload"))
        .collect();
    let events = without_raw_usage(events);
    assert_eq!(
        compactions(&events),
        vec![expected(SUMMARY, Some(SIGNATURE))]
    );
    assert!(!events.iter().any(|event| matches!(
        event,
        ProviderEvent::BlockStart { .. } | ProviderEvent::BlockEnd { .. }
    )));
    assert!(events.contains(&ProviderEvent::Stop(
        ResponseEnding::unclassified("compaction").expect("ending")
    )));
}

#[test]
fn given_the_documented_stream_when_decoded_without_the_platform_then_the_compaction_block_is_a_payload_error()
 {
    let mut decoder = dialect().decoder(&OutputMode::Plain);
    let refused = payloads(NATIVE_COMPACTION)
        .into_iter()
        .map(|payload| decoder.payload(payload))
        .any(|result| result.is_err());
    assert!(refused);
}

#[test]
fn given_a_compaction_block_with_deltas_when_decoded_then_the_summary_and_signature_are_joined_in_order()
 {
    let mut decoder = native_decoder();
    let events = feed(
        &mut decoder,
        &[
            START,
            r#"{"type":"content_block_start","index":0,"content_block":{"type":"compaction","content":"Sum"}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"compaction_delta","content":"mary"}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"signature_delta","signature":"ab"}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"compaction_delta","signature":"cd"}}"#,
            STOP,
        ],
    )
    .expect("readable");
    assert_eq!(
        compactions(&events),
        vec![expected("Summary", Some("abcd"))]
    );
}

#[test]
fn given_a_compaction_block_with_a_blank_or_null_summary_when_decoded_then_no_block_and_no_error() {
    for block in [
        r#"{"type":"compaction","content":"  \n ","signature":"s"}"#,
        r#"{"type":"compaction","content":null,"signature":"s"}"#,
        r#"{"type":"compaction"}"#,
    ] {
        let mut decoder = native_decoder();
        let start =
            format!(r#"{{"type":"content_block_start","index":0,"content_block":{block}}}"#);
        let events = feed(&mut decoder, &[START, &start, STOP]).expect("readable");
        assert!(compactions(&events).is_empty(), "{block}");
    }
}

#[test]
fn given_a_compaction_block_with_no_signature_when_decoded_then_the_block_has_no_replay() {
    let mut decoder = native_decoder();
    let events = feed(
        &mut decoder,
        &[
            START,
            r#"{"type":"content_block_start","index":0,"content_block":{"type":"compaction","content":"S"}}"#,
            STOP,
        ],
    )
    .expect("readable");
    assert_eq!(compactions(&events), vec![expected("S", None)]);
}

#[test]
fn given_a_text_delta_for_a_compaction_block_when_decoded_then_it_is_a_payload_error() {
    let mut decoder = native_decoder();
    let refused = feed(
        &mut decoder,
        &[
            START,
            r#"{"type":"content_block_start","index":0,"content_block":{"type":"compaction","content":"S"}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"x"}}"#,
        ],
    );
    assert!(refused.is_err());
}

#[tokio::test]
async fn given_the_documented_stream_when_run_then_the_response_holds_one_compaction_block_with_its_replay()
 {
    let bytes = NATIVE_COMPACTION.as_bytes().to_vec();
    let called = call_with(
        dialect_options(MessagesOptions::new().with_native_compaction("anthropic")),
        &hello(),
        move |_| http("200 OK", &[("content-type", "text/event-stream")], &bytes),
    )
    .await;
    let blocks = called.response().blocks();
    assert_eq!(blocks.len(), 1);
    let ContentBlock::Compaction(block) = &blocks[0] else {
        panic!("not a compaction block: {blocks:?}");
    };
    assert_eq!(block.summary(), SUMMARY);
    let replay = block.replay().expect("replay material");
    assert_eq!(replay.format().as_str(), COMPACTION_FORMAT);
}

// The defect seen on a real call: the report of a native compaction held a usage of zeros. The
// documented stream has zero top-level counts and the work in the `compaction` iteration.
#[tokio::test]
async fn given_the_documented_stream_when_run_then_the_report_usage_is_the_compaction_iteration() {
    let bytes = NATIVE_COMPACTION.as_bytes().to_vec();
    let called = call_with(
        dialect_options(MessagesOptions::new().with_native_compaction("anthropic")),
        &hello(),
        move |_| http("200 OK", &[("content-type", "text/event-stream")], &bytes),
    )
    .await;
    let usage = called.outcome.report().usage().cloned().expect("a usage");
    assert_eq!(usage.input_tokens(), Some(144));
    assert_eq!(usage.output_tokens(), Some(276));
}
