use br_llm_clients_core::{CacheRequirement, ReasoningLevel};
use serde_json::{Value, json};

use crate::encode_shared_breakpoint::mark_before_last_user_text;
use crate::test_call::call_with;
use crate::test_fixtures::{body_of, dialect_with, request, settings, user};
use crate::test_server::http;
use crate::test_streams::BASIC;
use crate::test_thread::{assistant_text, call, one_call_turn, texts};
use crate::{AnthropicMessages, CacheTtl, MessagesOptions};

const FIVE_MINUTES: &str = r#"{"type":"ephemeral"}"#;

fn required(ttl: CacheTtl) -> AnthropicMessages {
    AnthropicMessages::with_options(
        &settings(ReasoningLevel::Off, CacheRequirement::Required, 1024),
        MessagesOptions::new().with_cache_ttl(ttl),
    )
}

/// Every block-level `cache_control` of the messages, with the place of its block.
fn markers(body: &Value) -> Vec<(usize, usize, Value)> {
    let mut found = Vec::new();
    for (m, message) in body["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .enumerate()
    {
        for (b, block) in message["content"]
            .as_array()
            .expect("content")
            .iter()
            .enumerate()
        {
            if let Some(marker) = block.get("cache_control") {
                found.push((m, b, marker.clone()));
            }
        }
    }
    found
}

fn five_minutes() -> Value {
    serde_json::from_str(FIVE_MINUTES).expect("json")
}

#[test]
fn given_a_history_and_a_closing_user_text_and_the_cache_required_when_encoded_then_the_last_block_before_the_text_is_marked()
 {
    let body = body_of(
        &required(CacheTtl::FiveMinutes),
        &request(vec![
            user("question"),
            assistant_text("answer"),
            user("summarize"),
        ]),
    );
    assert_eq!(markers(&body), vec![(1, 0, five_minutes())]);
    assert_eq!(body["messages"][1]["content"][0]["text"], "answer");
    assert_eq!(body["cache_control"], five_minutes());
}

#[test]
fn given_the_one_hour_lifetime_when_encoded_then_the_explicit_breakpoint_has_the_same_lifetime_as_the_automatic_one()
 {
    let body = body_of(
        &required(CacheTtl::OneHour),
        &request(vec![
            user("question"),
            assistant_text("answer"),
            user("summarize"),
        ]),
    );
    let one_hour = json!({"type": "ephemeral", "ttl": "1h"});
    assert_eq!(markers(&body), vec![(1, 0, one_hour.clone())]);
    assert_eq!(body["cache_control"], one_hour);
}

#[test]
fn given_the_cache_not_required_when_encoded_then_no_block_is_marked() {
    let body = body_of(
        &dialect_with(ReasoningLevel::Off, CacheRequirement::NotRequired),
        &request(vec![
            user("question"),
            assistant_text("answer"),
            user("summarize"),
        ]),
    );
    assert!(markers(&body).is_empty());
    assert!(body.get("cache_control").is_none());
}

#[test]
fn given_a_single_user_text_when_encoded_then_only_the_automatic_breakpoint_is_sent() {
    let body = body_of(
        &required(CacheTtl::FiveMinutes),
        &request(vec![user("hello")]),
    );
    assert!(markers(&body).is_empty());
    assert_eq!(body["cache_control"], five_minutes());
}

#[test]
fn given_a_closing_user_text_after_tool_results_when_encoded_then_the_block_before_the_text_is_marked()
 {
    let lookup = call("t1", "lookup", json!({"q": "x"}));
    let body = body_of(
        &required(CacheTtl::FiveMinutes),
        &request(vec![
            user("go"),
            one_call_turn(&lookup, texts(&["found"]), false),
            user("summarize"),
        ]),
    );
    let found = markers(&body);
    let [(m, b, marker)] = found.as_slice() else {
        panic!("expected one marker, got {found:?}");
    };
    assert_eq!(*marker, five_minutes());
    let marked = &body["messages"][*m]["content"][*b];
    assert_eq!(marked["type"], "tool_result", "{body}");
    let last = body["messages"].as_array().expect("messages").len() - 1;
    let closing = body["messages"][last]["content"]
        .as_array()
        .expect("content")
        .last()
        .expect("a block")
        .clone();
    assert_eq!(closing["text"], "summarize");
    assert!(closing.get("cache_control").is_none());
}

#[test]
fn given_a_tool_loop_step_that_ends_with_tool_results_when_encoded_then_no_block_is_marked() {
    let lookup = call("t1", "lookup", json!({"q": "x"}));
    let body = body_of(
        &required(CacheTtl::FiveMinutes),
        &request(vec![
            user("go"),
            one_call_turn(&lookup, texts(&["found"]), false),
        ]),
    );
    assert!(markers(&body).is_empty(), "{body}");
}

#[test]
fn given_blocks_that_take_no_marker_before_the_text_when_marked_then_the_nearest_markable_block_is_chosen()
 {
    let mut messages = vec![
        json!({"role": "user", "content": [{"type": "text", "text": "question"}]}),
        json!({"role": "assistant", "content": [
            {"type": "text", "text": "seen"},
            {"type": "thinking", "thinking": "", "signature": "s"},
            {"type": "redacted_thinking", "data": "d"},
            {"type": "compaction", "content": "summary", "signature": "c"},
            {"type": "text", "text": ""}
        ]}),
        json!({"role": "user", "content": [{"type": "text", "text": "summarize"}]}),
    ];
    mark_before_last_user_text(&mut messages, &five_minutes());
    assert_eq!(messages[1]["content"][0]["cache_control"], five_minutes());
    let blocks = messages[1]["content"].as_array().expect("content");
    for block in blocks.iter().skip(1) {
        assert!(block.get("cache_control").is_none(), "{block}");
    }
}

#[test]
fn given_no_markable_block_before_the_text_when_marked_then_nothing_is_marked() {
    let mut messages = vec![
        json!({"role": "assistant", "content": [{"type": "compaction", "content": "summary", "signature": "c"}]}),
        json!({"role": "user", "content": [{"type": "text", "text": "go on"}]}),
    ];
    let before = messages.clone();
    mark_before_last_user_text(&mut messages, &five_minutes());
    assert_eq!(messages, before);
}

#[test]
fn given_a_last_message_that_is_not_a_user_text_when_marked_then_nothing_is_marked() {
    let assistant_last = vec![
        json!({"role": "user", "content": [{"type": "text", "text": "q"}]}),
        json!({"role": "assistant", "content": [{"type": "text", "text": "a"}]}),
    ];
    let image_last = vec![
        json!({"role": "user", "content": [{"type": "text", "text": "q"}]}),
        json!({"role": "user", "content": [{"type": "image", "source": {}}]}),
    ];
    for messages in [assistant_last, image_last] {
        let mut marked = messages.clone();
        mark_before_last_user_text(&mut marked, &five_minutes());
        assert_eq!(marked, messages);
    }
}

#[tokio::test]
async fn given_a_summary_request_when_sent_then_the_wire_body_holds_two_breakpoints_of_the_same_lifetime()
 {
    let bytes = BASIC.as_bytes().to_vec();
    let called = call_with(
        required(CacheTtl::OneHour),
        &request(vec![
            user("question"),
            assistant_text("answer"),
            user("summarize"),
        ]),
        move |_| http("200 OK", &[("content-type", "text/event-stream")], &bytes),
    )
    .await;
    assert!(called.outcome.result().is_ok());
    let [sent] = called.received.as_slice() else {
        panic!("expected one request");
    };
    let body: Value = serde_json::from_slice(&sent.body).expect("json");
    let text = body.to_string();
    assert_eq!(text.matches("\"cache_control\"").count(), 2, "{text}");
    assert_eq!(
        markers(&body),
        vec![(1, 0, json!({"type": "ephemeral", "ttl": "1h"}))]
    );
    assert_eq!(
        body["cache_control"],
        json!({"type": "ephemeral", "ttl": "1h"})
    );
}
