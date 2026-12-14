use std::collections::HashSet;
use std::mem::discriminant;

use crate::client_error::ClientError;
use crate::client_error_raw::RawClientError;
use crate::client_error_tests::every_case;

fn mirror(error: &ClientError) -> RawClientError {
    match error {
        ClientError::ModelNotFound { detail } => RawClientError::ModelNotFound {
            detail: detail.clone(),
        },
        ClientError::ModelNotAccessible { detail } => RawClientError::ModelNotAccessible {
            detail: detail.clone(),
        },
        ClientError::Authentication { detail } => RawClientError::Authentication {
            detail: detail.clone(),
        },
        ClientError::PermissionDenied { detail } => RawClientError::PermissionDenied {
            detail: detail.clone(),
        },
        ClientError::ContextTooLong { limit, detail } => RawClientError::ContextTooLong {
            limit: *limit,
            detail: detail.clone(),
        },
        ClientError::ContentBlocked { detail } => RawClientError::ContentBlocked {
            detail: detail.clone(),
        },
        ClientError::ReplyUnusable {
            ending,
            max_output_tokens,
        } => RawClientError::ReplyUnusable {
            ending: ending.clone(),
            max_output_tokens: *max_output_tokens,
        },
        ClientError::InvalidMessages { reason } => RawClientError::InvalidMessages {
            reason: reason.clone(),
        },
        ClientError::QuotaExceeded { detail } => RawClientError::QuotaExceeded {
            detail: detail.clone(),
        },
        ClientError::RateLimited {
            retry_after,
            detail,
        } => RawClientError::RateLimited {
            retry_after: *retry_after,
            detail: detail.clone(),
        },
        ClientError::Unavailable {
            retry_after,
            detail,
        } => RawClientError::Unavailable {
            retry_after: *retry_after,
            detail: detail.clone(),
        },
        ClientError::StreamTruncated => RawClientError::StreamTruncated {},
        ClientError::Transport => RawClientError::Transport {},
        ClientError::ReasoningNotSupported { level, reason } => {
            RawClientError::ReasoningNotSupported {
                level: *level,
                reason: reason.clone(),
            }
        }
        ClientError::StructuredOutputNotSupported => {
            RawClientError::StructuredOutputNotSupported {}
        }
        ClientError::StructuredOutputWithToolsNotSupported => {
            RawClientError::StructuredOutputWithToolsNotSupported {}
        }
        ClientError::ToolsNotSupported => RawClientError::ToolsNotSupported {},
        ClientError::CacheNotSupported => RawClientError::CacheNotSupported {},
        ClientError::CompactionNotSupported => RawClientError::CompactionNotSupported {},
        ClientError::ImageNotSupported => RawClientError::ImageNotSupported {},
        ClientError::ImageMediaTypeNotSupported { media_type } => {
            RawClientError::ImageMediaTypeNotSupported {
                media_type: *media_type,
            }
        }
        ClientError::LimitExceeded { kind, description } => RawClientError::LimitExceeded {
            kind: *kind,
            description: description.clone(),
        },
        ClientError::MaxOutputTokensTooLarge { limit } => {
            RawClientError::MaxOutputTokensTooLarge { limit: *limit }
        }
        ClientError::ToolSchemaRejected { tool, reason } => RawClientError::ToolSchemaRejected {
            tool: tool.clone(),
            reason: reason.clone(),
        },
        ClientError::OutputShapeRejected { reason } => RawClientError::OutputShapeRejected {
            reason: reason.clone(),
        },
        ClientError::MalformedResponse { detail } => RawClientError::MalformedResponse {
            detail: detail.clone(),
        },
        ClientError::ProviderRejected { status, code, body } => RawClientError::ProviderRejected {
            status: *status,
            code: code.clone(),
            body: body.clone(),
        },
        ClientError::ProviderFailed { status, code, body } => RawClientError::ProviderFailed {
            status: *status,
            code: code.clone(),
            body: body.clone(),
        },
    }
}

#[test]
fn given_every_case_when_mirrored_then_the_raw_case_converts_back_to_the_same_error() {
    for error in every_case() {
        assert_eq!(ClientError::from(mirror(&error)), error);
    }
}

fn stored_kinds() -> Vec<String> {
    let message = serde_json::from_value::<RawClientError>(serde_json::json!({"type": "?"}))
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default();
    let (_, listed) = message
        .split_once("expected one of ")
        .expect("the refusal lists every kind");
    listed
        .split(", ")
        .map(|kind| kind.trim_matches('`').to_owned())
        .collect()
}

#[test]
fn given_the_stored_kinds_when_read_then_they_are_the_ones_of_the_raw_error() {
    let kinds = stored_kinds();
    assert!(kinds.len() > 1);
    assert!(kinds.contains(&"model_not_found".to_owned()));
    assert!(kinds.contains(&"provider_failed".to_owned()));
}

#[test]
fn given_the_cases_listed_for_the_tests_when_counted_then_each_stored_kind_has_one_at_least() {
    let cases = every_case();
    let kinds: HashSet<_> = cases.iter().map(discriminant).collect();
    assert_eq!(kinds.len(), stored_kinds().len());
    let mirrored: HashSet<_> = cases
        .iter()
        .map(|error| discriminant(&mirror(error)))
        .collect();
    assert_eq!(mirrored.len(), stored_kinds().len());
}
