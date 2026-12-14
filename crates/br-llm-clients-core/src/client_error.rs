use std::time::Duration;

use br_llm_messages::{MediaType, ResponseEnding, ToolName};

use crate::client_error_display::{detail_suffix, provider_suffix, unusable};
use crate::client_error_raw::RawClientError;
use crate::max_output_tokens::MaxOutputTokens;
use crate::reasoning::ReasoningLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LimitKind {
    Tools,
    SchemaDepth,
    ImageCount,
    ImageSize,
    Other,
}

// `detail` is the provider's own explanation, verbatim and trimmed: absent when the
// provider gives none, never written by this library.
#[derive(Debug, Clone, PartialEq, thiserror::Error, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", from = "RawClientError")]
#[non_exhaustive]
pub enum ClientError {
    #[error("the model does not exist{}", detail_suffix(.detail))]
    ModelNotFound {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the model is not accessible with these credentials{}", detail_suffix(.detail))]
    ModelNotAccessible {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("authentication failed{}", detail_suffix(.detail))]
    Authentication {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the credentials do not allow this call{}", detail_suffix(.detail))]
    PermissionDenied {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the input is longer than the context allows{}", detail_suffix(.detail))]
    ContextTooLong {
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the content was blocked{}", detail_suffix(.detail))]
    ContentBlocked {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the reply holds nothing usable{}", unusable(.ending, *.max_output_tokens))]
    ReplyUnusable {
        ending: ResponseEnding,
        #[serde(skip_serializing_if = "Option::is_none")]
        max_output_tokens: Option<MaxOutputTokens>,
    },
    #[error("invalid messages: {reason}")]
    InvalidMessages { reason: String },
    #[error("the quota is exhausted{}", detail_suffix(.detail))]
    QuotaExceeded {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("rate limited{}", detail_suffix(.detail))]
    RateLimited {
        #[serde(skip_serializing_if = "Option::is_none")]
        retry_after: Option<Duration>,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the provider is unavailable{}", detail_suffix(.detail))]
    Unavailable {
        #[serde(skip_serializing_if = "Option::is_none")]
        retry_after: Option<Duration>,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[error("the response stream ended before the reply was complete")]
    StreamTruncated,
    #[error("the connection failed before the response headers")]
    Transport,
    #[error("reasoning level {level:?} is not supported: {reason}")]
    ReasoningNotSupported {
        level: ReasoningLevel,
        reason: String,
    },
    #[error("the model cannot give a structured reply")]
    StructuredOutputNotSupported,
    #[error("a structured reply cannot be combined with tools")]
    StructuredOutputWithToolsNotSupported,
    #[error("the model cannot use tools")]
    ToolsNotSupported,
    #[error("the model cannot cache")]
    CacheNotSupported,
    #[error("the model or the client library cannot make a native compaction")]
    CompactionNotSupported,
    #[error("the model takes no image as input")]
    ImageNotSupported,
    #[error("the model does not take images of type {}", .media_type.as_str())]
    ImageMediaTypeNotSupported { media_type: MediaType },
    #[error("limit exceeded ({kind:?}): {description}")]
    LimitExceeded {
        kind: LimitKind,
        description: String,
    },
    #[error("the number of output tokens is above what the model allows")]
    MaxOutputTokensTooLarge {
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
    },
    #[error("tool schema rejected: {reason}")]
    ToolSchemaRejected {
        #[serde(skip_serializing_if = "Option::is_none")]
        tool: Option<ToolName>,
        reason: String,
    },
    #[error("output shape rejected: {reason}")]
    OutputShapeRejected { reason: String },
    #[error("malformed response: {detail}")]
    MalformedResponse { detail: String },
    #[error("rejected by the provider{}: {body}", provider_suffix(*.status, .code.as_deref()))]
    ProviderRejected {
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<u16>,
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        body: String,
    },
    #[error("failed at the provider{}: {body}", provider_suffix(*.status, .code.as_deref()))]
    ProviderFailed {
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<u16>,
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        body: String,
    },
}

impl ClientError {
    pub fn is_retryable(&self) -> bool {
        match self {
            ClientError::RateLimited { .. }
            | ClientError::Unavailable { .. }
            | ClientError::ProviderFailed { .. }
            | ClientError::Transport
            | ClientError::StreamTruncated => true,
            ClientError::ModelNotFound { .. }
            | ClientError::ModelNotAccessible { .. }
            | ClientError::Authentication { .. }
            | ClientError::PermissionDenied { .. }
            | ClientError::ContextTooLong { .. }
            | ClientError::ContentBlocked { .. }
            | ClientError::ReplyUnusable { .. }
            | ClientError::InvalidMessages { .. }
            | ClientError::QuotaExceeded { .. }
            | ClientError::ReasoningNotSupported { .. }
            | ClientError::StructuredOutputNotSupported
            | ClientError::StructuredOutputWithToolsNotSupported
            | ClientError::ToolsNotSupported
            | ClientError::CacheNotSupported
            | ClientError::CompactionNotSupported
            | ClientError::ImageNotSupported
            | ClientError::ImageMediaTypeNotSupported { .. }
            | ClientError::LimitExceeded { .. }
            | ClientError::MaxOutputTokensTooLarge { .. }
            | ClientError::ToolSchemaRejected { .. }
            | ClientError::OutputShapeRejected { .. }
            | ClientError::MalformedResponse { .. }
            | ClientError::ProviderRejected { .. } => false,
        }
    }

    // Whether the error holds `detail`, a key of the schema `br-llm-clients-core/4`.
    pub(crate) fn holds_detail(&self) -> bool {
        match self {
            ClientError::ModelNotFound { detail }
            | ClientError::ModelNotAccessible { detail }
            | ClientError::Authentication { detail }
            | ClientError::PermissionDenied { detail }
            | ClientError::ContentBlocked { detail }
            | ClientError::QuotaExceeded { detail }
            | ClientError::ContextTooLong { detail, .. }
            | ClientError::RateLimited { detail, .. }
            | ClientError::Unavailable { detail, .. } => detail.is_some(),
            _ => false,
        }
    }

    // Whether the error holds `max_output_tokens`, a key of the schema
    // `br-llm-clients-core/4`.
    pub(crate) fn holds_max_output_tokens(&self) -> bool {
        matches!(
            self,
            ClientError::ReplyUnusable {
                max_output_tokens: Some(_),
                ..
            }
        )
    }
}
