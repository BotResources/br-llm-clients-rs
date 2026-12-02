use br_llm_clients_core::{CacheRequirement, Client, ClientError};
use serde_json::json;

use crate::test_support::{build, settings};
use crate::test_wire::{
    Capture, IgnoreSink, framed, hello, lookup_tool, native_request, with_compaction_entry,
};
use crate::{Capabilities, PROVIDER_NAME};

fn client(capture: Option<&Capture>, capabilities: Capabilities) -> crate::MlxVlmClient {
    build(
        settings(None, CacheRequirement::NotRequired),
        capture,
        capabilities,
    )
    .expect("client")
}

#[test]
fn given_operator_capabilities_with_compaction_when_asked_then_compaction_is_false_and_the_rest_is_kept()
 {
    let declared = Capabilities::everything();
    assert!(declared.compaction());
    let given = client(None, declared.clone()).capabilities();
    assert!(!given.compaction());
    let mut expected = declared.spec().clone();
    expected.compaction = false;
    assert_eq!(given.spec(), &expected);
}

#[tokio::test]
async fn given_a_native_compaction_request_when_called_then_it_is_refused_and_nothing_is_sent() {
    let capture = Capture::start();
    let outcome = client(Some(&capture), Capabilities::everything())
        .call(&native_request(), &mut IgnoreSink)
        .await;
    assert_eq!(
        outcome.result().unwrap_err(),
        &ClientError::CompactionNotSupported
    );
    assert!(capture.bodies().is_empty());
}

#[tokio::test]
async fn given_a_compaction_entry_when_called_then_the_wire_holds_its_summary_as_user_text() {
    let capture = Capture::start();
    let _ = client(Some(&capture), Capabilities::everything())
        .call(&with_compaction_entry("THE SUMMARY"), &mut IgnoreSink)
        .await;
    let body = capture.only_body();
    assert_eq!(
        body["messages"][0],
        json!({"role": "user", "content": [
            {"type": "text", "text": framed("THE SUMMARY")},
            {"type": "text", "text": "new question"}
        ]})
    );
    assert!(!body.to_string().contains("opaque"));
}

#[tokio::test]
async fn given_the_ban_and_a_tool_when_called_then_the_wire_holds_tool_choice_none() {
    let capture = Capture::start();
    let request = hello(vec![lookup_tool()]).with_tool_calls_forbidden();
    let _ = client(Some(&capture), Capabilities::everything())
        .call(&request, &mut IgnoreSink)
        .await;
    let body = capture.only_body();
    assert_eq!(body["tool_choice"], json!("none"));
    assert!(body["tools"].is_array());
}

#[tokio::test]
async fn given_no_ban_when_called_then_no_tool_choice() {
    let capture = Capture::start();
    let _ = client(Some(&capture), Capabilities::everything())
        .call(&hello(vec![lookup_tool()]), &mut IgnoreSink)
        .await;
    assert!(capture.only_body().get("tool_choice").is_none());
}

#[tokio::test]
async fn given_a_failed_call_and_a_refused_call_when_reported_then_the_report_names_the_provider() {
    let capture = Capture::start();
    let client = client(Some(&capture), Capabilities::everything());
    let failed = client.call(&hello(vec![]), &mut IgnoreSink).await;
    assert!(failed.result().is_err());
    assert_eq!(failed.report().provider(), Some(PROVIDER_NAME));
    let refused = client.call(&native_request(), &mut IgnoreSink).await;
    assert_eq!(refused.report().provider(), Some("mlx-vlm"));
}
