use br_llm_clients_common_call::PayloadError;
use br_llm_messages::Usage;
use serde_json::{Map, Value};

use super::event::EventType;

fn count(event: EventType, holder: &Value, key: &str) -> Result<Option<u64>, PayloadError> {
    match holder.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(found) => found
            .as_u64()
            .map(Some)
            .ok_or_else(|| event.fail(&format!("{key} is not a whole number from 0 up"))),
    }
}

fn details<'a>(
    event: EventType,
    usage: &'a Value,
    key: &str,
) -> Result<Option<&'a Value>, PayloadError> {
    match usage.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(found) if found.is_object() => Ok(Some(found)),
        Some(_) => Err(event.fail(&format!("{key} is not an object"))),
    }
}

fn detail_count(
    event: EventType,
    usage: &Value,
    group: &str,
    key: &str,
) -> Result<Option<u64>, PayloadError> {
    match details(event, usage, group)? {
        Some(found) => count(event, found, key),
        None => Ok(None),
    }
}

pub(super) fn usage_of(event: EventType, response: &Value) -> Result<Option<Usage>, PayloadError> {
    let usage = match response.get("usage") {
        None | Some(Value::Null) => return Ok(None),
        Some(found) if found.is_object() => found,
        Some(_) => return Err(event.fail("usage is not an object")),
    };
    let input = count(event, usage, "input_tokens")?;
    let output = count(event, usage, "output_tokens")?;
    let cache_read = detail_count(event, usage, "input_tokens_details", "cached_tokens")?;
    let cache_creation = detail_count(event, usage, "input_tokens_details", "cache_write_tokens")?;
    let thinking = detail_count(event, usage, "output_tokens_details", "reasoning_tokens")?;
    let with_input = input.map(|input| {
        let found = Usage::of_input_tokens(input);
        let found = with_count(found, cache_read, Usage::with_cache_read_input_tokens);
        with_count(
            found,
            cache_creation,
            Usage::with_cache_creation_input_tokens,
        )
    });
    Ok(match (with_input, output) {
        (Some(found), Some(output)) => Some(with_count(
            found.with_output_tokens(output),
            thinking,
            Usage::with_thinking_tokens,
        )),
        (Some(found), None) => Some(found),
        (None, Some(output)) => Some(with_count(
            Usage::of_output_tokens(output),
            thinking,
            Usage::with_thinking_tokens,
        )),
        (None, None) => None,
    })
}

fn with_count(usage: Usage, count: Option<u64>, add: fn(Usage, u64) -> Usage) -> Usage {
    match count {
        Some(count) => add(usage, count),
        None => usage,
    }
}

pub(super) fn raw_usage_of(response: &Value) -> Option<Map<String, Value>> {
    response.get("usage").and_then(Value::as_object).cloned()
}
