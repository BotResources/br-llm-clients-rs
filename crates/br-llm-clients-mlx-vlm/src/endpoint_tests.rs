use std::time::Duration;

use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;

use crate::{
    Capabilities, Endpoint, HttpClient, MlxVlmClient, MlxVlmConfig, PROVIDER_NAME, ReasoningTable,
};

fn client() -> MlxVlmClient {
    let settings = ClientSettings::new(
        ModelName::new("local-model").expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let config = MlxVlmConfig::new(
        Endpoint::plain_http("http://127.0.0.1:8080/").expect("base"),
        ReasoningTable::openai_effort(),
        Capabilities::everything(),
    );
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http");
    MlxVlmClient::new(settings, config, http).expect("client")
}

#[test]
fn given_a_server_base_when_built_then_the_endpoint_is_that_base_with_the_chat_dialect_and_no_region()
 {
    let client = client();
    let endpoint = client.endpoint();
    assert_eq!(endpoint.provider(), "mlx-vlm");
    assert_eq!(endpoint.dialect(), "openai-chat-completions");
    assert_eq!(endpoint.base_url(), "http://127.0.0.1:8080/");
    assert_eq!(endpoint.region(), None);
}

#[test]
fn given_a_client_when_debugged_then_its_text_is_unchanged() {
    assert_eq!(
        format!("{:?}", client()),
        "MlxVlmClient { endpoint: http://127.0.0.1:8080/v1/chat/completions, key: \"none\", extra_headers: 0, reasoning_carry_back: true, .. }"
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_mlx_vlm() {
    assert_eq!(PROVIDER_NAME, "mlx-vlm");
}
