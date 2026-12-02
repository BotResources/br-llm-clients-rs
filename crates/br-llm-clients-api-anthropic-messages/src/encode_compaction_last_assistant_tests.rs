use br_llm_clients_core::{ClientError, render_history};
use br_llm_messages::PlainText;
use serde_json::json;

use crate::MessagesOptions;
use crate::test_compaction::{checkpoint, native_entry};
use crate::test_fixtures::{body_of, dialect, dialect_options, refusal_of, request, user};
use crate::test_thread::{assistant_text, call, call_block, calling, in_progress};

fn compacting(request: br_llm_clients_core::ClientRequest) -> br_llm_clients_core::ClientRequest {
    request
        .with_compaction(PlainText::new("Keep the names.").expect("instructions"))
        .expect("a compaction request")
}

fn native() -> crate::AnthropicMessages {
    dialect_options(MessagesOptions::new().with_native_compaction("anthropic"))
}

#[test]
fn given_a_history_that_ends_with_an_assistant_answer_when_a_native_compaction_is_asked_then_it_is_sent_as_it_stands()
 {
    let body = body_of(
        &native(),
        &compacting(request(vec![user("question"), assistant_text("answer")])),
    );
    assert_eq!(
        body["messages"],
        json!([
            {"role": "user", "content": [{"type": "text", "text": "question"}]},
            {"role": "assistant", "content": [{"type": "text", "text": "answer"}]}
        ])
    );
    assert_eq!(
        body["compaction"],
        json!({"type": "summarize", "instructions": "Keep the names."})
    );
}

#[test]
fn given_a_native_block_then_an_assistant_answer_last_when_a_native_compaction_is_asked_then_it_is_sent()
 {
    let body = body_of(
        &native(),
        &compacting(request(checkpoint(
            native_entry("anthropic"),
            vec![user("go on"), assistant_text("done")],
        ))),
    );
    let messages = body["messages"].as_array().expect("messages");
    assert_eq!(messages[0]["content"][0]["type"], "compaction");
    assert_eq!(messages.last().expect("a message")["role"], "assistant");
}

#[test]
fn given_a_last_assistant_message_ending_with_a_pending_tool_call_when_a_compaction_is_asked_then_the_rendering_refuses_it()
 {
    let lookup = call("t1", "lookup", json!({}));
    let request = compacting(request(vec![
        user("go"),
        in_progress(vec![calling(vec![call_block(&lookup)])]),
    ]));
    match render_history(&request) {
        Err(ClientError::InvalidMessages { reason }) => {
            assert!(reason.contains("has no result"), "{reason}");
        }
        other => panic!("expected InvalidMessages, got {other:?}"),
    }
}

#[test]
fn given_a_history_that_ends_with_an_assistant_answer_when_a_reply_is_asked_then_it_is_still_refused_as_a_prefill()
 {
    let refusal = refusal_of(
        &dialect(),
        &request(vec![user("question"), assistant_text("answer")]),
    );
    match refusal {
        ClientError::InvalidMessages { reason } => {
            assert!(
                reason.contains("the last message is an assistant message"),
                "{reason}"
            );
        }
        other => panic!("expected InvalidMessages, got {other:?}"),
    }
}
