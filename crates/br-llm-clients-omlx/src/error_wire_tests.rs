use br_llm_clients_core::{CacheRequirement, Client, ClientError, ClientRequest};
use serde_json::{Value, json};

use crate::Capabilities;
use crate::test_support::{build, settings};
use crate::test_wire::{Capture, IgnoreSink, hello, lookup_tool};

const JSON: (&str, &str) = ("content-type", "application/json");
const SSE: (&str, &str) = ("content-type", "text/event-stream");
const REFUSAL: &str = "I can't help with that.";

async fn error_of(request: &ClientRequest, status: &str, body: &str) -> ClientError {
    let capture = Capture::answering(status, &[JSON], body);
    called(request, &capture).await
}

async fn called(request: &ClientRequest, capture: &Capture) -> ClientError {
    let client = build(
        settings(None, CacheRequirement::NotRequired),
        Some(capture),
        Capabilities::everything(),
    )
    .expect("client");
    let outcome = client.call(request, &mut IgnoreSink).await;
    outcome.result().expect_err("an error").clone()
}

fn chunk(delta: Value, finish: Option<&str>) -> String {
    json!({
        "id": "chatcmpl-1",
        "object": "chat.completion.chunk",
        "created": 1,
        "model": "local-model",
        "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]
    })
    .to_string()
}

fn stream(chunks: &[String]) -> String {
    let mut text: String = chunks
        .iter()
        .map(|data| format!("data: {data}\n\n"))
        .collect();
    text.push_str("data: [DONE]\n\n");
    text
}

async fn streamed(request: &ClientRequest, chunks: &[String]) -> ClientError {
    let capture = Capture::answering("200 OK", &[SSE], &stream(chunks));
    called(request, &capture).await
}

fn openai_error(message: &str, kind: &str, code: Option<&str>) -> String {
    json!({"error": {"message": message, "type": kind, "param": null, "code": code}}).to_string()
}

#[tokio::test]
async fn given_the_steps_of_this_library_when_called_then_each_case_carries_the_error_message_trimmed()
 {
    let body = openai_error(" Model 'nope' not found ", "not_found_error", None);
    assert_eq!(
        error_of(&hello(vec![]), "404 Not Found", &body).await,
        ClientError::ModelNotFound {
            detail: Some("Model 'nope' not found".to_owned())
        }
    );
    let words = "Prompt is too long: 9000 tokens > 8192 maximum context length";
    let body = openai_error(
        words,
        "invalid_request_error",
        Some("context_length_exceeded"),
    );
    assert_eq!(
        error_of(&hello(vec![]), "400 Bad Request", &body).await,
        ClientError::ContextTooLong {
            limit: Some(8192),
            detail: Some(words.to_owned())
        }
    );
    let body = openai_error("Model is loading", "conflict_error", None);
    assert_eq!(
        error_of(&hello(vec![]), "409 Conflict", &body).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: Some("Model is loading".to_owned())
        }
    );
}

#[tokio::test]
async fn given_answers_of_the_generic_table_when_called_then_each_case_carries_the_error_message() {
    let body = openai_error("Invalid API key", "authentication_error", None);
    assert_eq!(
        error_of(&hello(vec![]), "401 Unauthorized", &body).await,
        ClientError::Authentication {
            detail: Some("Invalid API key".to_owned())
        }
    );
    let body = openai_error("Server queue is full", "server_error", None);
    let capture = Capture::answering(
        "503 Service Unavailable",
        &[JSON, ("retry-after", "1")],
        &body,
    );
    assert_eq!(
        called(&hello(vec![]), &capture).await,
        ClientError::Unavailable {
            retry_after: Some(std::time::Duration::from_secs(1)),
            detail: Some("Server queue is full".to_owned())
        }
    );
}

#[tokio::test]
async fn given_an_answer_with_no_error_message_when_called_then_the_case_has_no_detail() {
    for body in [r#"{"detail":"Not Found"}"#, "Unauthorized", "{}"] {
        assert_eq!(
            error_of(&hello(vec![]), "401 Unauthorized", body).await,
            ClientError::Authentication { detail: None },
            "{body}"
        );
    }
}

#[tokio::test]
async fn given_an_error_frame_inside_the_stream_when_called_then_it_is_a_provider_failure() {
    let frame = json!({"error": {"message": "prefill aborted", "type": "server_error",
        "code": "prefill_memory_aborted"}})
    .to_string();
    let error = streamed(&hello(vec![]), &[frame]).await;
    assert!(
        matches!(
            &error,
            ClientError::ProviderFailed { status: None, code: Some(code), .. }
                if code == "prefill_memory_aborted"
        ),
        "{error:?}"
    );
}

#[tokio::test]
async fn given_a_refusal_that_holds_text_when_called_then_the_content_is_blocked_with_the_refusal_text()
 {
    let error = streamed(
        &hello(vec![]),
        &[
            chunk(
                json!({"role": "assistant", "content": "Partial answer"}),
                None,
            ),
            chunk(json!({"refusal": REFUSAL}), None),
            chunk(json!({}), Some("stop")),
        ],
    )
    .await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: Some(REFUSAL.to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_refusal_that_holds_a_tool_call_when_called_then_the_content_is_blocked_with_the_refusal_text()
 {
    let call = json!([{"index": 0, "id": "c1", "type": "function",
        "function": {"name": "lookup", "arguments": "{\"q\":\"x\"}"}}]);
    let error = streamed(
        &hello(vec![lookup_tool()]),
        &[
            chunk(json!({"role": "assistant", "tool_calls": call}), None),
            chunk(json!({"refusal": REFUSAL}), None),
            chunk(json!({}), Some("stop")),
        ],
    )
    .await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: Some(REFUSAL.to_owned())
        }
    );
}
