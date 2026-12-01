use br_llm_clients_common_call::ErrorInfo;
use serde_json::Value;

const REFUSED_BLOCK_CODES: [&str; 2] = [
    "compaction_signature_invalid",
    "compaction_content_mismatch",
];

pub(crate) fn is_native_block_refusal(info: &ErrorInfo) -> bool {
    if info.status() != Some(400) {
        return false;
    }
    let Ok(parsed) = serde_json::from_str::<Value>(info.text()) else {
        return false;
    };
    parsed
        .get("error")
        .and_then(|error| error.get("details"))
        .and_then(|details| details.get("error_code"))
        .and_then(Value::as_str)
        .is_some_and(|code| REFUSED_BLOCK_CODES.contains(&code))
}
