use br_llm_clients_core::{ClientError, compaction_text};
use br_llm_messages::{AgentId, Compaction, PlainText, Uuid};
use serde_json::json;

use crate::test_history::{compaction_turns, fresh_entry};
use crate::test_requests::{body_of, dialect, encode_body, request};
use br_llm_clients_core::ReasoningLevel;

fn framed(summary: &str) -> String {
    let agent = AgentId::from_uuid(Uuid::now_v7()).expect("agent");
    let compaction =
        Compaction::new(fresh_entry(), agent, summary, fresh_entry()).expect("compaction");
    compaction_text(&compaction)
}

#[test]
fn given_a_compaction_entry_with_replay_and_producer_when_encoded_then_the_summary_is_an_input_text_of_the_user_message()
 {
    let body = body_of(&request(compaction_turns(
        "THE SUMMARY",
        true,
        "new question",
    )));
    assert_eq!(
        body["input"],
        json!([{
            "type": "message",
            "role": "user",
            "content": [
                {"type": "input_text", "text": framed("THE SUMMARY")},
                {"type": "input_text", "text": "new question"}
            ]
        }])
    );
}

#[test]
fn given_a_compaction_entry_when_encoded_then_no_item_of_type_compaction_and_no_replay_or_producer_is_sent()
 {
    let text = body_of(&request(compaction_turns("S", true, "q"))).to_string();
    assert!(!text.contains("\"compaction\""));
    assert!(!text.contains("opaque"));
    assert!(!text.contains("model-x"));
}

#[test]
fn given_a_request_for_a_native_compaction_when_encoded_then_it_is_refused() {
    let native = request(compaction_turns("S", false, "q"))
        .with_compaction(PlainText::new("summarize").expect("text"))
        .expect("request");
    assert_eq!(
        encode_body(&dialect(ReasoningLevel::Off), &native),
        Err(ClientError::CompactionNotSupported)
    );
}
