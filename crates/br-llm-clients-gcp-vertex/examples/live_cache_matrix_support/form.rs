use std::sync::Arc;

use br_llm_clients_common_call::{
    Dialect, EncodedRequest, ErrorInfo, Headers, PayloadDecoder, Value,
};
use br_llm_clients_core::{ClientError, ClientRequest, OutputMode, RenderedHistory};

const MARKER: &str = "cache_control";
const UNMARKABLE: [&str; 2] = ["thinking", "redacted_thinking"];

/// Where the cache breakpoints go.
#[derive(Debug, Clone, Copy)]
pub enum Marks {
    /// The top-level automatic `cache_control` alone: every block marker is removed.
    Automatic,
    /// Block markers alone: the top-level member is removed and the last block is marked.
    Explicit,
    /// What the dialect encodes (top-level member and block markers).
    Both,
    /// What the dialect encodes, plus a marker on the last block of the last message.
    Tail,
    /// What the dialect encodes, plus a marker on the block that ended the request of the step
    /// before: the last block of the user message just before the last assistant message.
    PrevTail,
}

/// The order of the members of the body, as bytes.
#[derive(Debug, Clone, Copy)]
pub enum Order {
    /// Members sorted by name (`messages` comes before `system` and `tools`), as the dialect
    /// sent them before 0.5.0 fixed the order.
    Sorted,
    /// `tools`, then `system`, then the other members by name, and `messages` last: the order in
    /// which the API renders the prompt, and the one the dialect sends since 0.5.0.
    PromptFirst,
}

/// Where a closing user text goes when the message before it is a user message.
#[derive(Debug, Clone, Copy)]
pub enum Closing {
    /// In the last user message, after its other blocks.
    Merged,
    /// In a user message of its own.
    Separate,
}

#[derive(Debug, Clone, Copy)]
pub struct Form {
    pub marks: Marks,
    pub closing: Closing,
    pub order: Order,
}

impl Form {
    pub const fn new(marks: Marks, order: Order) -> Self {
        Self {
            marks,
            closing: Closing::Merged,
            order,
        }
    }
}

/// The dialect of the crate, with its encoded body reshaped to a form.
pub struct FormDialect {
    inner: Arc<dyn Dialect>,
    form: Form,
}

impl FormDialect {
    pub fn new(inner: Arc<dyn Dialect>, form: Form) -> Self {
        Self { inner, form }
    }
}

impl Dialect for FormDialect {
    fn encode(
        &self,
        request: &ClientRequest,
        history: &RenderedHistory,
    ) -> Result<EncodedRequest, ClientError> {
        let encoded = self.inner.encode(request, history)?;
        let mut body: Value =
            serde_json::from_slice(encoded.body()).map_err(|_| ClientError::Transport)?;
        reshape(&mut body, self.form);
        let bytes = serialize(&body, self.form.order).ok_or(ClientError::Transport)?;
        Ok(encoded
            .headers()
            .iter()
            .fold(EncodedRequest::new(bytes), |request, (name, value)| {
                request.with_header(name.clone(), value.clone())
            }))
    }

    fn decoder(&self, output: &OutputMode) -> Box<dyn PayloadDecoder> {
        self.inner.decoder(output)
    }

    fn error_code(&self, body: &str) -> Option<String> {
        self.inner.error_code(body)
    }

    fn refine_error(&self, info: &ErrorInfo) -> Option<ClientError> {
        self.inner.refine_error(info)
    }

    fn request_id(&self, headers: &Headers) -> Option<String> {
        self.inner.request_id(headers)
    }
}

fn reshape(body: &mut Value, form: Form) {
    let marker = body.get(MARKER).cloned();
    if let Some(messages) = body.get_mut("messages").and_then(Value::as_array_mut) {
        match form.closing {
            Closing::Merged => merge_last_users(messages),
            Closing::Separate => split_closing_text(messages),
        }
    }
    match (form.marks, marker) {
        (Marks::Both, _) => {}
        (Marks::Automatic, _) => strip_block_markers(body),
        (Marks::Explicit, Some(marker)) => {
            if let Some(members) = body.as_object_mut() {
                members.remove(MARKER);
            }
            mark_last_block(body, marker);
        }
        (Marks::Explicit, None) => {}
        (Marks::Tail, Some(marker)) => mark_last_block(body, marker),
        (Marks::PrevTail, Some(marker)) => mark_previous_tail(body, marker),
        (Marks::Tail | Marks::PrevTail, None) => {}
    }
}

const PROMPT_ORDER: [&str; 2] = ["tools", "system"];

fn serialize(body: &Value, order: Order) -> Option<Vec<u8>> {
    let members = body.as_object()?;
    let names: Vec<&String> = match order {
        Order::Sorted => return serde_json::to_vec(body).ok(),
        Order::PromptFirst => {
            let first = PROMPT_ORDER
                .iter()
                .filter_map(|name| members.get_key_value(*name).map(|(key, _)| key));
            let middle = members
                .keys()
                .filter(|name| !PROMPT_ORDER.contains(&name.as_str()) && *name != "messages");
            let last = members.get_key_value("messages").map(|(key, _)| key);
            first.chain(middle).chain(last).collect()
        }
    };
    let mut text = String::from("{");
    for (index, name) in names.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&serde_json::to_string(name).ok()?);
        text.push(':');
        text.push_str(&serde_json::to_string(members.get(name.as_str())?).ok()?);
    }
    text.push('}');
    Some(text.into_bytes())
}

