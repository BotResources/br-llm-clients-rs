use std::time::Duration;

use br_llm_messages::{MediaType, ResponseEnding, ToolName};

use crate::client_error::{ClientError, LimitKind};
use crate::duration::present_duration;
use crate::max_output_tokens::MaxOutputTokens;
use crate::reasoning::ReasoningLevel;
use crate::schema::present;

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum RawClientError {
    ModelNotFound {
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    ModelNotAccessible {
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    Authentication {
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    PermissionDenied {
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    ContextTooLong {
        #[serde(default, deserialize_with = "present")]
        limit: Option<u64>,
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    ContentBlocked {
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    ReplyUnusable {
        ending: ResponseEnding,
        #[serde(default, deserialize_with = "present")]
        max_output_tokens: Option<MaxOutputTokens>,
    },
    InvalidMessages {
        reason: String,
    },
    QuotaExceeded {
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    RateLimited {
        #[serde(default, deserialize_with = "present_duration")]
        retry_after: Option<Duration>,
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    Unavailable {
        #[serde(default, deserialize_with = "present_duration")]
        retry_after: Option<Duration>,
        #[serde(default, deserialize_with = "present")]
        detail: Option<String>,
    },
    StreamTruncated {},
    Transport {},
    ReasoningNotSupported {
        level: ReasoningLevel,
        reason: String,
    },
    StructuredOutputNotSupported {},
    StructuredOutputWithToolsNotSupported {},
    ToolsNotSupported {},
    CacheNotSupported {},
    CompactionNotSupported {},
    ImageNotSupported {},
    ImageMediaTypeNotSupported {
        media_type: MediaType,
    },
    LimitExceeded {
        kind: LimitKind,
        description: String,
    },
    MaxOutputTokensTooLarge {
        #[serde(default, deserialize_with = "present")]
        limit: Option<u64>,
    },
    ToolSchemaRejected {
        #[serde(default, deserialize_with = "present")]
        tool: Option<ToolName>,
        reason: String,
    },
    OutputShapeRejected {
        reason: String,
    },
    MalformedResponse {
        detail: String,
    },
    ProviderRejected {
        #[serde(default, deserialize_with = "present")]
        status: Option<u16>,
        #[serde(default, deserialize_with = "present")]
        code: Option<String>,
        body: String,
    },
    ProviderFailed {
        #[serde(default, deserialize_with = "present")]
        status: Option<u16>,
        #[serde(default, deserialize_with = "present")]
        code: Option<String>,
        body: String,
    },
}

impl From<RawClientError> for ClientError {
    fn from(raw: RawClientError) -> Self {
        match raw {
            RawClientError::ModelNotFound { detail } => ClientError::ModelNotFound { detail },
            RawClientError::ModelNotAccessible { detail } => {
                ClientError::ModelNotAccessible { detail }
            }
            RawClientError::Authentication { detail } => ClientError::Authentication { detail },
            RawClientError::PermissionDenied { detail } => ClientError::PermissionDenied { detail },
            RawClientError::ContextTooLong { limit, detail } => {
                ClientError::ContextTooLong { limit, detail }
            }
            RawClientError::ContentBlocked { detail } => ClientError::ContentBlocked { detail },
            RawClientError::ReplyUnusable {
                ending,
                max_output_tokens,
            } => ClientError::ReplyUnusable {
                ending,
                max_output_tokens,
            },
            RawClientError::InvalidMessages { reason } => ClientError::InvalidMessages { reason },
            RawClientError::QuotaExceeded { detail } => ClientError::QuotaExceeded { detail },
            RawClientError::RateLimited {
                retry_after,
                detail,
            } => ClientError::RateLimited {
                retry_after,
                detail,
            },
            RawClientError::Unavailable {
                retry_after,
                detail,
            } => ClientError::Unavailable {
                retry_after,
                detail,
            },
            RawClientError::StreamTruncated {} => ClientError::StreamTruncated,
            RawClientError::Transport {} => ClientError::Transport,
            RawClientError::ReasoningNotSupported { level, reason } => {
                ClientError::ReasoningNotSupported { level, reason }
            }
            RawClientError::StructuredOutputNotSupported {} => {
                ClientError::StructuredOutputNotSupported
            }
            RawClientError::StructuredOutputWithToolsNotSupported {} => {
                ClientError::StructuredOutputWithToolsNotSupported
            }
            RawClientError::ToolsNotSupported {} => ClientError::ToolsNotSupported,
            RawClientError::CacheNotSupported {} => ClientError::CacheNotSupported,
            RawClientError::CompactionNotSupported {} => ClientError::CompactionNotSupported,
            RawClientError::ImageNotSupported {} => ClientError::ImageNotSupported,
            RawClientError::ImageMediaTypeNotSupported { media_type } => {
                ClientError::ImageMediaTypeNotSupported { media_type }
            }
            RawClientError::LimitExceeded { kind, description } => {
                ClientError::LimitExceeded { kind, description }
            }
            RawClientError::MaxOutputTokensTooLarge { limit } => {
                ClientError::MaxOutputTokensTooLarge { limit }
            }
            RawClientError::ToolSchemaRejected { tool, reason } => {
                ClientError::ToolSchemaRejected { tool, reason }
            }
            RawClientError::OutputShapeRejected { reason } => {
                ClientError::OutputShapeRejected { reason }
            }
            RawClientError::MalformedResponse { detail } => {
                ClientError::MalformedResponse { detail }
            }
            RawClientError::ProviderRejected { status, code, body } => {
                ClientError::ProviderRejected { status, code, body }
            }
            RawClientError::ProviderFailed { status, code, body } => {
                ClientError::ProviderFailed { status, code, body }
            }
        }
    }
}
