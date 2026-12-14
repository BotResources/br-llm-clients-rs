#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

mod build_error;
mod cache_section;
mod check_key;
mod client;
mod config;
mod extra_headers;
mod hooks;
mod options;
mod refine;
mod route;

pub const PROVIDER_NAME: &str = "mlx-vlm";

pub use br_llm_clients_api_openai_chat_completions::{
    ReasoningEffort, ReasoningRule, ReasoningTable,
};
pub use br_llm_clients_common_http::{Endpoint, HttpClient, Secret};
pub use br_llm_clients_core::{
    Accepted, Capabilities, CapabilitiesError, CapabilitiesSpec, DefaultIdSource, IdSource,
    ReasoningLevel,
};
pub use build_error::MlxVlmBuildError;
pub use client::MlxVlmClient;
pub use config::MlxVlmConfig;
pub use serde_json::{Map, Value};

#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod compaction_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod error_detail_tests;
#[cfg(test)]
mod error_wire_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod test_wire;