fn mark_previous_tail(body: &mut Value, marker: Value) {
    let Some(messages) = body.get_mut("messages").and_then(Value::as_array_mut) else {
        return;
    };
    let Some(assistant) = messages.iter().rposition(|m| role(m) == Some("assistant")) else {
        return;
    };
    let Some(previous) = assistant
        .checked_sub(1)
        .and_then(|index| messages.get_mut(index))
    else {
        return;
    };
    if role(previous) != Some("user") {
        return;
    }
    let block = content(previous).and_then(|blocks| {
        blocks.iter_mut().rev().find(|block| {
            let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
            !UNMARKABLE.contains(&kind)
        })
    });
    if let Some(members) = block.and_then(Value::as_object_mut) {
        members.insert(MARKER.to_owned(), marker);
    }
}

fn role(message: &Value) -> Option<&str> {
    message.get("role").and_then(Value::as_str)
}

fn content(message: &mut Value) -> Option<&mut Vec<Value>> {
    message.get_mut("content").and_then(Value::as_array_mut)
}

fn merge_last_users(messages: &mut Vec<Value>) {
    let count = messages.len();
    if count < 2
        || messages[count - 2..]
            .iter()
            .any(|m| role(m) != Some("user"))
    {
        return;
    }
    let Some(mut last) = messages.pop() else {
        return;
    };
    let moved = content(&mut last).map(std::mem::take).unwrap_or_default();
    if let Some(blocks) = messages.last_mut().and_then(content) {
        blocks.extend(moved);
    }
}

fn split_closing_text(messages: &mut Vec<Value>) {
    let Some(last) = messages.last_mut() else {
        return;
    };
    if role(last) != Some("user") {
        return;
    }
    let Some(blocks) = content(last) else {
        return;
    };
    let ends_on_text = blocks
        .last()
        .and_then(|block| block.get("type"))
        .and_then(Value::as_str)
        == Some("text");
    if blocks.len() < 2 || !ends_on_text {
        return;
    }
    if let Some(text) = blocks.pop() {
        messages.push(serde_json::json!({"role": "user", "content": [text]}));
    }
}

fn strip_block_markers(body: &mut Value) {
    for member in ["system", "tools", "messages"] {
        if let Some(value) = body.get_mut(member) {
            strip(value);
        }
    }
}

fn strip(value: &mut Value) {
    match value {
        Value::Object(members) => {
            members.remove(MARKER);
            members.values_mut().for_each(strip);
        }
        Value::Array(items) => items.iter_mut().for_each(strip),
        _ => {}
    }
}

fn mark_last_block(body: &mut Value, marker: Value) {
    let block = body
        .get_mut("messages")
        .and_then(Value::as_array_mut)
        .and_then(|messages| messages.last_mut())
        .and_then(content)
        .and_then(|blocks| {
            blocks.iter_mut().rev().find(|block| {
                let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
                !UNMARKABLE.contains(&kind)
            })
        });
    if let Some(members) = block.and_then(Value::as_object_mut) {
        members.insert(MARKER.to_owned(), marker);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Form, Marks, Order, reshape, serialize};

    fn loop_body() -> serde_json::Value {
        json!({
            "cache_control": {"type": "ephemeral"},
            "messages": [
                {"role": "user", "content": [{"type": "text", "text": "task"}]},
                {"role": "assistant", "content": [
                    {"type": "thinking", "thinking": "t", "signature": "s"},
                    {"type": "tool_use", "id": "a", "name": "w", "input": {}}
                ]},
                {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "a"}]}
            ],
            "system": [{"type": "text", "text": "rules", "cache_control": {"type": "ephemeral"}}],
            "tools": [{"name": "w"}]
        })
    }

    #[test]
    fn given_the_prompt_order_when_serialized_then_tools_and_system_come_first_and_messages_last() {
        let text = String::from_utf8(serialize(&loop_body(), Order::PromptFirst).expect("bytes"))
            .expect("text");
        assert!(text.starts_with("{\"tools\":[{\"name\":\"w\"}],\"system\":["));
        assert!(text.contains("],\"cache_control\":{\"type\":\"ephemeral\"},\"messages\":["));
        let back: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(back, loop_body());
    }

    #[test]
    fn given_the_previous_tail_form_when_reshaped_then_the_last_block_before_the_assistant_round_is_marked()
     {
        let mut body = loop_body();
        reshape(&mut body, Form::new(Marks::PrevTail, Order::Sorted));
        assert_eq!(
            body["messages"][0]["content"][0]["cache_control"],
            json!({"type": "ephemeral"})
        );
        assert!(
            body["messages"][2]["content"][0]
                .get("cache_control")
                .is_none()
        );
        assert!(body.get("cache_control").is_some());
    }

    #[test]
    fn given_the_tail_forms_when_reshaped_then_the_last_block_is_marked_and_the_top_level_member_kept_or_not()
     {
        for (marks, top) in [(Marks::Tail, true), (Marks::Explicit, false)] {
            let mut body = loop_body();
            reshape(&mut body, Form::new(marks, Order::Sorted));
            assert_eq!(
                body["messages"][2]["content"][0]["cache_control"],
                json!({"type": "ephemeral"})
            );
            assert_eq!(body.get("cache_control").is_some(), top);
            assert!(body["system"][0].get("cache_control").is_some());
        }
    }
}
