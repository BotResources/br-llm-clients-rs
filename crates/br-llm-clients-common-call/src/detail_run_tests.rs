use std::sync::Arc;

use br_llm_clients_common_http::Secret;
use br_llm_clients_core::{ClientError, MaxOutputTokens};
use br_llm_messages::ResponseEnding;

use crate::test_decoder::EndScript;
use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{failure_of, spec_for, user_request};
use crate::test_requests::structured_request;
use crate::test_server::{TestServer, http};
use crate::test_stream::{body, dialect_ending, drive_one};

fn said(text: &str) -> Option<String> {
    Some(text.to_owned())
}

fn limited(tokens: u32) -> Arc<ScriptedDialect> {
    Arc::new(ScriptedDialect {
        end: EndScript::Events(Vec::new()),
        max_output_tokens: Some(MaxOutputTokens::new(tokens).expect("tokens")),
        ..ScriptedDialect::default()
    })
}

async fn plain(lines: &[&str]) -> Result<br_llm_messages::ModelResponse, ClientError> {
    let dialect = dialect_ending(EndScript::Events(Vec::new()));
    drive_one(&dialect, &user_request(), body(&[lines]))
        .await
        .result
}

#[tokio::test]
async fn given_a_refusal_with_the_provider_words_and_partial_text_when_read_then_it_is_blocked_with_them()
 {
    let result = plain(&[
        "start a text",
        "text a I can help with",
        "end a",
        "detail cyber: the request asks for malware",
        "stop refusal",
    ])
    .await;
    assert_eq!(
        result,
        Err(ClientError::ContentBlocked {
            detail: said("cyber: the request asks for malware")
        })
    );
}

#[tokio::test]
async fn given_a_refusal_with_a_tool_call_when_read_then_it_is_blocked() {
    let result = plain(&[
        "start a tool search id1",
        "args a {}",
        "end a",
        "stop refusal",
        "detail cyber",
    ])
    .await;
    assert_eq!(
        result,
        Err(ClientError::ContentBlocked {
            detail: said("cyber")
        })
    );
}

#[tokio::test]
async fn given_a_refusal_with_a_structured_value_when_read_then_it_is_blocked() {
    let dialect = dialect_ending(EndScript::Events(Vec::new()));
    let lines = ["start a structured", "struct a {}", "end a", "stop refusal"];
    let driven = drive_one(&dialect, &structured_request(false), body(&[&lines])).await;
    assert_eq!(
        driven.result,
        Err(ClientError::ContentBlocked { detail: None })
    );
}

#[tokio::test]
async fn given_a_filter_with_the_provider_words_when_nothing_is_usable_then_it_is_blocked_with_them()
 {
    let result = plain(&["detail policy", "stop filter"]).await;
    assert_eq!(
        result,
        Err(ClientError::ContentBlocked {
            detail: said("policy")
        })
    );
}

#[tokio::test]
async fn given_two_stop_details_when_read_then_the_reply_is_malformed() {
    let result = plain(&["detail one", "detail two", "stop refusal"]).await;
    assert!(matches!(result, Err(ClientError::MalformedResponse { .. })));
}

#[tokio::test]
async fn given_an_exhausted_reply_with_nothing_usable_when_read_then_the_error_names_the_limit_of_the_call()
 {
    let driven = drive_one(&limited(8192), &user_request(), body(&[&["stop exhaust"]])).await;
    let error = driven.result.expect_err("unusable");
    assert_eq!(
        error,
        ClientError::ReplyUnusable {
            ending: ResponseEnding::output_exhaustion(),
            max_output_tokens: Some(MaxOutputTokens::new(8192).expect("tokens")),
        }
    );
    assert_eq!(
        error.to_string(),
        "the reply holds nothing usable: the output limit max_output_tokens (8192) was reached"
    );
}

#[tokio::test]
async fn given_another_ending_with_nothing_usable_when_read_then_no_limit_is_named() {
    let driven = drive_one(&limited(8192), &user_request(), body(&[&["stop finished"]])).await;
    assert_eq!(
        driven.result,
        Err(ClientError::ReplyUnusable {
            ending: ResponseEnding::finished(),
            max_output_tokens: None,
        })
    );
}

#[tokio::test]
async fn given_a_refusal_over_the_wire_with_a_message_holding_a_secret_when_run_then_the_detail_is_cleaned()
 {
    let answer = br#"{"error":{"message":" Too many requests for sk-777 "}}"#;
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(move |_| http("429 Too Many Requests", &[], answer)).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"))
        .with_secrets(vec![Secret::new("sk-777").expect("secret")]);
    assert_eq!(
        failure_of(&spec, &user_request()).await,
        ClientError::RateLimited {
            retry_after: None,
            detail: said("Too many requests for [redacted]")
        }
    );
}

#[tokio::test]
async fn given_a_refusal_over_the_wire_without_a_message_when_run_then_the_error_has_no_detail() {
    let answer = br#"{"error":{"code":"nope"}}"#;
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(move |_| http("401 Unauthorized", &[], answer)).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    assert_eq!(
        failure_of(&spec, &user_request()).await,
        ClientError::Authentication { detail: None }
    );
}
