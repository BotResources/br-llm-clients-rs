use std::time::Duration;

use br_llm_clients_core::ClientError;

use crate::dialect::Dialect;
use crate::error_detail::with_detail;
use crate::error_info::ErrorInfo;
use crate::text_clean::Secrets;

pub(crate) fn classify_refusal(dialect: &dyn Dialect, info: ErrorInfo) -> ClientError {
    resolve(dialect, &info)
}

pub(crate) fn classify_stream_error(
    dialect: &dyn Dialect,
    secrets: &Secrets,
    info: ErrorInfo,
) -> ClientError {
    resolve(dialect, &prepare_stream_error(dialect, secrets, info))
}

fn prepare_stream_error(dialect: &dyn Dialect, secrets: &Secrets, info: ErrorInfo) -> ErrorInfo {
    let text = secrets.clean(info.text());
    let mut prepared = ErrorInfo::new(text.as_str());
    if let Some(status) = info.status().filter(|status| (400..=599).contains(status)) {
        prepared = prepared.with_status(status);
    }
    if let Some(code) = info.code() {
        prepared = prepared.with_code(secrets.clean(code));
    }
    // The message is cleaned whoever read it: a dialect that reads it from the text may
    // decode an escape and so spell a secret that the cleaning of the text did not see.
    let message = info
        .message()
        .map(str::to_owned)
        .or_else(|| dialect.error_message(&text));
    if let Some(message) = message {
        prepared = prepared.with_message(&secrets.clean(&message));
    }
    if let Some(delay) = info.retry_after() {
        prepared = prepared.with_retry_after(delay);
    }
    prepared
}

fn resolve(dialect: &dyn Dialect, info: &ErrorInfo) -> ClientError {
    let error = match dialect.refine_error(info) {
        Some(refined) => with_delay(refined, info.retry_after()),
        None => generic(info),
    };
    with_detail(error, info.message())
}

fn with_delay(error: ClientError, delay: Option<Duration>) -> ClientError {
    match error {
        ClientError::RateLimited {
            retry_after: None,
            detail,
        } => ClientError::RateLimited {
            retry_after: delay,
            detail,
        },
        ClientError::Unavailable {
            retry_after: None,
            detail,
        } => ClientError::Unavailable {
            retry_after: delay,
            detail,
        },
        other => other,
    }
}

fn generic(info: &ErrorInfo) -> ClientError {
    let status = info.status();
    let code = info.code().or(info.fallback_code()).map(str::to_owned);
    let body = info.text().to_owned();
    match status {
        Some(401) => ClientError::Authentication { detail: None },
        Some(403) => ClientError::PermissionDenied { detail: None },
        Some(429) => ClientError::RateLimited {
            retry_after: info.retry_after(),
            detail: None,
        },
        Some(503 | 529) => ClientError::Unavailable {
            retry_after: info.retry_after(),
            detail: None,
        },
        Some(400..=499) => ClientError::ProviderRejected { status, code, body },
        Some(_) | None => ClientError::ProviderFailed { status, code, body },
    }
}
