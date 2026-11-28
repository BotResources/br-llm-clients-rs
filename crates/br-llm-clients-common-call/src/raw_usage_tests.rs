use std::sync::Arc;
use std::time::Duration;

use br_llm_clients_common_http::Secret;
use br_llm_clients_core::{CallOutcome, ClientError, ClientRequest};
use serde_json::{Map, Value, json};

use crate::call_spec::CallSpec;
use crate::raw_usage_cell::RawUsageCell;
use crate::run::{run, run_observed};
use crate::secret_log::SecretLog;
use crate::test_decoder::EndScript;
use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{spec_for, user_request};
use crate::test_server::{TestServer, http, streamed};
use crate::test_sink::RecordingSink;
use crate::test_stream::{body, dialect_ending, kinds};

const LISTED: &str = "LISTED-5678";
const LOGGED: &str = "LOGGED-1234";

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

fn raw_line(value: &Value) -> String {
    format!("raw {value}")
}

fn first() -> Value {
    json!({"input_tokens": 10, "cache_creation": {"ephemeral_1h_input_tokens": 7211}})
}

fn second() -> Value {
    json!({"input_tokens": 10, "output_tokens": 4, "service_tier": "standard"})
}

fn stream_with(raws: &[Value]) -> Vec<u8> {
    let lines: Vec<String> = raws.iter().map(raw_line).collect();
    let mut frame: Vec<&str> = vec!["start a text", "text a hi"];
    frame.extend(lines.iter().take(1).map(String::as_str));
    frame.extend(["end a", "usage 10 4"]);
    frame.extend(lines.iter().skip(1).map(String::as_str));
    frame.push("stop finished");
    body(&[&frame])
}

fn spec(dialect: &Arc<ScriptedDialect>, server: &TestServer) -> CallSpec {
    spec_for(dialect, server.endpoint("/v1/test"))
}

async fn observed(
    dialect: &Arc<ScriptedDialect>,
    bytes: Vec<u8>,
    cell: &RawUsageCell,
) -> (CallOutcome, RecordingSink) {
    let server = TestServer::start(move |_| http("200 OK", &[], &bytes)).await;
    let spec = spec(dialect, &server);
    let mut sink = RecordingSink::default();
    let outcome = run_observed(&spec, &user_request(), &mut sink, cell).await;
    (outcome, sink)
}

async fn plain(dialect: &Arc<ScriptedDialect>, bytes: Vec<u8>) -> (CallOutcome, RecordingSink) {
    let server = TestServer::start(move |_| http("200 OK", &[], &bytes)).await;
    let spec = spec(dialect, &server);
    let mut sink = RecordingSink::default();
    let outcome = run(&spec, &user_request(), &mut sink).await;
    (outcome, sink)
}

fn same_outcome(left: &CallOutcome, right: &CallOutcome) {
    assert_eq!(left.result(), right.result());
    assert_eq!(left.report().usage(), right.report().usage());
    assert_eq!(left.report().model(), right.report().model());
    assert_eq!(left.report().request_id(), right.report().request_id());
}

fn new_dialect() -> Arc<ScriptedDialect> {
    dialect_ending(EndScript::Events(Vec::new()))
}

#[tokio::test]
async fn given_two_raw_usages_when_observed_then_the_cell_holds_the_second_and_nothing_else_changes()
 {
    let cell = RawUsageCell::new();
    let (with_raw, with_sink) =
        observed(&new_dialect(), stream_with(&[first(), second()]), &cell).await;
    let (without, without_sink) = plain(&new_dialect(), stream_with(&[])).await;
    assert_eq!(cell.get(), Some(object(second())));
    assert!(with_raw.result().is_ok());
    same_outcome(&with_raw, &without);
    assert_eq!(kinds(&with_sink.deltas), kinds(&without_sink.deltas));
    assert_eq!(with_sink.deltas, without_sink.deltas);
}

#[tokio::test]
async fn given_the_same_stream_when_run_and_run_observed_then_outcomes_and_deltas_are_equal() {
    let bytes = stream_with(&[first(), second()]);
    let (observed_outcome, observed_sink) =
        observed(&new_dialect(), bytes.clone(), &RawUsageCell::new()).await;
    let (plain_outcome, plain_sink) = plain(&new_dialect(), bytes).await;
    same_outcome(&observed_outcome, &plain_outcome);
    assert_eq!(observed_sink.deltas, plain_sink.deltas);
}

#[tokio::test]
async fn given_a_raw_usage_only_when_the_stream_has_no_other_event_then_it_does_not_start_the_reply()
 {
    let cell = RawUsageCell::new();
    let line = raw_line(&first());
    let (outcome, sink) = observed(
        &new_dialect(),
        body(&[&[line.as_str(), "stop finished"]]),
        &cell,
    )
    .await;
    let (reference, reference_sink) = plain(&new_dialect(), body(&[&["stop finished"]])).await;
    same_outcome(&outcome, &reference);
    assert_eq!(sink.deltas, reference_sink.deltas);
    assert_eq!(cell.get(), Some(object(first())));
}

#[tokio::test]
async fn given_a_raw_usage_after_stop_when_observed_then_it_is_kept() {
    let cell = RawUsageCell::new();
    let line = raw_line(&second());
    let (outcome, _) = observed(
        &new_dialect(),
        body(&[&["start a text", "text a hi", "end a", "stop finished", &line]]),
        &cell,
    )
    .await;
    assert!(outcome.result().is_ok());
    assert_eq!(cell.get(), Some(object(second())));
}

