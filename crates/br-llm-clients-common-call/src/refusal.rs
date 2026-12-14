use br_llm_clients_common_http::Response;
use br_llm_clients_core::ClientError;

use crate::call_spec::CallSpec;
use crate::classify::classify_refusal;
use crate::error_info::ErrorInfo;
use crate::secrets_cache::SecretsCache;

pub(crate) const REFUSAL_BODY_CAP: usize = 65_536;

pub(crate) async fn refuse(
    spec: &CallSpec,
    cache: &SecretsCache,
    response: Response,
) -> ClientError {
    classify_refusal(&*spec.dialect, refusal_info(spec, cache, response).await)
}

pub(crate) async fn refusal_info(
    spec: &CallSpec,
    cache: &SecretsCache,
    mut response: Response,
) -> ErrorInfo {
    let status = response.status();
    let delay = response.retry_after_ms().or_else(|| response.retry_after());
    let collected = response.body_mut().collect(REFUSAL_BODY_CAP).await;
    let info = match collected {
        Ok(mut collected) => {
            let secrets = cache.in_effect(spec);
            if collected.cut {
                secrets.trim_cut(&mut collected.bytes);
            }
            let text = secrets.clean(&String::from_utf8_lossy(&collected.bytes));
            let mut info = ErrorInfo::new(text.as_str()).with_status(status);
            if let Some(message) = spec.dialect.error_message(&text) {
                info = info.with_message(&secrets.clean(&message));
            }
            if let Some(code) = spec.dialect.error_code(&text) {
                info = info.with_code(secrets.clean(&code));
            }
            match spec.dialect.error_code_of(response.headers(), &text) {
                Some(fallback) => info.with_fallback_code(secrets.clean(&fallback)),
                None => info,
            }
        }
        Err(_) => ErrorInfo::new("").with_status(status),
    };
    match delay {
        Some(delay) => info.with_retry_after(delay),
        None => info,
    }
}
