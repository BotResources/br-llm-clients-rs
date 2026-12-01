use std::time::Duration;

use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use serde_json::Value;

use crate::test_wire::{Capture, model};
use crate::{
    Capabilities, HttpClient, MlxVlmBuildError, MlxVlmClient, MlxVlmConfig, ReasoningTable,
};

pub(crate) fn settings(section: Option<(&str, Value)>, cache: CacheRequirement) -> ClientSettings {
    let settings = ClientSettings::new(
        model("local-model"),
        ReasoningLevel::Off,
        cache,
        MaxOutputTokens::new(64).expect("max"),
    );
    match section {
        Some((name, value)) => {
            settings.with_cache_options([(name.to_owned(), value)].into_iter().collect())
        }
        None => settings,
    }
}

pub(crate) fn build(
    settings: ClientSettings,
    capture: Option<&Capture>,
    capabilities: Capabilities,
) -> Result<MlxVlmClient, MlxVlmBuildError> {
    let base = match capture {
        Some(capture) => capture.base(),
        None => crate::Endpoint::plain_http("http://127.0.0.1:8080/").expect("base"),
    };
    let config = MlxVlmConfig::new(base, ReasoningTable::openai_effort(), capabilities);
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .expect("http");
    MlxVlmClient::new(settings, config, http)
}
