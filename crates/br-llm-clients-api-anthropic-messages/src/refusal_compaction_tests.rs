use br_llm_clients_common_call::{Dialect, ErrorInfo};
use br_llm_clients_core::{ClientError, ClientRequest, render_history};
use br_llm_messages::PlainText;
use serde_json::{Value, json};

use crate::test_call::call_with;
use crate::test_compaction::{checkpoint, native_entry, summary_text};
use crate::test_fixtures::{dialect_options, request, user};
use crate::test_server::http;
use crate::test_streams::BASIC;
use crate::{AnthropicMessages, MessagesOptions};

const CONTENT_MISMATCH: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"messages.0.content.0: `compaction` block `content` does not match its `signature`","details":{"error_code":"compaction_content_mismatch"}},"request_id":"req_test_1"}"#;
const SIGNATURE_INVALID: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"messages.0.content.0: `compaction` block `signature` is not valid","details":{"error_code":"compaction_signature_invalid"}},"request_id":"req_test_2"}"#;
const SIGNATURE_MISSING: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"messages.0.content.0: a `compaction` block with `content` requires its `signature`: send the block exactly as it was returned"},"request_id":"req_test_3"}"#;
const UNAVAILABLE: &str = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded","details":{"error_code":"compaction_unavailable"}}}"#;

fn native() -> AnthropicMessages {
    dialect_options(MessagesOptions::new().with_native_compaction("anthropic"))
}

fn with_block() -> ClientRequest {
    request(checkpoint(native_entry("anthropic"), vec![user("go on")]))
}

fn refusal(status: u16, body: &str) -> ErrorInfo {
    let info = ErrorInfo::new(body).with_status(status);
    match serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value["error"]["type"].as_str().map(str::to_owned))
    {
        Some(code) => info.with_code(code),
        None => info,
    }
}

fn after(request: &ClientRequest, info: &ErrorInfo) -> Option<Result<Value, ClientError>> {
    let history = render_history(request).expect("a rendering");
    native()
        .encode_after_refusal(request, &history, info)
        .map(|result| {
            result.map(|encoded| {
                assert!(
                    !encoded
                        .headers()
                        .iter()
                        .any(|(name, _)| name == "anthropic-beta"),
                    "the resend holds the compaction header"
                );
                serde_json::from_slice(encoded.body()).expect("json")
            })
        })
}

#[test]
fn given_a_native_block_refused_with_either_code_when_asked_after_the_refusal_then_the_text_form_is_given()
 {
    for body in [CONTENT_MISMATCH, SIGNATURE_INVALID] {
        let resend = after(&with_block(), &refusal(400, body))
            .expect("a resend")
            .expect("encoded");
        assert_eq!(
            resend["messages"],
            json!([{"role": "user", "content": [
                {"type": "text", "text": summary_text()},
                {"type": "text", "text": "go on"},
            ]}])
        );
    }
}

#[test]
fn given_another_refusal_when_asked_after_the_refusal_then_no_resend_is_given() {
    for info in [
        refusal(400, SIGNATURE_MISSING),
        refusal(529, UNAVAILABLE),
        refusal(500, CONTENT_MISMATCH),
        refusal(400, "not json"),
    ] {
        assert!(after(&with_block(), &info).is_none(), "{info:?}");
    }
}

#[test]
fn given_a_request_with_no_native_block_when_refused_with_the_code_then_no_resend_is_given() {
    let text_only = request(checkpoint(native_entry("aws-bedrock"), vec![user("go on")]));
    assert!(after(&text_only, &refusal(400, CONTENT_MISMATCH)).is_none());
    assert!(
        after(
            &request(vec![user("hello")]),
            &refusal(400, CONTENT_MISMATCH)
        )
        .is_none()
    );
}

#[test]
fn given_a_request_for_a_native_compaction_when_refused_with_the_code_then_no_resend_is_given() {
    let asking = with_block()
        .with_compaction(PlainText::new("summarize").expect("instructions"))
        .expect("a compaction request");
    assert!(after(&asking, &refusal(400, CONTENT_MISMATCH)).is_none());
}

fn json_body(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("json body")
}

#[tokio::test]
async fn given_a_refused_native_block_when_run_then_the_text_form_is_sent_once_and_the_caller_sees_the_reply()
 {
    let stream = BASIC.as_bytes().to_vec();
    let called = call_with(native(), &with_block(), move |n| {
        if n == 0 {
            http(
                "400 Bad Request",
                &[("content-type", "application/json")],
                CONTENT_MISMATCH.as_bytes(),
            )
        } else {
            http("200 OK", &[("content-type", "text/event-stream")], &stream)
        }
    })
    .await;
    assert!(
        called.outcome.result().is_ok(),
        "{:?}",
        called.outcome.result()
    );
    assert_eq!(called.received.len(), 2);
    assert_eq!(
        called.received[0].header_values("anthropic-beta"),
        vec!["compact-2026-09-04"]
    );
    assert!(
        called.received[1]
            .header_values("anthropic-beta")
            .is_empty()
    );
    assert_eq!(
        json_body(&called.received[1].body)["messages"][0]["content"][0],
        json!({"type": "text", "text": summary_text()})
    );
}

#[tokio::test]
async fn given_a_second_refusal_when_run_then_it_is_returned_and_no_third_request_is_sent() {
    let called = call_with(native(), &with_block(), move |_| {
        http(
            "400 Bad Request",
            &[("content-type", "application/json")],
            CONTENT_MISMATCH.as_bytes(),
        )
    })
    .await;
    assert_eq!(called.received.len(), 2);
    assert!(matches!(
        called.error(),
        ClientError::ProviderRejected {
            status: Some(400),
            ..
        }
    ));
}
