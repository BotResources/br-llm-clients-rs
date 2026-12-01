use serde_json::Value;

/// The block types that accept `cache_control` (prompt caching page: text, images and documents,
/// tool use and tool results). Thinking blocks do not; redacted thinking and compaction blocks are
/// not listed, so they are passed over.
const MARKABLE: [&str; 5] = ["text", "image", "document", "tool_use", "tool_result"];

/// When the last message is a user message that ends with a text block, puts `cache` on the
/// nearest markable block before that text. That block is where the automatic breakpoint of
/// the previous request sat when this request is the previous one plus a closing user text,
/// so the request reads that entry at an explicit breakpoint instead of through the lookback
/// of the automatic one. Nothing is marked when no markable block comes before the text.
pub(crate) fn mark_before_last_user_text(messages: &mut [Value], cache: &Value) {
    let Some((last, earlier)) = messages.split_last_mut() else {
        return;
    };
    if last.get("role").and_then(Value::as_str) != Some("user") {
        return;
    }
    let Some(blocks) = last.get_mut("content").and_then(Value::as_array_mut) else {
        return;
    };
    let Some((closing, before)) = blocks.split_last_mut() else {
        return;
    };
    if kind(closing) != Some("text") {
        return;
    }
    let candidates = before.iter_mut().rev().chain(
        earlier
            .iter_mut()
            .rev()
            .filter_map(|message| message.get_mut("content").and_then(Value::as_array_mut))
            .flat_map(|blocks| blocks.iter_mut().rev()),
    );
    for block in candidates {
        if is_markable(block) {
            if let Some(fields) = block.as_object_mut() {
                fields.insert("cache_control".to_owned(), cache.clone());
            }
            return;
        }
    }
}

fn kind(block: &Value) -> Option<&str> {
    block.get("type").and_then(Value::as_str)
}

fn is_markable(block: &Value) -> bool {
    match kind(block) {
        Some("text") => block
            .get("text")
            .and_then(Value::as_str)
            .is_some_and(|text| !text.is_empty()),
        Some(kind) => MARKABLE.contains(&kind),
        None => false,
    }
}