#[tokio::test]
async fn given_an_error_event_after_a_raw_usage_when_observed_then_the_cell_keeps_it_and_the_report_keeps_the_usage()
 {
    let cell = RawUsageCell::new();
    let line = raw_line(&first());
    let (outcome, _) = observed(
        &new_dialect(),
        body(&[&[
            "start a text",
            "text a hi",
            "usage 12 3",
            &line,
            "error 529 overloaded_error - busy",
        ]]),
        &cell,
    )
    .await;
    assert!(outcome.result().is_err());
    assert_eq!(cell.get(), Some(object(first())));
    let usage = outcome.report().usage().expect("usage");
    assert_eq!(
        (usage.input_tokens(), usage.output_tokens()),
        (Some(12), Some(3))
    );
}

#[tokio::test]
async fn given_a_refusal_429_when_observed_then_the_cell_stays_empty() {
    let cell = RawUsageCell::new();
    let server = TestServer::start(|_| {
        http(
            "429 Too Many Requests",
            &[],
            br#"{"code":"rate_limit","input_tokens":3}"#,
        )
    })
    .await;
    let spec = spec(&new_dialect(), &server);
    let outcome = run_observed(&spec, &user_request(), &mut RecordingSink::default(), &cell).await;
    assert!(matches!(
        outcome.result(),
        Err(ClientError::RateLimited { .. })
    ));
    assert_eq!(cell.get(), None);
}

#[tokio::test]
async fn given_a_call_dropped_after_its_first_raw_usage_when_timed_out_then_the_cell_keeps_it() {
    let line = raw_line(&first());
    let first_frame = body(&[&["start a text", "text a hi", line.as_str()]]);
    let server = TestServer::start(move |_| {
        streamed(
            "200 OK",
            &[],
            &first_frame,
            vec![(Box::pin(std::future::pending()), b"x".to_vec())],
        )
    })
    .await;
    let dialect = new_dialect();
    let spec = spec(&dialect, &server);
    let cell = RawUsageCell::new();
    let request: ClientRequest = user_request();
    let mut sink = RecordingSink::default();
    let call = run_observed(&spec, &request, &mut sink, &cell);
    let ended = tokio::time::timeout(Duration::from_millis(500), call).await;
    assert!(ended.is_err(), "the call must still be running");
    assert_eq!(cell.get(), Some(object(first())));
}

#[tokio::test]
async fn given_a_raw_usage_holding_a_listed_or_logged_secret_when_observed_then_it_is_not_kept() {
    for secret in [LISTED, LOGGED] {
        let log = SecretLog::new();
        log.record(&Secret::new(LOGGED).expect("secret"));
        let leaking = json!({"input_tokens": 1, "note": format!("key {secret}")});
        let bytes = stream_with(&[first(), leaking]);
        let server = TestServer::start(move |_| http("200 OK", &[], &bytes)).await;
        let spec = spec(&new_dialect(), &server)
            .with_secrets(vec![Secret::new(LISTED).expect("secret")])
            .with_secret_log(log);
        let cell = RawUsageCell::new();
        let outcome =
            run_observed(&spec, &user_request(), &mut RecordingSink::default(), &cell).await;
        assert!(outcome.result().is_ok());
        assert_eq!(cell.get(), Some(object(first())), "secret {secret}");
    }
}

#[tokio::test]
async fn given_a_raw_usage_holding_an_escaped_secret_when_observed_then_it_is_not_kept() {
    let escaped = json!({"note": "LISTED\u{2d}5678"});
    let line = r#"raw {"note":"LISTED-5678"}"#;
    assert_eq!(escaped["note"], LISTED);
    let bytes = body(&[&["start a text", "text a hi", "end a", line, "stop finished"]]);
    let server = TestServer::start(move |_| http("200 OK", &[], &bytes)).await;
    let spec =
        spec(&new_dialect(), &server).with_secrets(vec![Secret::new(LISTED).expect("secret")]);
    let cell = RawUsageCell::new();
    let _ = run_observed(&spec, &user_request(), &mut RecordingSink::default(), &cell).await;
    assert_eq!(cell.get(), None);
}

#[test]
fn given_a_cell_when_cloned_then_both_share_it_and_debug_shows_no_member() {
    let cell = RawUsageCell::new();
    let clone = cell.clone();
    assert_eq!(format!("{cell:?}"), "RawUsageCell { holds: false }");
    clone.set(object(json!({"secret_like": "abc"})));
    assert_eq!(cell.get(), Some(object(json!({"secret_like": "abc"}))));
    assert_eq!(format!("{cell:?}"), "RawUsageCell { holds: true }");
    assert_eq!(RawUsageCell::default().get(), None);
}

#[tokio::test]
async fn given_the_same_request_when_sent_by_run_and_run_observed_then_the_bytes_on_the_wire_are_equal()
 {
    let bytes = stream_with(&[first(), second()]);
    let server = TestServer::start(move |_| http("200 OK", &[], &bytes)).await;
    let dialect = new_dialect();
    let request = user_request();
    let plain_spec = spec(&dialect, &server);
    let _ = run(&plain_spec, &request, &mut RecordingSink::default()).await;
    let observed_spec = spec(&dialect, &server);
    let _ = run_observed(
        &observed_spec,
        &request,
        &mut RecordingSink::default(),
        &RawUsageCell::new(),
    )
    .await;
    let received = server.requests();
    assert_eq!(received.len(), 2);
    assert_eq!(received[0].request_line, received[1].request_line);
    assert_eq!(received[0].headers, received[1].headers);
    assert_eq!(received[0].body, received[1].body);
}
