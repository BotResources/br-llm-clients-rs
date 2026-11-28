use std::time::Duration;

use br_llm_clients_common_call::{ObservedClient, RawUsageCell};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{
    CacheRequirement, Capabilities, Client, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;
use serde_json::json;

use crate::test_server::{Reply, TestServer};
use crate::test_support::{KEY, NullSink, answer_stream, client, hello};
use crate::{
    ApiFamily, ChatCompletionsOptions, Endpoint, HttpClient, LiteLlmClient, LiteLlmConfig,
    MessagesOptions, Options, PROVIDER_NAME, ReasoningTable, Secret,
};

fn family_client(family: ApiFamily) -> LiteLlmClient {
    let settings = ClientSettings::new(
        ModelName::new("test-group").expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let config = LiteLlmConfig::new(
        Endpoint::plain_http("http://proxy.local:4000/").expect("base"),
        Secret::new(KEY).expect("key"),
        family,
        Capabilities::everything(),
    );
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http");
    LiteLlmClient::new(settings, config, http).expect("client")
}

#[test]
fn given_each_family_when_built_then_the_endpoint_is_the_proxy_root_with_the_dialect_of_the_family()
{
    let families = [
        (
            ApiFamily::ChatCompletions(
                ChatCompletionsOptions::new(ReasoningTable::openai_effort()),
            ),
            "openai-chat-completions",
        ),
        (ApiFamily::Responses(Options::default()), "openai-responses"),
        (
            ApiFamily::Messages(MessagesOptions::new()),
            "anthropic-messages",
        ),
    ];
    for (family, dialect) in families {
        let client = family_client(family);
        let endpoint = client.endpoint();
        assert_eq!(endpoint.provider(), "litellm");
        assert_eq!(endpoint.dialect(), dialect);
        assert_eq!(endpoint.base_url(), "http://proxy.local:4000/");
        assert_eq!(endpoint.region(), None);
    }
}

#[test]
fn given_a_client_when_debugged_then_its_text_is_unchanged() {
    let client = family_client(ApiFamily::Messages(MessagesOptions::new()));
    assert_eq!(
        format!("{client:?}"),
        "LiteLlmClient { endpoint: http://proxy.local:4000/v1/messages, family: \"Messages\", key_placement: \"AuthorizationBearer\", extra_headers: 0, .. }"
    );
}

fn ok_reply() -> Reply {
    Reply {
        status: "200 OK",
        headers: vec![("content-type", "text/event-stream")],
        body: answer_stream(),
    }
}

#[tokio::test]
async fn given_an_observed_call_when_it_ends_then_the_cell_holds_the_usage_chunk_and_the_outcome_is_that_of_call()
 {
    let observed_server = TestServer::start(ok_reply()).await;
    let plain_server = TestServer::start(ok_reply()).await;
    let observed_client = client(observed_server.base(), Vec::new());
    let plain_client = client(plain_server.base(), Vec::new());
    let cell = RawUsageCell::new();
    let observed = observed_client
        .call_observed(&hello(), &mut NullSink, &cell)
        .await;
    let plain = Client::call(&plain_client, &hello(), &mut NullSink).await;
    assert_eq!(
        cell.get(),
        json!({"prompt_tokens": 1, "completion_tokens": 2})
            .as_object()
            .cloned()
    );
    assert_eq!(
        observed.result().map(|response| response.blocks().len()),
        plain.result().map(|response| response.blocks().len())
    );
    assert_eq!(observed.report().usage(), plain.report().usage());
    assert_eq!(
        observed_server.values_per_request("authorization"),
        plain_server.values_per_request("authorization")
    );
    assert_eq!(
        observed_server.values_per_request("content-length"),
        plain_server.values_per_request("content-length")
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_litellm() {
    assert_eq!(PROVIDER_NAME, "litellm");
}
