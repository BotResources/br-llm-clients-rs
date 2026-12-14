#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::panic
    )
)]

mod build_error;
mod cache;
mod capabilities;
mod client;
mod config;
mod credential;
mod hooks;
mod settings_cache;

pub const PROVIDER_NAME: &str = "anthropic";

pub use br_llm_clients_api_anthropic_messages::{CacheTtl, MessagesCacheOptions};
pub use build_error::AnthropicBuildError;
pub use cache::{AnthropicCache, AnthropicCacheError, CACHE_ENV};
pub use client::AnthropicClient;
pub use config::AnthropicConfig;

#[cfg(test)]
mod capabilities_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod error_detail_tests;
#[cfg(test)]
mod settings_cache_tests;
#[cfg(test)]
mod test_server;
#[cfg(test)]
mod test_wire;
#[cfg(test)]
mod wire_tests;
