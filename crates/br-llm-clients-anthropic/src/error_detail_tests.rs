use std::time::Duration;

use br_llm_clients_common_http::{HttpClient, HttpConfig, Secret};
use br_llm_clients_core::{
    CacheRequirement, Client, ClientError, ClientRequest, ClientSettings, LimitKind,
    MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::test_server::{TestServer, Wire, http, http_with};
use crate::test_wire::{Deltas, hello, hello_with_rules, ids};
use crate::{AnthropicClient, AnthropicConfig};

const KEY: &str = "sk-ant-test-0123456789";

fn client(server: &TestServer) -> AnthropicClient {
    let settings = ClientSettings::new(
        ModelName::new("claude-haiku-5-5").expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let long = Duration::from_secs(30);
    let http = HttpClient::new(HttpConfig::new(long, long, long)).expect("http");
    let config = AnthropicConfig::new(Secret::new(KEY).expect("key"))
        .with_base(server.base())
        .with_id_source(ids());
    AnthropicClient::new(settings, config, http).expect("client")
}

async fn failure_of(request: &ClientRequest, reply: Wire) -> ClientError {
    let reply = std::sync::Mutex::new(Some(reply));
    let server = TestServer::start(move |_| {
        reply
            .lock()
            .expect("reply")
            .take()
            .expect("one request only")
    })
    .await;
    let outcome = client(&server).call(request, &mut Deltas).await;
    outcome.result().expect_err("a failure").clone()
}

async fn refused(status: &str, headers: &[(&str, &str)], body: &str) -> ClientError {
    failure_of(
        &hello(),
        http_with(status, "application/json", headers, body),
    )
    .await
}

fn body(kind: &str, message: &str) -> String {
    serde_json::json!({"type": "error", "error": {"type": kind, "message": message}}).to_string()
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[tokio::test]
async fn given_the_rows_of_the_table_that_carry_a_detail_when_called_then_each_detail_is_the_error_message()
 {
    let unauthorized = "invalid x-api-key";
    assert_eq!(
        refused(
            "401 Unauthorized",
            &[],
            &body("authentication_error", unauthorized)
        )
        .await,
        ClientError::Authentication {
            detail: some(unauthorized)
        }
    );
    let billing = "Your credit balance is too low to access the Anthropic API.";
    assert_eq!(
        refused("402 Payment Required", &[], &body("billing_error", billing)).await,
        ClientError::QuotaExceeded {
            detail: some(billing)
        }
    );
    let permission = "Your API key does not have permission to use the specified resource.";
    assert_eq!(
        refused("403 Forbidden", &[], &body("permission_error", permission)).await,
        ClientError::PermissionDenied {
            detail: some(permission)
        }
    );
    let usage =
        "You have reached your specified API usage limits. You will regain access on 2026-12-31.";
    assert_eq!(
        refused(
            "400 Bad Request",
            &[],
            &body("invalid_request_error", usage)
        )
        .await,
        ClientError::QuotaExceeded {
            detail: some(usage)
        }
    );
    let rate = "Number of request tokens has exceeded your per-minute rate limit.";
    assert_eq!(
        refused(
            "429 Too Many Requests",
            &[("retry-after", "7")],
            &body("rate_limit_error", rate)
        )
        .await,
        ClientError::RateLimited {
            retry_after: Some(Duration::from_secs(7)),
            detail: some(rate),
        }
    );
    let overloaded = "Overloaded";
    assert_eq!(
        refused("529 Overloaded", &[], &body("overloaded_error", overloaded)).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: some(overloaded),
        }
    );
}

#[tokio::test]
async fn given_a_spend_limit_when_called_then_the_quota_is_exceeded_with_the_error_message() {
    let message = "You have reached your spend limit.";
    let spend = serde_json::json!({"type": "error", "error": {
        "type": "rate_limit_error",
        "message": message,
        "details": {"error_code": "enforced_spend_limit_reached"},
    }})
    .to_string();
    assert_eq!(
        refused("429 Too Many Requests", &[], &spend).await,
        ClientError::QuotaExceeded {
            detail: some(message)
        }
    );
}

#[tokio::test]
async fn given_the_rows_that_carry_no_detail_when_called_then_the_body_is_kept_as_received() {
    let not_found = body("not_found_error", "model: claude-unknown");
    assert_eq!(
        refused("404 Not Found", &[], &not_found).await,
        ClientError::ProviderRejected {
            status: Some(404),
            code: some("not_found_error"),
            body: not_found,
        }
    );
    let too_large = body(
        "request_too_large",
        "Request exceeds the maximum allowed size.",
    );
    assert_eq!(
        refused("413 Payload Too Large", &[], &too_large).await,
        ClientError::LimitExceeded {
            kind: LimitKind::Other,
            description: too_large,
        }
    );
}

#[tokio::test]
async fn given_an_error_event_in_a_200_stream_when_called_then_the_detail_is_its_error_message() {
    let stream = concat!(
        "event: message_start\n",
        r#"data: {"type":"message_start","message":{"id":"msg_test","model":"m","usage":{"input_tokens":5,"output_tokens":1}}}"#,
        "\n\nevent: error\n",
        r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
        "\n\n",
    );
    assert_eq!(
        failure_of(&hello(), http("200 OK", "text/event-stream", stream)).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: some("Overloaded"),
        }
    );
}

#[tokio::test]
async fn given_an_error_message_that_echoes_the_key_when_called_then_the_detail_holds_redacted() {
    let echoed = format!("invalid x-api-key: {KEY}");
    let error = refused(
        "401 Unauthorized",
        &[],
        &body("authentication_error", &echoed),
    )
    .await;
    assert_eq!(
        error,
        ClientError::Authentication {
            detail: some("invalid x-api-key: [redacted]")
        }
    );
    assert!(!error.to_string().contains(KEY));
}

// A refusal of Anthropic, with the given content blocks before the final delta.
fn refusal_stream(blocks: &str, stop_details: &str) -> Wire {
    let stream = format!(
        "event: message_start\ndata: {}\n\n{blocks}event: message_delta\ndata: {}\n\nevent: message_stop\ndata: {}\n\n",
        r#"{"type":"message_start","message":{"id":"msg_test","model":"m","usage":{"input_tokens":5,"output_tokens":1}}}"#,
        format_args!(
            r#"{{"type":"message_delta","delta":{{"stop_reason":"refusal","stop_sequence":null,"stop_details":{stop_details}}},"usage":{{"output_tokens":2}}}}"#
        ),
        r#"{"type":"message_stop"}"#,
    );
    http("200 OK", "text/event-stream", &stream)
}

const TEXT_BLOCK: &str = concat!(
    "event: content_block_start\n",
    r#"data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
    "\n\nevent: content_block_delta\n",
    r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Here is how"}}"#,
    "\n\nevent: content_block_stop\n",
    r#"data: {"type":"content_block_stop","index":0}"#,
    "\n\n",
);

const TOOL_BLOCK: &str = concat!(
    "event: content_block_start\n",
    r#"data: {"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"toolu_1","name":"get_weather","input":{}}}"#,
    "\n\nevent: content_block_delta\n",
    r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{}"}}"#,
    "\n\nevent: content_block_stop\n",
    r#"data: {"type":"content_block_stop","index":0}"#,
    "\n\n",
);

const CYBER: &str =
    r#"{"type":"refusal","category":"cyber","explanation":"This request asks for an exploit."}"#;

#[tokio::test]
async fn given_a_refusal_that_holds_text_when_called_then_the_content_is_blocked_with_the_stop_details()
 {
    assert_eq!(
        failure_of(&hello(), refusal_stream(TEXT_BLOCK, CYBER)).await,
        ClientError::ContentBlocked {
            detail: some("cyber: This request asks for an exploit.")
        }
    );
}

#[tokio::test]
async fn given_a_refusal_that_holds_a_tool_call_when_called_then_the_content_is_blocked_with_the_stop_details()
 {
    assert_eq!(
        failure_of(&hello_with_rules(), refusal_stream(TOOL_BLOCK, CYBER)).await,
        ClientError::ContentBlocked {
            detail: some("cyber: This request asks for an exploit.")
        }
    );
}

#[tokio::test]
async fn given_a_refusal_with_one_word_of_the_two_when_called_then_the_detail_is_that_word() {
    let category = r#"{"type":"refusal","category":"cyber","explanation":null}"#;
    assert_eq!(
        failure_of(&hello(), refusal_stream("", category)).await,
        ClientError::ContentBlocked {
            detail: some("cyber")
        }
    );
    let explanation = r#"{"type":"refusal","explanation":" Not this one. "}"#;
    assert_eq!(
        failure_of(&hello(), refusal_stream(TEXT_BLOCK, explanation)).await,
        ClientError::ContentBlocked {
            detail: some("Not this one.")
        }
    );
    assert_eq!(
        failure_of(&hello(), refusal_stream(TEXT_BLOCK, "null")).await,
        ClientError::ContentBlocked { detail: None }
    );
}
