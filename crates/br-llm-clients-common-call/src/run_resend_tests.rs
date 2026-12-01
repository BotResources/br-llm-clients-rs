use std::sync::Arc;
use std::sync::atomic::Ordering;

use br_llm_clients_core::ClientError;

use crate::encoded_request::EncodedRequest;
use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{run_call, spec_for, user_request};
use crate::test_server::{TestServer, Wire, http};
use crate::test_stream::body;

const REFUSAL: &[u8] = br#"{"error":{"code":"native_form_refused"}}"#;

fn reply_body() -> Vec<u8> {
    body(&[&["start a text", "text a hello", "end a", "stop finished"]])
}

fn refused(index: usize) -> Wire {
    http(
        "400 Bad Request",
        &[("x-request-id", &format!("req-{index}"))],
        REFUSAL,
    )
}

fn refused_then_answered(index: usize) -> Wire {
    if index == 0 {
        return refused(index);
    }
    http(
        "200 OK",
        &[
            ("content-type", "text/event-stream"),
            ("x-request-id", "req-second"),
        ],
        &reply_body(),
    )
}

fn resending() -> Arc<ScriptedDialect> {
    Arc::new(ScriptedDialect {
        after_refusal: Box::new(|_| Some(Ok(EncodedRequest::new(b"{\"text_form\":1}".to_vec())))),
        ..ScriptedDialect::default()
    })
}

fn rejected(index: usize) -> ClientError {
    let _ = index;
    ClientError::ProviderRejected {
        status: Some(400),
        code: Some("native_form_refused".to_owned()),
        body: String::from_utf8_lossy(REFUSAL).into_owned(),
    }
}

#[tokio::test]
async fn given_a_dialect_that_resends_after_a_refusal_when_the_second_request_is_answered_then_the_outcome_is_the_reply()
 {
    let dialect = resending();
    let server = TestServer::start(refused_then_answered).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    let outcome = run_call(&spec, &user_request()).await;
    let requests = server.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].body, b"{\"ask\":1}");
    assert_eq!(requests[1].body, b"{\"text_form\":1}");
    assert!(outcome.result().is_ok(), "{:?}", outcome.result());
    assert_eq!(outcome.report().request_id(), Some("req-second"));
    assert_eq!(dialect.after_refusal_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn given_a_dialect_that_resends_when_the_second_request_is_refused_too_then_the_hook_is_asked_once_and_the_second_refusal_is_returned()
 {
    let dialect = resending();
    let server = TestServer::start(refused).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    let outcome = run_call(&spec, &user_request()).await;
    assert_eq!(server.count(), 2);
    assert_eq!(dialect.after_refusal_calls.load(Ordering::SeqCst), 1);
    assert_eq!(outcome.result().err(), Some(&rejected(1)));
    assert_eq!(outcome.report().request_id(), Some("req-1"));
}

#[tokio::test]
async fn given_the_default_hook_when_a_request_is_refused_then_one_request_is_sent_and_the_refusal_is_returned()
 {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(refused_then_answered).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    let outcome = run_call(&spec, &user_request()).await;
    assert_eq!(server.count(), 1);
    assert_eq!(outcome.result().err(), Some(&rejected(0)));
    assert_eq!(outcome.report().request_id(), Some("req-0"));
}

#[tokio::test]
async fn given_a_dialect_that_answers_a_refusal_with_an_error_when_run_then_that_error_is_the_failure_and_nothing_is_resent()
 {
    let dialect = Arc::new(ScriptedDialect {
        after_refusal: Box::new(|_| Some(Err(ClientError::CompactionNotSupported))),
        ..ScriptedDialect::default()
    });
    let server = TestServer::start(refused_then_answered).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    let outcome = run_call(&spec, &user_request()).await;
    assert_eq!(server.count(), 1);
    assert_eq!(
        outcome.result().err(),
        Some(&ClientError::CompactionNotSupported)
    );
}

#[tokio::test]
async fn given_a_refusal_when_the_hook_is_asked_then_it_gets_the_info_before_the_dialect_refines_it()
 {
    let dialect = resending();
    let server = TestServer::start(refused_then_answered).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    run_call(&spec, &user_request()).await;
    assert!(dialect.seen_infos().is_empty());
}

#[tokio::test]
async fn given_a_reply_at_once_when_run_then_the_hook_is_not_asked() {
    let dialect = resending();
    let server = TestServer::start(|_| refused_then_answered(1)).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    assert!(run_call(&spec, &user_request()).await.result().is_ok());
    assert_eq!(server.count(), 1);
    assert_eq!(dialect.after_refusal_calls.load(Ordering::SeqCst), 0);
}
