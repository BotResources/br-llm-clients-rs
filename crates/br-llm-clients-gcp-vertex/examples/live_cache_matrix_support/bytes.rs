use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use br_llm_clients_common_call::{Dialect, Value};
use br_llm_clients_core::{ClientRequest, render_history};

// Everything that comes before the messages in the cache prefix, or that changes the cache key.
const PREFIX_MEMBERS: [&str; 5] = [
    "tools",
    "system",
    "thinking",
    "output_config",
    "tool_choice",
];

/// A short description of the bytes the dialect encodes for `request`: a digest of the
/// members before the messages, the place of each `cache_control` marker, and the beta
/// header list. Two steps with the same digest send the same bytes before the messages.
pub fn describe(dialect: &dyn Dialect, request: &ClientRequest) -> String {
    let encoded =
        match render_history(request).and_then(|history| dialect.encode(request, &history)) {
            Ok(encoded) => encoded,
            Err(error) => return format!("not encoded: {error}"),
        };
    let Ok(body) = serde_json::from_slice::<Value>(encoded.body()) else {
        return "the body is not JSON".to_owned();
    };
    let prefix: String = PREFIX_MEMBERS
        .iter()
        .map(|member| body.get(*member).map_or_else(String::new, Value::to_string))
        .collect();
    let mut hasher = DefaultHasher::new();
    prefix.hash(&mut hasher);
    let short = format!("{:08x}", hasher.finish() >> 32);
    let mut markers = Vec::new();
    find_markers(&body, "", &mut markers);
    let beta: Vec<&str> = encoded
        .headers()
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("anthropic-beta"))
        .map(|(_, value)| value.as_str())
        .collect();
    let first = String::from_utf8_lossy(encoded.body())
        .trim_start_matches('{')
        .split(':')
        .next()
        .unwrap_or("")
        .trim_matches('"')
        .to_owned();
    format!(
        "first member {first}; prefix {short} ({} bytes) markers [{}] beta [{}]",
        prefix.len(),
        markers.join(" "),
        beta.join(",")
    )
}

fn find_markers(value: &Value, path: &str, found: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                if name == "cache_control" {
                    found.push(if path.is_empty() {
                        "top".to_owned()
                    } else {
                        path.to_owned()
                    });
                } else {
                    find_markers(member, &format!("{path}.{name}"), found);
                }
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                find_markers(item, &format!("{path}[{index}]"), found);
            }
        }
        _ => {}
    }
}
