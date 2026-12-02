use serde_json::{Map, Value};

/// The members the API renders first in the prompt, in its order: they open the body.
const PREFIX: [&str; 2] = ["tools", "system"];
/// The member that grows from one call of a conversation to the next: it closes the body.
const LAST: &str = "messages";

/// The bytes of the body, compact JSON. The members come in a fixed order: `tools`, `system`,
/// the other members by name (byte order), then `messages`. The members of every object inside
/// are written by name (byte order). Neither order depends on the key order of the `Map` of
/// `serde_json`, which its `preserve_order` feature changes for the whole build.
pub(crate) fn body_bytes(body: &Map<String, Value>) -> Vec<u8> {
    let mut middle: Vec<(&String, &Value)> = body
        .iter()
        .filter(|(name, _)| !PREFIX.contains(&name.as_str()) && name.as_str() != LAST)
        .collect();
    middle.sort_by(|left, right| left.0.cmp(right.0));
    let first = PREFIX.iter().filter_map(|name| body.get_key_value(*name));
    let last = body.get_key_value(LAST);
    let mut text = String::new();
    write_members(&mut text, first.chain(middle).chain(last));
    text.into_bytes()
}

fn write_members<'a>(text: &mut String, members: impl Iterator<Item = (&'a String, &'a Value)>) {
    text.push('{');
    for (index, (name, value)) in members.enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&Value::from(name.as_str()).to_string());
        text.push(':');
        write_value(text, value);
    }
    text.push('}');
}

fn write_value(text: &mut String, value: &Value) {
    match value {
        Value::Object(members) => {
            let mut sorted: Vec<(&String, &Value)> = members.iter().collect();
            sorted.sort_by(|left, right| left.0.cmp(right.0));
            write_members(text, sorted.into_iter());
        }
        Value::Array(items) => {
            text.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                write_value(text, item);
            }
            text.push(']');
        }
        scalar => text.push_str(&scalar.to_string()),
    }
}
