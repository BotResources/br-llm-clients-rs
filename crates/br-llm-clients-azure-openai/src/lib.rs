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

mod api;
mod base;
mod build_error;
mod cache_section;
mod client;
mod config;
mod dialect;
mod hooks;
mod refine;
mod route;
mod validate;
mod version;

pub const PROVIDER_NAME: &str = "azure-openai";

pub use api::AzureOpenAiApi;
pub use br_llm_clients_api_openai_chat_completions::{
    ChatCompletionsOptions, Map, MaxTokensField, ReasoningEffort, ReasoningRule, ReasoningTable,
    ToolOnlyContent, Value,
};
pub use br_llm_clients_api_openai_responses::{
    Options as ResponsesOptions, OptionsError as ResponsesOptionsError, PromptCacheMode,
    ReasoningParameter, ReasoningSummary, ServiceTier, ToolBanParameter,
};
pub use br_llm_clients_core::{
    Accepted, Capabilities, CapabilitiesError, CapabilitiesSpec, IdSource,
};
pub use build_error::AzureOpenAiBuildError;
pub use client::AzureOpenAiClient;
pub use config::AzureOpenAiConfig;
pub use version::AzureOpenAiVersion;

#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod compaction_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod error_detail_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod test_wire;
