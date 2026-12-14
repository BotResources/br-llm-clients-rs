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

mod aws_credentials;
mod build_error;
mod cache;
mod capabilities;
mod client;
mod config;
mod credential;
mod hooks;
mod region;
mod route;
mod settings_cache;
mod sigv4;
mod visible;

pub const PROVIDER_NAME: &str = "aws-bedrock";

pub use aws_credentials::{AwsCredentials, CredentialSource, StaticCredentials};
pub use br_llm_clients_api_anthropic_messages::{CacheTtl, MessagesCacheOptions};
pub use br_llm_clients_common_call::{Endpoint, HttpClient, Secret};
pub use br_llm_clients_common_http::{AuthorizerError, BoxFuture};
pub use build_error::BedrockBuildError;
pub use cache::{BedrockCache, BedrockCacheError, CACHE_ENV};
pub use client::BedrockClient;
pub use config::BedrockConfig;
pub use credential::BedrockCredential;

#[cfg(test)]
mod capabilities_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod error_reading_tests;
#[cfg(test)]
mod error_tests;
#[cfg(test)]
mod settings_cache_tests;
#[cfg(test)]
mod test_server;
#[cfg(test)]
mod test_wire;
#[cfg(test)]
mod wire_tests;
