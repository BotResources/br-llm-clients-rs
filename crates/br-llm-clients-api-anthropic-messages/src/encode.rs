use br_llm_clients_common_call::EncodedRequest;
use br_llm_clients_core::{ClientError, ClientRequest, OutputMode, RenderedHistory};
use serde_json::{Map, Value, json};

use crate::encode_messages::{LastAssistant, encode_messages};
use crate::encode_order::body_bytes;
pub(crate) use crate::encode_settings::EncodeSettings;
use crate::encode_settings::{cache_control, thinking};
use crate::encode_shared_breakpoint::mark_before_last_user_text;
use crate::encode_tools::{structured_format, tool_values};
use crate::options::VersionPlacement;
use crate::tool_ban::ToolBanParameter;

const API_VERSION: &str = "2023-06-01";
const BETA_HEADER: &str = "anthropic-beta";
const COMPACTION_BETA: &str = "compact-2026-09-04";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompactionForm {
    NativeWhenFit,
    TextOnly,
}

pub(crate) struct Encoded {
    pub(crate) request: EncodedRequest,
    pub(crate) carries_native_block: bool,
}

/// Puts `cache` on the last tool definition: with no system prompt, it closes the part of the
/// prefix that every call of the conversation shares.
fn mark_last_tool(tools: &mut [Value], cache: &Value) {
    if let Some(Value::Object(tool)) = tools.last_mut() {
        tool.insert("cache_control".to_owned(), cache.clone());
    }
}

pub(crate) fn encode(
    settings: &EncodeSettings,
    request: &ClientRequest,
    history: &RenderedHistory,
    form: CompactionForm,
) -> Result<Encoded, ClientError> {
    let options = settings.options();
    let native_platform = match form {
        CompactionForm::NativeWhenFit => options.native_compaction(),
        CompactionForm::TextOnly => None,
    };
    if request.compaction_instructions().is_some() && options.native_compaction().is_none() {
        return Err(ClientError::CompactionNotSupported);
    }
    let thinking = thinking(settings.reasoning())?;
    let cache = cache_control(settings.cache(), settings.options().cache_ttl())?;
    if matches!(request.output(), OutputMode::Structured(_)) && !request.tools().is_empty() {
        return Err(ClientError::StructuredOutputWithToolsNotSupported);
    }
    let last_assistant = if request.compaction_instructions().is_some() {
        LastAssistant::Summarized
    } else {
        LastAssistant::Refused
    };
    let mut messages = encode_messages(history, native_platform, last_assistant)?;
    if let Some(cache) = &cache {
        mark_before_last_user_text(&mut messages.values, cache);
    }
    let tools = tool_values(request.tools())?;
    let format = structured_format(request.output())?;

    let mut body = Map::new();
    if options.model().writes_model() {
        body.insert("model".to_owned(), json!(settings.model()));
    }
    body.insert("max_tokens".to_owned(), json!(settings.max_tokens().get()));
    body.insert("stream".to_owned(), Value::Bool(true));
    body.insert("messages".to_owned(), Value::Array(messages.values));
    let mut tools = tools;
    match (request.system(), &cache) {
        (Some(system), Some(cache)) => {
            body.insert(
                "system".to_owned(),
                json!([{"type": "text", "text": system.as_str(), "cache_control": cache}]),
            );
        }
        (Some(system), None) => {
            body.insert("system".to_owned(), json!(system.as_str()));
        }
        (None, Some(cache)) => mark_last_tool(&mut tools, cache),
        (None, None) => {}
    }
    let bans_tools = request.tool_calls_forbidden()
        && !tools.is_empty()
        && options.tool_ban() == ToolBanParameter::Sent
        && !options.extra_body().contains_key("tool_choice");
    if !tools.is_empty() {
        body.insert("tools".to_owned(), Value::Array(tools));
    }
    if bans_tools {
        body.insert("tool_choice".to_owned(), json!({"type": "none"}));
    }
    body.insert("thinking".to_owned(), thinking.field);
    let mut output_config = Map::new();
    if let Some(effort) = thinking.effort {
        output_config.insert("effort".to_owned(), json!(effort));
    }
    if let Some(format) = format {
        output_config.insert("format".to_owned(), format);
    }
    if !output_config.is_empty() {
        body.insert("output_config".to_owned(), Value::Object(output_config));
    }
    if let Some(cache) = cache {
        body.insert("cache_control".to_owned(), cache);
    }
    if let Some(instructions) = request.compaction_instructions() {
        body.insert(
            "compaction".to_owned(),
            json!({"type": "summarize", "instructions": instructions.as_str()}),
        );
    }
    if let VersionPlacement::Body(version) = options.version() {
        body.insert("anthropic_version".to_owned(), json!(version));
    }
    for (member, value) in options.extra_body() {
        body.insert(member.clone(), value.clone());
    }
    let encoded =
        EncodedRequest::new(body_bytes(&body)).with_header("content-type", "application/json");
    let encoded = match options.version() {
        VersionPlacement::Header => encoded.with_header("anthropic-version", API_VERSION),
        VersionPlacement::Body(_) => encoded,
    };
    let encoded = if messages.carries_native_block || request.compaction_instructions().is_some() {
        encoded.with_header(BETA_HEADER, COMPACTION_BETA)
    } else {
        encoded
    };
    Ok(Encoded {
        request: encoded,
        carries_native_block: messages.carries_native_block,
    })
}
