use std::sync::Arc;
use std::time::Duration;

use br_llm_clients_core::ClientError;

use crate::run_refusal_tests::{refused, secret};
use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{failure_of, spec_for, user_request};
use crate::test_server::{TestServer, http, raw};

#[tokio::test]
async fn given_a_body_over_the_cap_when_run_then_the_dialect_gets_the_first_64_kib() {
    let mut body = "a".repeat(65_536).into_bytes();
    body.extend_from_slice(b"TAIL");
    let dialect = Arc::new(ScriptedDialect::default());
    let (error, _) = refused(&dialect, "500 Bad", &[], &body).await;
    assert_eq!(dialect.seen_bodies(), vec!["a".repeat(65_536)]);
    let ClientError::ProviderFailed { body, .. } = error else {
        panic!("not failed");
    };
    assert_eq!(body, "a".repeat(65_536));
}

#[tokio::test]
async fn given_a_body_far_over_the_cap_when_run_then_the_rest_is_dropped() {
    let dialect = Arc::new(ScriptedDialect::default());
    refused(&dialect, "500 Bad", &[], &vec![b'a'; 300_000]).await;
    assert_eq!(dialect.seen_bodies()[0].len(), 65_536);
}

#[tokio::test]
async fn given_a_body_of_invalid_bytes_when_run_then_each_one_becomes_a_replacement_and_the_error_is_cut()
 {
    let dialect = Arc::new(ScriptedDialect::default());
    let (error, _) = refused(&dialect, "500 Bad", &[], &vec![0xFF; 65_536]).await;
    assert_eq!(dialect.seen_bodies(), vec!["\u{FFFD}".repeat(21_845)]);
    let ClientError::ProviderFailed { body, .. } = error else {
        panic!("not failed");
    };
    assert_eq!(body, "\u{FFFD}".repeat(21_845));
}

#[tokio::test]
async fn given_a_replacement_that_grows_the_body_when_run_then_the_dialect_and_the_error_get_the_cap()
 {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(|_| http("500 Bad", &[], &vec![b'S'; 65_536])).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test")).with_secrets(vec![secret("S")]);
    let error = failure_of(&spec, &user_request()).await;
    let ClientError::ProviderFailed { body, .. } = error else {
        panic!("not failed");
    };
    assert_eq!(body.len(), 65_536);
    assert!(body.starts_with("[redacted][redacted]"));
    assert_eq!(dialect.seen_bodies(), vec![body.clone()]);
    assert_eq!(dialect.seen_infos()[0].text(), body);
}

fn broken_body(status: &str, headers: &str) -> Vec<u8> {
    format!("HTTP/1.1 {status}\r\n{headers}content-length: 100\r\n\r\n0123456789").into_bytes()
}

#[tokio::test]
async fn given_a_body_that_breaks_when_run_then_the_info_has_status_and_delay_but_no_code_and_no_text()
 {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(|_| raw(broken_body("429 Slow", "Retry-After: 12\r\n"))).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    let error = failure_of(&spec, &user_request()).await;
    assert_eq!(
        error,
        ClientError::RateLimited {
            retry_after: Some(Duration::from_secs(12)),
            detail: None
        }
    );
    assert!(dialect.seen_bodies().is_empty());
    let info = &dialect.seen_infos()[0];
    assert_eq!(info.status(), Some(429));
    assert_eq!(info.retry_after(), Some(Duration::from_secs(12)));
    assert_eq!((info.code(), info.text()), (None, ""));
}

#[tokio::test]
async fn given_a_body_that_breaks_on_a_plain_failure_when_run_then_the_error_has_an_empty_text() {
    let dialect = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(|_| raw(broken_body("500 Bad", ""))).await;
    let spec = spec_for(&dialect, server.endpoint("/v1/test"));
    let error = failure_of(&spec, &user_request()).await;
    assert_eq!(
        error,
        ClientError::ProviderFailed {
            status: Some(500),
            code: None,
            body: String::new()
        }
    );
}
