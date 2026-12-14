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

mod api_family;
mod build_error;
mod cache_section;
mod call_options;
mod call_outcome;
mod check_key;
mod client;
mod config;
mod error_object;
mod extra_headers;
mod hooks;
mod key_header;
mod key_placement;
mod refine;
mod route;
mod secrets;
mod session_id;

#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod compaction_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod error_detail_tests;
#[cfg(test)]
mod messages_route_tests;
#[cfg(test)]
mod route_detail_tests;
#[cfg(test)]
mod session_id_tests;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod test_server;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod test_wire;

pub const PROVIDER_NAME: &str = "litellm";

pub use api_family::ApiFamily;
pub use br_llm_clients_api_anthropic_messages::{
    MessagesOptions, ModelPlacement, OptionsError as MessagesOptionsError,
    ToolBanParameter as MessagesToolBanParameter, VersionPlacement,
};
pub use br_llm_clients_api_openai_chat_completions::{
    ChatCompletionsOptions, MaxTokensField, OptionsError as ChatCompletionsOptionsError,
    ReasoningEffort, ReasoningRule, ReasoningTable,
    ToolBanParameter as ChatCompletionsToolBanParameter, ToolOnlyContent,
};
pub use br_llm_clients_api_openai_responses::{
    Options, OptionsError as ResponsesOptionsError, PromptCacheMode, ReasoningParameter,
    ReasoningSummary, ServiceTier, ToolBanParameter as ResponsesToolBanParameter,
};
pub use br_llm_clients_common_http::{Endpoint, HttpClient, Secret};
pub use br_llm_clients_core::{
    Accepted, Capabilities, CapabilitiesError, CapabilitiesSpec, DefaultIdSource, IdSource,
    ReasoningLevel,
};
pub use build_error::LiteLlmBuildError;
pub use call_options::LiteLlmCallOptions;
pub use call_outcome::LiteLlmCallOutcome;
pub use client::LiteLlmClient;
pub use config::LiteLlmConfig;
pub use key_placement::KeyPlacement;
pub use serde_json::{Map, Value};
pub use session_id::{SessionId, SessionIdError};
