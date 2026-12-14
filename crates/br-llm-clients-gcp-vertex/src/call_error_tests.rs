use std::time::Duration;

use br_llm_clients_core::ClientError;

use crate::test_call::{answer, answer_with, failure_of, hello};

const NOT_FOUND: &str = "Publisher Model `projects/p/locations/europe-west1/publishers/anthropic/models/claude-unknown` was not found or your project does not have access to it.";
const QUOTA: &str =
    "Quota exceeded for aiplatform.googleapis.com/online_prediction_requests_per_base_model.";

fn google(code: u16, message: &str, status: &str) -> serde_json::Value {
    serde_json::json!({"error": {"code": code, "message": message, "status": status}})
}

fn json(status: &str, body: &serde_json::Value) -> String {
    answer(status, "application/json", &body.to_string())
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[tokio::test]
async fn given_a_google_404_not_found_when_called_then_the_model_is_not_found_with_the_google_message()
 {
    let body = google(404, NOT_FOUND, "NOT_FOUND");
    assert_eq!(
        failure_of(&hello(false), json("404 Not Found", &body)).await,
        ClientError::ModelNotFound {
            detail: some(NOT_FOUND)
        }
    );
}

#[tokio::test]
async fn given_an_array_wrapped_google_404_not_found_when_called_then_the_model_is_not_found_with_the_google_message()
 {
    let body = serde_json::json!([google(404, NOT_FOUND, "NOT_FOUND")]);
    assert_eq!(
        failure_of(&hello(false), json("404 Not Found", &body)).await,
        ClientError::ModelNotFound {
            detail: some(NOT_FOUND)
        }
    );
}

#[tokio::test]
async fn given_google_errors_of_the_generic_table_when_called_then_each_detail_is_the_google_message()
 {
    let quota = serde_json::json!([google(429, QUOTA, "RESOURCE_EXHAUSTED")]);
    assert_eq!(
        failure_of(&hello(false), json("429 Too Many Requests", &quota)).await,
        ClientError::RateLimited {
            retry_after: None,
            detail: some(QUOTA),
        }
    );
    let unauthenticated = "Request had invalid authentication credentials.";
    let body = google(401, unauthenticated, "UNAUTHENTICATED");
    assert_eq!(
        failure_of(&hello(false), json("401 Unauthorized", &body)).await,
        ClientError::Authentication {
            detail: some(unauthenticated)
        }
    );
    let denied = "Permission 'aiplatform.endpoints.predict' denied on resource.";
    let body = serde_json::json!([google(403, denied, "PERMISSION_DENIED")]);
    assert_eq!(
        failure_of(&hello(false), json("403 Forbidden", &body)).await,
        ClientError::PermissionDenied {
            detail: some(denied)
        }
    );
}

#[tokio::test]
async fn given_a_google_error_without_a_case_that_carries_a_detail_when_called_then_the_body_and_the_status_are_kept()
 {
    let body = google(400, "Invalid JSON payload received.", "INVALID_ARGUMENT");
    let text = body.to_string();
    assert_eq!(
        failure_of(&hello(false), json("400 Bad Request", &body)).await,
        ClientError::ProviderRejected {
            status: Some(400),
            code: some("INVALID_ARGUMENT"),
            body: text,
        }
    );
}

#[tokio::test]
async fn given_an_anthropic_error_body_when_called_then_its_message_is_the_detail() {
    let body = serde_json::json!({"type": "error", "error": {"type": "overloaded_error", "message": "Overloaded"}});
    assert_eq!(
        failure_of(&hello(false), json("529 Overloaded", &body)).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: some("Overloaded"),
        }
    );
    let rate = "Rate limited, retry later.";
    let body = serde_json::json!({"type": "error", "error": {"type": "rate_limit_error", "message": rate}});
    let refused = answer_with(
        "429 Too Many Requests",
        "application/json",
        &[("retry-after", "7")],
        &body.to_string(),
    );
    assert_eq!(
        failure_of(&hello(false), refused).await,
        ClientError::RateLimited {
            retry_after: Some(Duration::from_secs(7)),
            detail: some(rate),
        }
    );
}

#[tokio::test]
async fn given_an_error_event_in_a_200_stream_when_called_then_its_message_is_the_detail() {
    let stream = concat!(
        "event: message_start\n",
        r#"data: {"type":"message_start","message":{"id":"msg_test","model":"m","usage":{"input_tokens":5,"output_tokens":1}}}"#,
        "\n\nevent: error\n",
        r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
        "\n\n",
    );
    assert_eq!(
        failure_of(&hello(false), answer("200 OK", "text/event-stream", stream)).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: some("Overloaded"),
        }
    );
}

const CYBER: &str =
    r#"{"type":"refusal","category":"cyber","explanation":"This request asks for an exploit."}"#;

fn refusal(blocks: &str, stop_details: &str) -> String {
    let start = r#"{"type":"message_start","message":{"id":"msg_test","model":"m","usage":{"input_tokens":5,"output_tokens":1}}}"#;
    let delta = format!(
        r#"{{"type":"message_delta","delta":{{"stop_reason":"refusal","stop_sequence":null,"stop_details":{stop_details}}},"usage":{{"output_tokens":2}}}}"#
    );
    let stream = format!(
        "event: message_start\ndata: {start}\n\n{blocks}event: message_delta\ndata: {delta}\n\nevent: message_stop\ndata: {{\"type\":\"message_stop\"}}\n\n"
    );
    answer("200 OK", "text/event-stream", &stream)
}

fn block(start: &str, delta: &str) -> String {
    format!(
        "event: content_block_start\ndata: {start}\n\nevent: content_block_delta\ndata: {delta}\n\nevent: content_block_stop\ndata: {}\n\n",
        r#"{"type":"content_block_stop","index":0}"#
    )
}

#[tokio::test]
async fn given_a_refusal_that_holds_text_or_a_tool_call_when_called_then_the_content_is_blocked_with_the_stop_details()
 {
    let text = block(
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
        r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Here is how"}}"#,
    );
    let tool = block(
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"toolu_1","name":"get_weather","input":{}}}"#,
        r#"{"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{}"}}"#,
    );
    let blocked = ClientError::ContentBlocked {
        detail: some("cyber: This request asks for an exploit."),
    };
    assert_eq!(
        failure_of(&hello(false), refusal(&text, CYBER)).await,
        blocked
    );
    assert_eq!(
        failure_of(&hello(true), refusal(&tool, CYBER)).await,
        blocked
    );
    assert_eq!(
        failure_of(
            &hello(false),
            refusal(&text, r#"{"type":"refusal","explanation":"Not this one."}"#)
        )
        .await,
        ClientError::ContentBlocked {
            detail: some("Not this one.")
        }
    );
}
