use std::time::Duration;

use br_llm_clients_common_call::{HttpClient, Secret};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{
    CacheRequirement, Client, ClientError, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use serde_json::json;

use crate::test_wire::{
    Capture, IgnoreSink, framed, hello, lookup_tool, model, native_request, with_compaction_entry,
};
use crate::{ModelProfile, OpenAiClient, OpenAiConfig, PROVIDER_NAME};

fn client(capture: Option<&Capture>) -> OpenAiClient {
    let settings = ClientSettings::new(
        model("gpt-4.1-mini"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http");
    let mut config = OpenAiConfig::new(
        Secret::new("sk-test-0123456789").expect("key"),
        ModelProfile::gpt_4_1_mini(),
    );
    if let Some(capture) = capture {
        config = config.with_base(capture.base());
    }
    OpenAiClient::new(settings, config, http).expect("client")
}

#[test]
fn given_a_preset_when_asked_for_capabilities_then_compaction_is_false_and_the_rest_is_the_profile()
{
    let client = client(None);
    let given = client.capabilities();
    assert!(!given.compaction());
    let mut expected = ModelProfile::gpt_4_1_mini().capabilities().spec().clone();
    expected.compaction = false;
    assert_eq!(given.spec(), &expected);
}

#[tokio::test]
async fn given_a_native_compaction_request_when_called_then_it_is_refused_and_nothing_is_sent() {
    let capture = Capture::start();
    let outcome = client(Some(&capture))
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
    let _ = client(Some(&capture))
        .call(&with_compaction_entry("THE SUMMARY"), &mut IgnoreSink)
        .await;
    let body = capture.only_body();
    assert_eq!(
        body["input"][0]["content"],
        json!([
            {"type": "input_text", "text": framed("THE SUMMARY")},
            {"type": "input_text", "text": "new question"}
        ])
    );
    assert!(!body.to_string().contains("opaque"));
}

#[tokio::test]
async fn given_the_ban_and_a_tool_when_called_then_the_wire_holds_tool_choice_none_and_the_tools() {
    let capture = Capture::start();
    let request = hello(vec![lookup_tool()]).with_tool_calls_forbidden();
    let _ = client(Some(&capture)).call(&request, &mut IgnoreSink).await;
    let body = capture.only_body();
    assert_eq!(body["tool_choice"], json!("none"));
    assert_eq!(body["tools"][0]["name"], json!("lookup"));
}

#[tokio::test]
async fn given_no_ban_when_called_then_the_wire_holds_no_tool_choice() {
    let capture = Capture::start();
    let _ = client(Some(&capture))
        .call(&hello(vec![lookup_tool()]), &mut IgnoreSink)
        .await;
    assert!(capture.only_body().get("tool_choice").is_none());
}

#[tokio::test]
async fn given_a_failed_call_when_reported_then_the_report_names_the_provider() {
    let capture = Capture::start();
    let outcome = client(Some(&capture))
        .call(&hello(vec![]), &mut IgnoreSink)
        .await;
    assert!(outcome.result().is_err());
    assert_eq!(outcome.report().provider(), Some(PROVIDER_NAME));
}

#[tokio::test]
async fn given_a_refused_call_when_reported_then_the_report_names_the_provider() {
    let outcome = client(None).call(&native_request(), &mut IgnoreSink).await;
    assert_eq!(outcome.report().provider(), Some("openai"));
}
