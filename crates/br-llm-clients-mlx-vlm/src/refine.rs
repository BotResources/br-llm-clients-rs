use br_llm_clients_common_call::ErrorInfo;
use br_llm_clients_core::ClientError;
use serde_json::Value;

const BUDGET_START: &str = "Request needs ";
const LIMIT_START: &str = ", but MAX_KV_SIZE is ";
const LIMIT_END: &str = ".";

// The server answers an error as `{"detail": "<its words>"}`.
pub(crate) fn server_detail(body: &str) -> Option<String> {
    let root = serde_json::from_str::<Value>(body).ok()?;
    root.get("detail")?.as_str().map(str::to_owned)
}

pub(crate) fn refine(info: &ErrorInfo) -> Option<ClientError> {
    if info.status()? != 400 {
        return None;
    }
    let detail = server_detail(info.text())?;
    if !detail.starts_with(BUDGET_START) {
        return None;
    }
    let (_, tail) = detail.split_once(LIMIT_START)?;
    let limit = tail.trim_end().strip_suffix(LIMIT_END).unwrap_or(tail);
    Some(ClientError::ContextTooLong {
        limit: limit.trim().parse::<u64>().ok(),
        detail: None,
    })
}
