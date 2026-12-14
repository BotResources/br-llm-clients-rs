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

mod assertion;
mod build_error;
mod cache;
mod capabilities;
mod client;
mod config;
mod credential;
mod google_token;
mod hooks;
mod key_fields;
mod location;
mod project;
mod route;
mod service_account_key;
mod settings_cache;

pub const PROVIDER_NAME: &str = "gcp-vertex";

pub use br_llm_clients_api_anthropic_messages::{CacheTtl, MessagesCacheOptions};
pub use br_llm_clients_common_call::{Endpoint, HttpClient};
pub use build_error::VertexBuildError;
pub use cache::{CACHE_ENV, VertexCache, VertexCacheError};
pub use client::VertexClient;
pub use config::VertexConfig;
pub use credential::VertexCredential;
pub use service_account_key::ServiceAccountKey;

#[cfg(test)]
mod call_error_tests;
#[cfg(test)]
mod capabilities_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod hooks_tests;
#[cfg(test)]
mod settings_cache_tests;
#[cfg(test)]
mod test_call;
