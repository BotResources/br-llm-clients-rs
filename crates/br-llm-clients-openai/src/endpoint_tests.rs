use std::time::Duration;

use br_llm_clients_common_call::{Endpoint, HttpClient, ObservedClient, Secret};
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;

use crate::{ModelProfile, OpenAiClient, OpenAiConfig, PROVIDER_NAME};

fn client(base: Option<&str>) -> OpenAiClient {
    let settings = ClientSettings::new(
        ModelName::new("gpt-4.1-mini").expect("model"),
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
    if let Some(base) = base {
        config = config.with_base(Endpoint::https(base).expect("base"));
    }
    OpenAiClient::new(settings, config, http).expect("client")
}

#[test]
fn given_no_base_when_built_then_the_endpoint_is_the_default_base_as_its_endpoint_writes_it() {
    let client = client(None);
    let endpoint = client.endpoint();
    let default = Endpoint::https("https://api.openai.com").expect("default");
    assert_eq!(endpoint.provider(), "openai");
    assert_eq!(endpoint.dialect(), "openai-responses");
    assert_eq!(endpoint.base_url(), default.to_string());
    assert!(endpoint.base_url().starts_with("https://api.openai.com"));
    assert_eq!(endpoint.region(), None);
}

#[test]
fn given_a_regional_base_when_built_then_the_endpoint_gives_that_base() {
    let client = client(Some("https://eu.api.openai.com/"));
    assert_eq!(client.endpoint().base_url(), "https://eu.api.openai.com/");
    assert_eq!(client.endpoint().region(), None);
}

#[test]
fn given_a_client_when_debugged_then_its_text_is_unchanged() {
    let client = client(None);
    assert_eq!(
        format!("{client:?}"),
        "OpenAiClient { model: ModelName(\"gpt-4.1-mini\"), endpoint: \"https://api.openai.com/v1/responses\", .. }"
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_openai() {
    assert_eq!(PROVIDER_NAME, "openai");
}
