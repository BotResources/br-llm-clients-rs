use br_llm_clients_core::{CacheRequirement, Client, ClientError};
use serde_json::json;

use crate::test_support::{build, chat, settings};
use crate::test_wire::{
    Capture, IgnoreSink, hello, lookup_tool, native_request, with_compaction_entry,
};
use crate::{
    ApiFamily, Capabilities, MessagesOptions, MessagesToolBanParameter, Options, PROVIDER_NAME,
    ResponsesToolBanParameter,
};

fn families() -> Vec<ApiFamily> {
    vec![
        chat(),
        ApiFamily::Responses(Options::default()),
        ApiFamily::Messages(MessagesOptions::default()),
    ]
}

#[test]
fn given_capabilities_in_the_config_when_asked_then_they_are_given_with_compaction_false_for_each_family()
 {
    let declared = Capabilities::everything();
    assert!(declared.compaction());
    for family in families() {
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            family,
            None,
            Some(declared.clone()),
        )
        .expect("client");
        let given = client.capabilities();
        assert!(!given.compaction());
        let mut expected = declared.spec().clone();
        expected.compaction = false;
        assert_eq!(given.spec(), &expected);
    }
}

#[tokio::test]
async fn given_a_native_compaction_request_when_called_then_it_is_refused_and_nothing_is_sent() {
    for family in families() {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            family,
            Some(&capture),
            Some(Capabilities::everything()),
        )
        .expect("client");
        let outcome = client.call(&native_request(), &mut IgnoreSink).await;
        assert_eq!(
            outcome.result().unwrap_err(),
            &ClientError::CompactionNotSupported
        );
        assert!(capture.bodies().is_empty());
        assert_eq!(outcome.report().provider(), Some(PROVIDER_NAME));
    }
}

#[tokio::test]
async fn given_a_compaction_entry_when_called_then_the_summary_goes_out_as_text_on_every_family() {
    for family in families() {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            family,
            Some(&capture),
            None,
        )
        .expect("client");
        let _ = client
            .call(&with_compaction_entry("THE SUMMARY"), &mut IgnoreSink)
            .await;
        let body = capture.only_body().to_string();
        assert!(body.contains("THE SUMMARY"));
        assert!(!body.contains("opaque"));
    }
}

#[tokio::test]
async fn given_the_ban_and_a_tool_when_called_then_tool_choice_is_none_on_every_family() {
    for family in families() {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            family,
            Some(&capture),
            None,
        )
        .expect("client");
        let request = hello(vec![lookup_tool()]).with_tool_calls_forbidden();
        let _ = client.call(&request, &mut IgnoreSink).await;
        let choice = capture.only_body()["tool_choice"].clone();
        assert!(
            choice == json!("none") || choice == json!({"type": "none"}),
            "{choice}"
        );
    }
}

#[tokio::test]
async fn given_the_parameter_omitted_when_the_ban_is_asked_then_no_tool_choice_on_every_family() {
    let mut responses = Options::default();
    responses.tool_ban_parameter = ResponsesToolBanParameter::Omitted;
    let omitted = [
        ApiFamily::Responses(responses),
        ApiFamily::Messages(
            MessagesOptions::default().with_tool_ban_parameter(MessagesToolBanParameter::Omitted),
        ),
    ];
    for family in omitted {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            family,
            Some(&capture),
            None,
        )
        .expect("client");
        let request = hello(vec![lookup_tool()]).with_tool_calls_forbidden();
        let _ = client.call(&request, &mut IgnoreSink).await;
        assert!(capture.only_body().get("tool_choice").is_none());
    }
}

#[tokio::test]
async fn given_a_failed_call_when_reported_then_the_report_names_the_provider() {
    let capture = Capture::start();
    let client = build(
        settings(CacheRequirement::NotRequired, None),
        chat(),
        Some(&capture),
        None,
    )
    .expect("client");
    let failed = client.call(&hello(vec![]), &mut IgnoreSink).await;
    assert!(failed.result().is_err());
    assert_eq!(failed.report().provider(), Some(PROVIDER_NAME));
}
