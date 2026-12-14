use br_llm_messages::ResponseEnding;

use crate::max_output_tokens::MaxOutputTokens;

pub(crate) fn detail_suffix(detail: &Option<String>) -> String {
    detail
        .as_deref()
        .map(|detail| format!(": {detail}"))
        .unwrap_or_default()
}

pub(crate) fn provider_suffix(status: Option<u16>, code: Option<&str>) -> String {
    match (status, code) {
        (Some(status), Some(code)) => format!(" (HTTP {status}, {code})"),
        (Some(status), None) => format!(" (HTTP {status})"),
        (None, Some(code)) => format!(" ({code})"),
        (None, None) => String::new(),
    }
}

pub(crate) fn unusable(
    ending: &ResponseEnding,
    max_output_tokens: Option<MaxOutputTokens>,
) -> String {
    match (ending, max_output_tokens) {
        (ResponseEnding::OutputExhaustion { .. }, Some(limit)) => format!(
            ": the output limit max_output_tokens ({}) was reached",
            limit.get()
        ),
        (ResponseEnding::OutputExhaustion { .. }, None) => {
            ": the output limit max_output_tokens was reached".to_owned()
        }
        _ => format!(" (ending {ending:?})"),
    }
}
