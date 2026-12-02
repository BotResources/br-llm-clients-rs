use std::collections::BTreeMap;
use std::time::Duration;

use br_llm_clients_common_http::{HttpClient, HttpConfig};
use br_llm_clients_core::{
    CacheRequirement, CallOutcome, Client, ClientError, ClientRequest, ClientSettings,
    MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;
use serde_json::{Value, json};

use crate::test_server::{Received, TestServer, Wire, http};
use crate::test_wire::{
    COMPACTION_BETA, Deltas, REPLY, SIGNATURE, SIGNATURE_INVALID, SUMMARY, after_native_compaction,
    compaction_request, hello, hello_with_rules, ids,
};
use crate::{
    BedrockBuildError, BedrockClient, BedrockConfig, BedrockCredential, Endpoint, PROVIDER_NAME,
    Secret,
};

const DECLARED: &str = "eu.anthropic.claude-haiku-5-5";
const UNLISTED: &str = "eu.anthropic.claude-haiku-4-5-20251001-v1:0";

fn settings(
    model: &str,
    cache: CacheRequirement,
    sections: BTreeMap<String, Value>,
) -> ClientSettings {
    ClientSettings::new(
        ModelName::new(model).expect("model"),
        ReasoningLevel::Off,
        cache,
        MaxOutputTokens::new(64).expect("max"),
    )
    .with_cache_options(sections)
}

fn http_client() -> HttpClient {
    let long = Duration::from_secs(30);
    HttpClient::new(HttpConfig::new(long, long, long)).expect("http")
}

fn build(settings: ClientSettings, base: Endpoint) -> Result<BedrockClient, BedrockBuildError> {
    let key = Secret::new("bedrock-api-key-0123456789").expect("key");
    let config = BedrockConfig::new("eu-north-1", BedrockCredential::ApiKey(key))
        .with_base(base)
        .with_id_source(ids());
    BedrockClient::new(settings, config, http_client())
}

fn client(settings: ClientSettings, server: &TestServer) -> BedrockClient {
    build(settings, server.base()).expect("client")
}

struct Called {
    outcome: CallOutcome,
    received: Vec<Received>,
}

async fn call(
    settings: ClientSettings,
    request: &ClientRequest,
    reply: impl Fn(usize) -> Wire + Send + Sync + 'static,
) -> Called {
    let server = TestServer::start(reply).await;
    let client = client(settings, &server);
    let outcome = client.call(request, &mut Deltas).await;
    Called {
        outcome,
        received: server.requests(),
    }
}

fn stream() -> Wire {
    http("200 OK", "text/event-stream", REPLY)
}

fn refused() -> Wire {
    http("400 Bad Request", "application/json", SIGNATURE_INVALID)
}

fn plain(model: &str) -> ClientSettings {
    settings(model, CacheRequirement::NotRequired, BTreeMap::new())
}

fn betas(received: &Received) -> Vec<&str> {
    received.header_values("anthropic-beta")
}

fn first_block(body: &Value) -> &Value {
    &body["messages"][0]["content"][0]
}

#[tokio::test]
async fn given_a_history_with_a_native_block_of_this_provider_when_called_then_the_block_and_the_beta_header_are_sent()
 {
    let called = call(
        plain(DECLARED),
        &after_native_compaction(PROVIDER_NAME),
        |_| stream(),
    )
    .await;
    assert!(called.outcome.result().is_ok());
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    assert_eq!(betas(sent), vec![COMPACTION_BETA]);
    let body = sent.json();
    assert_eq!(
        *first_block(&body),
        json!({"type": "compaction", "content": SUMMARY, "signature": SIGNATURE})
    );
    assert_eq!(body["messages"][0]["role"], "assistant");
}

#[tokio::test]
async fn given_a_native_block_of_another_platform_when_called_then_the_summary_is_sent_as_text_without_the_beta_header()
 {
    let called = call(
        plain(DECLARED),
        &after_native_compaction("anthropic"),
        |_| stream(),
    )
    .await;
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    assert!(betas(sent).is_empty());
    assert_eq!(first_block(&sent.json())["type"], "text");
}

#[tokio::test]
async fn given_a_model_that_does_not_declare_compaction_when_called_with_a_native_block_then_the_summary_is_sent_as_text()
 {
    let called = call(
        plain(UNLISTED),
        &after_native_compaction(PROVIDER_NAME),
        |_| stream(),
    )
    .await;
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    assert!(betas(sent).is_empty());
    assert_eq!(first_block(&sent.json())["type"], "text");
}

#[tokio::test]
async fn given_the_native_block_is_refused_when_called_then_it_is_sent_once_more_as_text_and_the_caller_sees_the_answer()
 {
    let called = call(
        plain(DECLARED),
        &after_native_compaction(PROVIDER_NAME),
        |index| {
            if index == 0 { refused() } else { stream() }
        },
    )
    .await;
    assert!(
        called.outcome.result().is_ok(),
        "{:?}",
        called.outcome.result()
    );
    let [first, second] = called.received.as_slice() else {
        panic!("expected two requests, got {}", called.received.len());
    };
    assert_eq!(first_block(&first.json())["type"], "compaction");
    assert!(betas(second).is_empty());
    let resent = second.json();
    assert_eq!(first_block(&resent)["type"], "text");
    assert!(!resent.to_string().contains(SIGNATURE));
}

#[tokio::test]
async fn given_the_text_form_is_refused_too_when_called_then_the_second_refusal_is_returned_and_nothing_more_is_sent()
 {
    let called = call(
        plain(DECLARED),
        &after_native_compaction(PROVIDER_NAME),
        |_| refused(),
    )
    .await;
    assert_eq!(called.received.len(), 2);
    assert!(matches!(
        called.outcome.result(),
        Err(ClientError::ProviderRejected { .. })
    ));
}

#[tokio::test]
async fn given_a_compaction_request_when_called_then_it_carries_the_member_and_the_beta_header_and_is_not_resent()
 {
    let called = call(plain(DECLARED), &compaction_request(), |_| refused()).await;
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    assert_eq!(betas(sent), vec![COMPACTION_BETA]);
    assert_eq!(
        sent.json()["compaction"],
        json!({"type": "summarize", "instructions": "Keep the entity names."})
    );
}

#[tokio::test]
async fn given_a_model_that_does_not_declare_compaction_when_a_compaction_is_asked_then_it_is_refused_and_nothing_is_sent()
 {
    let called = call(plain(UNLISTED), &compaction_request(), |_| stream()).await;
    assert!(called.received.is_empty());
    assert!(matches!(
        called.outcome.result(),
        Err(ClientError::CompactionNotSupported)
    ));
}

#[tokio::test]
async fn given_a_success_or_a_failure_when_called_then_the_report_names_this_provider() {
    let ok = call(plain(DECLARED), &hello(), |_| stream()).await;
    assert_eq!(ok.outcome.report().provider(), Some(PROVIDER_NAME));
    let failed = call(plain(DECLARED), &hello(), |_| refused()).await;
    assert!(failed.outcome.result().is_err());
    assert_eq!(failed.outcome.report().provider(), Some(PROVIDER_NAME));
}

#[tokio::test]
async fn given_a_settings_section_of_one_hour_and_a_config_of_five_minutes_when_called_then_the_body_asks_one_hour()
 {
    let sections = BTreeMap::from([(PROVIDER_NAME.to_owned(), json!({"messages": {"ttl": "1h"}}))]);
    let settings = settings(DECLARED, CacheRequirement::Required, sections);
    let called = call(settings, &hello(), |_| stream()).await;
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    assert_eq!(
        sent.json()["cache_control"],
        json!({"type": "ephemeral", "ttl": "1h"})
    );
}

#[tokio::test]
async fn given_no_section_when_called_then_the_body_asks_the_ttl_of_the_config() {
    let sections = BTreeMap::from([("anthropic".to_owned(), json!({"messages": {"ttl": "1h"}}))]);
    let settings = settings(DECLARED, CacheRequirement::Required, sections);
    let called = call(settings, &hello(), |_| stream()).await;
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    assert_eq!(sent.json()["cache_control"], json!({"type": "ephemeral"}));
}

#[test]
fn given_an_invalid_section_when_the_client_is_built_then_it_is_refused_with_invalid_cache_options()
{
    let sections = BTreeMap::from([(PROVIDER_NAME.to_owned(), json!({"messages": 3}))]);
    let settings = settings(DECLARED, CacheRequirement::NotRequired, sections);
    match build(
        settings,
        Endpoint::plain_http("http://127.0.0.1:9/").expect("base"),
    ) {
        Err(BedrockBuildError::InvalidCacheOptions { reason }) => {
            assert!(reason.contains("`messages`"), "{reason}");
        }
        other => panic!("expected InvalidCacheOptions, got {other:?}"),
    }
}

#[tokio::test]
async fn given_sigv4_credentials_and_a_native_block_when_called_then_the_beta_header_is_signed() {
    let server = TestServer::start(|_| stream()).await;
    let credentials = crate::AwsCredentials::new(
        "AKIDEXAMPLE",
        Secret::new("wJalrXUtnFEMI-K7MDENG-bPxRfiCYEXAMPLEKEY").expect("secret"),
    )
    .expect("credentials");
    let source = std::sync::Arc::new(crate::StaticCredentials::new(credentials));
    let config = BedrockConfig::new("eu-north-1", BedrockCredential::Sigv4(source))
        .with_base(server.base())
        .with_id_source(ids());
    let client = BedrockClient::new(plain(DECLARED), config, http_client()).expect("a client");
    let outcome = client
        .call(&after_native_compaction(PROVIDER_NAME), &mut Deltas)
        .await;
    assert!(outcome.result().is_ok(), "{:?}", outcome.result());
    let received = server.requests();
    let [sent] = received.as_slice() else {
        panic!("expected one request, got {}", received.len());
    };
    assert_eq!(betas(sent), vec![COMPACTION_BETA]);
    let authorization = sent.header_values("authorization").join(" ");
    let signed = authorization
        .split("SignedHeaders=")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .expect("a SignedHeaders list");
    assert!(
        signed.split(';').any(|name| name == "anthropic-beta"),
        "{signed}"
    );
}

#[tokio::test]
async fn given_tools_and_a_system_prompt_when_called_then_the_sent_body_opens_on_them_and_closes_on_the_messages()
 {
    let required = settings(DECLARED, CacheRequirement::Required, BTreeMap::new());
    let called = call(required, &hello_with_rules(), |_| stream()).await;
    let [sent] = called.received.as_slice() else {
        panic!("expected one request, got {}", called.received.len());
    };
    let text = std::str::from_utf8(&sent.body).expect("a UTF-8 body");
    assert!(text.starts_with("{\"tools\":[{"), "{text}");
    let system = text
        .find("}],\"system\":[{")
        .expect("the system after the tools");
    let messages = text.find(",\"messages\":[{").expect("the messages");
    assert!(system < messages, "{text}");
    assert!(text.ends_with("\"role\":\"user\"}]}"), "{text}");
    // No rewrite on this host: the model stays in the body, in its place by name before
    // `messages`, and the version goes in a header, not in the body.
    let model = text
        .find(&format!(",\"model\":\"{DECLARED}\","))
        .expect("the model in the body");
    assert!(system < model && model < messages, "{text}");
    assert!(!text.contains("\"anthropic_version\""), "{text}");
    assert_eq!(sent.header_values("anthropic-version"), vec!["2023-06-01"]);
}
