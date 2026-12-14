use std::time::Duration;

use br_llm_clients_common_http::{HttpClient, HttpConfig};
use br_llm_clients_core::{
    CacheRequirement, Client, ClientError, ClientRequest, ClientSettings, MaxOutputTokens,
    ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::test_server::{TestServer, Wire, http, http_with};
use crate::test_wire::{Deltas, hello, hello_with_rules, ids};
use crate::{BedrockClient, BedrockConfig, BedrockCredential, Secret};

const MODEL: &str = "eu.anthropic.claude-haiku-5-5";
const CYBER: &str =
    r#"{"type":"refusal","category":"cyber","explanation":"the request asks for working malware"}"#;

fn settings() -> ClientSettings {
    ClientSettings::new(
        ModelName::new(MODEL).expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    )
}

async fn failure(
    request: &ClientRequest,
    reply: impl Fn() -> Wire + Send + Sync + 'static,
) -> ClientError {
    let server = TestServer::start(move |_| reply()).await;
    let long = Duration::from_secs(30);
    let key = Secret::new("bedrock-api-key-0123456789").expect("key");
    let config = BedrockConfig::new("eu-north-1", BedrockCredential::ApiKey(key))
        .with_base(server.base())
        .with_id_source(ids());
    let http = HttpClient::new(HttpConfig::new(long, long, long)).expect("http");
    let client = BedrockClient::new(settings(), config, http).expect("client");
    let outcome = client.call(request, &mut Deltas).await;
    outcome.into_parts().1.expect_err("a failure")
}

async fn refused(
    status: &'static str,
    error_type: &'static str,
    body: &'static str,
) -> ClientError {
    failure(&hello(), move || {
        http_with(
            status,
            "application/json",
            &[("x-amzn-ErrorType", error_type)],
            body,
        )
    })
    .await
}

fn stream(blocks: &str) -> String {
    let start = r#"{"type":"message_start","message":{"id":"msg_test","model":"m","usage":{"input_tokens":5,"output_tokens":1}}}"#;
    let delta = format!(
        r#"{{"type":"message_delta","delta":{{"stop_reason":"refusal","stop_details":{CYBER}}},"usage":{{"output_tokens":2}}}}"#
    );
    format!(
        "event: message_start\ndata: {start}\n\n{blocks}event: message_delta\ndata: {delta}\n\nevent: message_stop\ndata: {{\"type\":\"message_stop\"}}\n\n"
    )
}

fn block(index: u8, start: &str, delta: &str) -> String {
    format!(
        "event: content_block_start\ndata: {{\"type\":\"content_block_start\",\"index\":{index},\"content_block\":{start}}}\n\n\
         event: content_block_delta\ndata: {{\"type\":\"content_block_delta\",\"index\":{index},\"delta\":{delta}}}\n\n\
         event: content_block_stop\ndata: {{\"type\":\"content_block_stop\",\"index\":{index}}}\n\n"
    )
}

fn text_block() -> String {
    block(
        0,
        r#"{"type":"text","text":""}"#,
        r#"{"type":"text_delta","text":"Here is the start"}"#,
    )
}

fn tool_block() -> String {
    block(
        1,
        r#"{"type":"tool_use","id":"toolu_1","name":"get_weather","input":{}}"#,
        r#"{"type":"input_json_delta","partial_json":"{}"}"#,
    )
}

fn blocked() -> ClientError {
    ClientError::ContentBlocked {
        detail: Some("cyber: the request asks for working malware".to_owned()),
    }
}

#[tokio::test]
async fn given_a_refusal_that_holds_text_when_called_then_the_content_is_blocked_with_the_stop_details()
 {
    let body = stream(&text_block());
    let error = failure(&hello(), move || http("200 OK", "text/event-stream", &body)).await;
    assert_eq!(error, blocked());
}

#[tokio::test]
async fn given_a_refusal_that_holds_a_tool_call_when_called_then_the_content_is_blocked_with_the_stop_details()
 {
    let body = stream(&(text_block() + &tool_block()));
    let error = failure(&hello_with_rules(), move || {
        http("200 OK", "text/event-stream", &body)
    })
    .await;
    assert_eq!(error, blocked());
}

#[tokio::test]
async fn given_an_error_type_with_a_namespace_and_white_space_when_called_then_the_code_is_the_trimmed_name()
 {
    let error = refused(
        "424 Failed Dependency",
        " ModelErrorException :http://internal.amazon.com/coral/com.amazon.bedrock/",
        r#"{"message":"Received error from the model"}"#,
    )
    .await;
    assert!(
        matches!(
            &error,
            ClientError::ProviderRejected { status: Some(424), code: Some(code), .. }
                if code == "ModelErrorException"
        ),
        "{error:?}"
    );
}

#[tokio::test]
async fn given_a_body_that_gives_a_code_when_called_then_the_code_of_the_body_wins_over_the_header()
{
    let body = r#"{"type":"error","error":{"type":"invalid_request_error","message":"the words of the body"}}"#;
    let error = refused("422 Unprocessable Entity", "ValidationException", body).await;
    assert_eq!(
        error,
        ClientError::ProviderRejected {
            status: Some(422),
            code: Some("invalid_request_error".to_owned()),
            body: body.to_owned(),
        }
    );
}

#[tokio::test]
async fn given_a_message_that_is_not_a_string_when_called_then_the_capital_message_is_the_detail() {
    let error = refused(
        "403 Forbidden",
        "AccessDeniedException",
        r#"{"message":7,"Message":"the words of Bedrock"}"#,
    )
    .await;
    assert_eq!(
        error,
        ClientError::PermissionDenied {
            detail: Some("the words of Bedrock".to_owned())
        }
    );
}

#[tokio::test]
async fn given_both_message_members_when_called_then_the_lower_case_message_is_the_detail() {
    let error = refused(
        "403 Forbidden",
        "AccessDeniedException",
        r#"{"message":"the runtime words","Message":"the gateway words"}"#,
    )
    .await;
    assert_eq!(
        error,
        ClientError::PermissionDenied {
            detail: Some("the runtime words".to_owned())
        }
    );
}
