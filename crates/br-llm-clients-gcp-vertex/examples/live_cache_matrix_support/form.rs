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
        let bytes = serde_json::to_vec(&body).map_err(|_| ClientError::Transport)?;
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
