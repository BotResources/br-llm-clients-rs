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

#[tokio::test]
async fn given_a_400_over_the_kv_size_when_called_then_the_context_is_too_long_with_the_whole_detail_trimmed()
 {
    let words =
        "Request needs 9000 tokens (prompt 8000 + max_tokens 1000), but MAX_KV_SIZE is 8192.";
    let body = json!({"detail": format!("{words}  \n")}).to_string();
    assert_eq!(
        error_of(&hello(vec![]), "400 Bad Request", &body).await,
        ClientError::ContextTooLong {
            limit: Some(8192),
            detail: Some(words.to_owned()),
        }
    );
}

#[tokio::test]
async fn given_server_errors_of_the_generic_table_when_called_then_each_carries_the_detail_text() {
    let body = json!({"detail": "  Invalid API key  "}).to_string();
    assert_eq!(
        error_of(&hello(vec![]), "401 Unauthorized", &body).await,
        ClientError::Authentication {
            detail: Some("Invalid API key".to_owned())
        }
    );
    let body = json!({"detail": "Forbidden"}).to_string();
    assert_eq!(
        error_of(&hello(vec![]), "403 Forbidden", &body).await,
        ClientError::PermissionDenied {
            detail: Some("Forbidden".to_owned())
        }
    );
    let body = json!({"detail": "Too many requests"}).to_string();
    assert_eq!(
        error_of(&hello(vec![]), "429 Too Many Requests", &body).await,
        ClientError::RateLimited {
            retry_after: None,
            detail: Some("Too many requests".to_owned())
        }
    );
    let body = json!({"detail": "Model is loading"}).to_string();
    assert_eq!(
        error_of(&hello(vec![]), "503 Service Unavailable", &body).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: Some("Model is loading".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_body_whose_detail_is_not_a_text_when_called_then_the_case_has_no_detail() {
    for body in [
        r#"{"detail":[{"loc":["body"],"msg":"field required"}]}"#,
        "Unauthorized",
        "{}",
        r#"{"detail":"   "}"#,
    ] {
        assert_eq!(
            error_of(&hello(vec![]), "401 Unauthorized", body).await,
            ClientError::Authentication { detail: None },
            "{body}"
        );
    }
}

#[tokio::test]
async fn given_a_body_with_a_chat_error_message_when_called_then_the_chat_dialect_message_wins() {
    let body = json!({"error": {"message": "route words"}, "detail": "server words"}).to_string();
    assert_eq!(
        error_of(&hello(vec![]), "401 Unauthorized", &body).await,
        ClientError::Authentication {
            detail: Some("route words".to_owned())
        }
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
