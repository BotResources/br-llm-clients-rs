use std::sync::Arc;

use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{run_call, spec_for, user_request};
use crate::test_server::{TestServer, http};
use crate::test_stream::body;

fn reply(_: usize) -> crate::test_server::Wire {
    http(
        "200 OK",
        &[("content-type", "text/event-stream")],
        &body(&[&["start a text", "text a hello", "end a", "stop finished"]]),
    )
}

fn refusal(_: usize) -> crate::test_server::Wire {
    http("400 Bad Request", &[], b"{}")
}

#[tokio::test]
async fn given_a_spec_with_a_provider_name_when_a_reply_comes_then_the_report_gives_it() {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(reply).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test")).with_provider("anthropic");
    let outcome = run_call(&spec, &user_request()).await;
    assert!(outcome.result().is_ok());
    assert_eq!(outcome.report().provider(), Some("anthropic"));
}

#[tokio::test]
async fn given_a_spec_with_a_provider_name_when_the_request_is_refused_then_the_report_gives_it() {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(refusal).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test")).with_provider("aws-bedrock");
    let outcome = run_call(&spec, &user_request()).await;
    assert!(outcome.result().is_err());
    assert_eq!(outcome.report().provider(), Some("aws-bedrock"));
}

#[tokio::test]
async fn given_a_spec_without_a_provider_name_when_run_then_the_report_has_none() {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(reply).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    assert_eq!(
        run_call(&spec, &user_request()).await.report().provider(),
        None
    );
}

#[tokio::test]
async fn given_a_provider_name_set_twice_when_run_then_the_last_one_is_given() {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(refusal).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"))
        .with_provider("first")
        .with_provider("second");
    assert_eq!(
        run_call(&spec, &user_request()).await.report().provider(),
        Some("second")
    );
}
