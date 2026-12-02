use br_llm_clients_core::{ClientError, ReasoningLevel, compaction_text};
use br_llm_messages::{AgentId, Compaction, EntryId, PlainText, Uuid};
use serde_json::json;

use crate::test_support::{
    dialect, dialect_for, encode_error, encoded_body, messages_of, request_of,
};
use crate::test_thread::compaction_turns;
use crate::{ChatCompletionsOptions, ReasoningTable};

fn framed(summary: &str) -> String {
    let agent = AgentId::from_uuid(Uuid::now_v7()).expect("agent");
    let compaction =
        Compaction::new(EntryId::mint(), agent, summary, EntryId::mint()).expect("compaction");
    compaction_text(&compaction)
}

#[test]
fn given_a_compaction_entry_with_replay_and_producer_when_encoded_then_the_summary_is_user_text_merged_with_the_next_entry()
 {
    let request = request_of(compaction_turns("THE SUMMARY", true, "new question"));
    assert_eq!(
        messages_of(&dialect(), &request),
        [json!({"role": "user", "content": [
            {"type": "text", "text": framed("THE SUMMARY")},
            {"type": "text", "text": "new question"}
        ]})]
    );
}

#[test]
fn given_a_compaction_entry_when_encoded_then_the_body_holds_no_trace_of_its_replay_or_producer() {
    let request = request_of(compaction_turns("S", true, "q"));
    let text = encoded_body(&dialect(), &request).to_string();
    assert!(!text.contains("opaque"));
    assert!(!text.contains("model-x"));
    assert!(!text.contains("compaction"));
}

#[test]
fn given_a_request_for_a_native_compaction_when_encoded_then_it_is_refused_and_nothing_is_sent() {
    let request = request_of(compaction_turns("S", false, "q"))
        .with_compaction(PlainText::new("summarize").expect("text"))
        .expect("request");
    assert_eq!(
        encode_error(&dialect(), &request),
        ClientError::CompactionNotSupported
    );
}

#[test]
fn given_a_refused_level_and_a_native_compaction_when_encoded_then_the_level_is_refused_first() {
    let request = request_of(compaction_turns("S", false, "q"))
        .with_compaction(PlainText::new("summarize").expect("text"))
        .expect("request");
    let dialect = dialect_for(
        ReasoningLevel::Off,
        ChatCompletionsOptions::new(ReasoningTable::openai_effort_without_none()),
    );
    assert!(matches!(
        encode_error(&dialect, &request),
        ClientError::ReasoningNotSupported { .. }
    ));
}
