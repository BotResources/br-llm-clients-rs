use std::time::Duration;

use br_llm_clients_common_call::{HttpClient, Secret};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{
    CacheRequirement, Client, ClientError, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use serde_json::{Value, json};

use crate::test_wire::{Capture, IgnoreSink, hello, lookup_tool, model, wire};
use crate::{ModelProfile, OpenAiClient, OpenAiConfig};

const KEY: &str = "sk-test-0123456789";
const MASKED_401: &str = "Incorrect API key provided: sk-test-****************6789. You can find your API key at https://platform.openai.com/account/api-keys.";

fn client(capture: &Capture) -> OpenAiClient {
    let settings = ClientSettings::new(
        model("gpt-4.1-mini"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http");
    let config = OpenAiConfig::new(Secret::new(KEY).expect("key"), ModelProfile::gpt_4_1_mini())
        .with_base(capture.base());
    OpenAiClient::new(settings, config, http).expect("client")
}

fn error_body(message: &str, kind: &str, code: Option<&str>) -> String {
    json!({"error": {"message": message, "type": kind, "param": null, "code": code}}).to_string()
}

async fn failure(reply: Vec<u8>, with_tool: bool) -> ClientError {
    let capture = Capture::replying(reply);
    let tools = if with_tool {
        vec![lookup_tool()]
    } else {
        vec![]
    };
    let outcome = client(&capture).call(&hello(tools), &mut IgnoreSink).await;
    outcome.result().expect_err("an error").clone()
}

async fn refused(status: &str, body: &str) -> ClientError {
    failure(wire(status, "application/json", body), false).await
}

fn stream(events: &[Value]) -> Vec<u8> {
    let text: String = events
        .iter()
        .map(|event| {
            format!(
                "event: {}\ndata: {event}\n\n",
                event["type"].as_str().unwrap_or("")
            )
        })
        .collect();
    wire("200 OK", "text/event-stream", &text)
}

fn created() -> Value {
    json!({"type": "response.created", "sequence_number": 0, "response": {
        "id": "resp_1", "object": "response", "status": "in_progress", "model": "gpt-4.1-mini",
        "output": [], "usage": null, "error": null, "incomplete_details": null}})
}

fn completed() -> Value {
    json!({"type": "response.completed", "sequence_number": 9, "response": {
        "id": "resp_1", "object": "response", "status": "completed", "model": "gpt-4.1-mini-2025-04-14",
        "output": [], "error": null, "incomplete_details": null,
        "usage": {"input_tokens": 5, "input_tokens_details": {"cached_tokens": 0},
                  "output_tokens": 3, "output_tokens_details": {"reasoning_tokens": 0},
                  "total_tokens": 8}}})
}

fn refusal_message(output_index: u64, text: &str) -> Vec<Value> {
    vec![
        json!({"type": "response.output_item.added", "output_index": output_index, "sequence_number": 1,
               "item": {"id": "msg_1", "type": "message", "status": "in_progress", "role": "assistant", "content": []}}),
        json!({"type": "response.content_part.added", "item_id": "msg_1", "output_index": output_index,
               "content_index": 0, "part": {"type": "refusal", "refusal": ""}, "sequence_number": 2}),
        json!({"type": "response.refusal.delta", "item_id": "msg_1", "output_index": output_index,
               "content_index": 0, "delta": text, "sequence_number": 3}),
        json!({"type": "response.output_item.done", "output_index": output_index, "sequence_number": 4,
               "item": {"id": "msg_1", "type": "message", "status": "completed", "role": "assistant",
                        "content": [{"type": "refusal", "refusal": text}]}}),
    ]
}

fn tool_call(output_index: u64) -> Vec<Value> {
    vec![
        json!({"type": "response.output_item.added", "output_index": output_index, "sequence_number": 5,
               "item": {"id": "fc_1", "type": "function_call", "status": "in_progress",
                        "arguments": "", "call_id": "call_1", "name": "lookup"}}),
        json!({"type": "response.output_item.done", "output_index": output_index, "sequence_number": 6,
               "item": {"id": "fc_1", "type": "function_call", "status": "completed",
                        "arguments": "{\"q\":\"x\"}", "call_id": "call_1", "name": "lookup"}}),
    ]
}

fn detail(message: &str) -> Option<String> {
    Some(message.to_owned())
}

#[tokio::test]
async fn given_a_401_with_a_masked_key_when_called_then_the_detail_is_the_message_with_the_masked_word_redacted()
 {
    let body = error_body(MASKED_401, "invalid_request_error", Some("invalid_api_key"));
    let error = refused("401 Unauthorized", &body).await;
    assert_eq!(
        error,
        ClientError::Authentication {
            detail: detail(
                "Incorrect API key provided: [redacted]. You can find your API key at https://platform.openai.com/account/api-keys."
            )
        }
    );
}

#[tokio::test]
async fn given_a_404_model_not_found_when_called_then_the_row_gives_the_message_of_the_api_as_detail()
 {
    let message = "The model `gpt-9` does not exist or you do not have access to it.";
    let body = error_body(message, "invalid_request_error", Some("model_not_found"));
    let error = refused("404 Not Found", &body).await;
    assert_eq!(
        error,
        ClientError::ModelNotFound {
            detail: detail(message)
        }
    );
}

#[tokio::test]
async fn given_a_400_context_length_exceeded_when_called_then_the_row_gives_the_message_of_the_api_as_detail()
 {
    let message = "Your input exceeds the context window of this model.";
    let body = error_body(
        message,
        "invalid_request_error",
        Some("context_length_exceeded"),
    );
    let error = refused("400 Bad Request", &body).await;
    assert_eq!(
        error,
        ClientError::ContextTooLong {
            limit: None,
            detail: detail(message)
        }
    );
}

#[tokio::test]
async fn given_a_context_length_error_in_the_stream_when_called_then_the_row_gives_the_message_of_the_event_as_detail()
 {
    let message = "Your input exceeds the context window of this model.";
    let error_event = json!({"type": "error", "code": "context_length_exceeded",
                             "message": message, "param": null, "sequence_number": 1});
    let error = failure(stream(&[created(), error_event]), false).await;
    assert_eq!(
        error,
        ClientError::ContextTooLong {
            limit: None,
            detail: detail(message)
        }
    );
}

#[tokio::test]
async fn given_the_statuses_of_the_tables_when_called_then_each_case_carries_the_message_of_the_api()
 {
    let quota = "You exceeded your current quota, please check your plan and billing details.";
    let rate = "Rate limit reached for gpt-4.1-mini on tokens per min (TPM).";
    let busy = "The server is overloaded.";
    let forbidden = "You are not allowed to sample from this model.";
    assert_eq!(
        refused(
            "429 Too Many Requests",
            &error_body(quota, "insufficient_quota", Some("insufficient_quota"))
        )
        .await,
        ClientError::QuotaExceeded {
            detail: detail(quota)
        }
    );
    assert!(matches!(
        refused("429 Too Many Requests", &error_body(rate, "requests", Some("rate_limit_exceeded"))).await,
        ClientError::RateLimited { detail: Some(said), .. } if said == rate
    ));
    assert!(matches!(
        refused("503 Service Unavailable", &error_body(busy, "server_error", None)).await,
        ClientError::Unavailable { detail: Some(said), .. } if said == busy
    ));
    assert_eq!(
        refused(
            "403 Forbidden",
            &error_body(forbidden, "invalid_request_error", None)
        )
        .await,
        ClientError::PermissionDenied {
            detail: detail(forbidden)
        }
    );
}

#[tokio::test]
async fn given_a_message_that_echoes_the_whole_key_when_called_then_the_detail_never_holds_it() {
    let message = format!("The key {KEY} is not allowed here.");
    let body = error_body(&message, "invalid_request_error", None);
    let error = refused("403 Forbidden", &body).await;
    let ClientError::PermissionDenied { detail: Some(said) } = error else {
        panic!("PermissionDenied with a detail was expected, got {error:?}");
    };
    assert!(!said.contains(KEY), "{said}");
    assert!(said.starts_with("The key "), "{said}");
}

#[tokio::test]
async fn given_a_reply_that_ends_with_a_refusal_when_called_then_the_content_is_blocked_with_the_refusal_text()
 {
    let mut events = vec![created()];
    events.extend(refusal_message(0, "I can't help with that."));
    events.push(completed());
    let error = failure(stream(&events), false).await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: detail("I can't help with that.")
        }
    );
}

#[tokio::test]
async fn given_a_refusal_beside_a_tool_call_when_called_then_the_content_is_blocked_whatever_it_holds()
 {
    let mut events = vec![created()];
    events.extend(refusal_message(0, "I won't run that."));
    events.extend(tool_call(1));
    events.push(completed());
    let error = failure(stream(&events), true).await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: detail("I won't run that.")
        }
    );
}
