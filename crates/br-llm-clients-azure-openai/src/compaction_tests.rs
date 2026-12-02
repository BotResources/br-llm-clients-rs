use br_llm_clients_core::{CacheRequirement, Client, ClientError};
use serde_json::json;

use crate::test_support::{build, chat, responses, settings};
use crate::test_wire::{
    Capture, IgnoreSink, framed, hello, lookup_tool, native_request, with_compaction_entry,
};
use crate::{
    AzureOpenAiApi, Capabilities, CapabilitiesSpec, PROVIDER_NAME, ResponsesOptions,
    ToolBanParameter,
};

fn routes() -> Vec<AzureOpenAiApi> {
    vec![chat(), responses(ResponsesOptions::default())]
}

#[test]
fn given_capabilities_in_the_config_when_asked_then_they_are_given_with_compaction_false() {
    let declared = Capabilities::everything();
    assert!(declared.compaction());
    for api in routes() {
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            api,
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

#[test]
fn given_no_capabilities_in_the_config_when_asked_then_nothing_is_given() {
    let client = build(
        settings(CacheRequirement::NotRequired, None),
        chat(),
        None,
        None,
    )
    .expect("client");
    assert_eq!(client.capabilities(), Capabilities::nothing());
}

#[tokio::test]
async fn given_a_native_compaction_request_when_called_on_either_route_then_it_is_refused_and_nothing_is_sent()
 {
    for api in routes() {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            api,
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
    }
}

#[tokio::test]
async fn given_a_compaction_entry_when_called_then_the_wire_holds_its_summary_as_user_text_on_both_routes()
 {
    let expected = [
        json!({"role": "user", "content": [
            {"type": "text", "text": framed("THE SUMMARY")}, {"type": "text", "text": "new question"}]}),
        json!({"type": "message", "role": "user", "content": [
            {"type": "input_text", "text": framed("THE SUMMARY")},
            {"type": "input_text", "text": "new question"}]}),
    ];
    for (api, wanted) in routes().into_iter().zip(expected) {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            api,
            Some(&capture),
            None,
        )
        .expect("client");
        let _ = client
            .call(&with_compaction_entry("THE SUMMARY"), &mut IgnoreSink)
            .await;
        let body = capture.only_body();
        let first = body
            .get("messages")
            .or_else(|| body.get("input"))
            .and_then(|list| list.get(0))
            .cloned();
        assert_eq!(first, Some(wanted));
        assert!(!body.to_string().contains("opaque"));
    }
}

#[tokio::test]
async fn given_the_ban_and_a_tool_when_called_then_tool_choice_is_none_on_both_routes() {
    for api in routes() {
        let capture = Capture::start();
        let client = build(
            settings(CacheRequirement::NotRequired, None),
            api,
            Some(&capture),
            None,
        )
        .expect("client");
        let request = hello(vec![lookup_tool()]).with_tool_calls_forbidden();
        let _ = client.call(&request, &mut IgnoreSink).await;
        assert_eq!(capture.only_body()["tool_choice"], json!("none"));
    }
}

#[tokio::test]
async fn given_the_parameter_omitted_by_the_caller_when_the_ban_is_asked_then_no_tool_choice() {
    let mut options = ResponsesOptions::default();
    options.tool_ban_parameter = ToolBanParameter::Omitted;
    let capture = Capture::start();
    let client = build(
        settings(CacheRequirement::NotRequired, None),
        responses(options),
        Some(&capture),
        None,
    )
    .expect("client");
    let request = hello(vec![lookup_tool()]).with_tool_calls_forbidden();
    let _ = client.call(&request, &mut IgnoreSink).await;
    assert!(capture.only_body().get("tool_choice").is_none());
}

#[tokio::test]
async fn given_a_failed_call_and_a_refused_call_when_reported_then_the_report_names_the_provider() {
    let capture = Capture::start();
    let client = build(
        settings(CacheRequirement::NotRequired, None),
        chat(),
        Some(&capture),
        Some(Capabilities::new(CapabilitiesSpec::everything()).expect("caps")),
    )
    .expect("client");
    let failed = client.call(&hello(vec![]), &mut IgnoreSink).await;
    assert!(failed.result().is_err());
    assert_eq!(failed.report().provider(), Some(PROVIDER_NAME));
    let refused = client.call(&native_request(), &mut IgnoreSink).await;
    assert_eq!(refused.report().provider(), Some("azure-openai"));
}
