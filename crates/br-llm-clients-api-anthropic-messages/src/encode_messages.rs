use br_llm_clients_core::{
    ClientError, RenderedHistory, RenderedMessage, RenderedPart, RenderedRole,
};
use serde_json::{Value, json};

use crate::encode_blocks::{invalid, part_value};
use crate::encode_native_block::native_block;

pub(crate) struct EncodedMessages {
    pub(crate) values: Vec<Value>,
    pub(crate) carries_native_block: bool,
}

/// What a last assistant message means for the request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LastAssistant {
    /// A reply is asked: a last assistant message would be a prefill, which is refused.
    Refused,
    /// A compaction is asked: the API generates no reply after the messages, so a history that
    /// ends with an assistant reply is valid (on-demand compaction page). A reply that ends
    /// with a tool call with no result is refused by the rendering of the core before this.
    Summarized,
}

pub(crate) fn encode_messages(
    history: &RenderedHistory,
    native_platform: Option<&str>,
    last_assistant: LastAssistant,
) -> Result<EncodedMessages, ClientError> {
    let encoded = match native_block(history, native_platform) {
        Some(block) => with_native_block(history, block, last_assistant)?,
        None => {
            if last_assistant == LastAssistant::Refused
                && history
                    .messages()
                    .last()
                    .is_some_and(|message| message.role() == RenderedRole::Assistant)
            {
                return Err(last_is_assistant());
            }
            let values = history
                .messages()
                .iter()
                .map(message_value)
                .collect::<Result<_, _>>()?;
            EncodedMessages {
                values,
                carries_native_block: false,
            }
        }
    };
    Ok(encoded)
}

fn with_native_block(
    history: &RenderedHistory,
    block: Value,
    last_assistant: LastAssistant,
) -> Result<EncodedMessages, ClientError> {
    let messages = history.messages();
    let (first, rest) = messages
        .split_first()
        .ok_or_else(|| invalid("a native block needs a first message"))?;
    let others = first.parts().get(1..).unwrap_or_default();
    let mut values = Vec::with_capacity(messages.len().saturating_add(1));
    let mut rest = rest.iter();
    let mut lead = vec![block];
    if others.is_empty() {
        let mut ahead = rest.clone();
        if let Some(next) = ahead
            .next()
            .filter(|next| next.role() == RenderedRole::Assistant)
        {
            lead.extend(parts_values(next.parts())?);
            rest = ahead;
        }
        values.push(json!({"role": "assistant", "content": lead}));
    } else {
        values.push(json!({"role": "assistant", "content": lead}));
        values.push(json!({"role": "user", "content": parts_values(others)?}));
    }
    for message in rest {
        values.push(message_value(message)?);
    }
    let block_alone = values.len() == 1
        && values
            .first()
            .and_then(|message| message.get("content"))
            .and_then(Value::as_array)
            .is_some_and(|content| content.len() == 1);
    let ends_on_assistant = values
        .last()
        .and_then(|message| message.get("role"))
        .and_then(Value::as_str)
        == Some("assistant");
    if ends_on_assistant && !block_alone && last_assistant == LastAssistant::Refused {
        return Err(last_is_assistant());
    }
    Ok(EncodedMessages {
        values,
        carries_native_block: true,
    })
}

fn last_is_assistant() -> ClientError {
    invalid("the last message is an assistant message")
}

fn parts_values(parts: &[RenderedPart]) -> Result<Vec<Value>, ClientError> {
    parts.iter().map(part_value).collect()
}

fn message_value(message: &RenderedMessage) -> Result<Value, ClientError> {
    let role = match message.role() {
        RenderedRole::User => "user",
        RenderedRole::Assistant => "assistant",
    };
    Ok(json!({"role": role, "content": parts_values(message.parts())?}))
}
