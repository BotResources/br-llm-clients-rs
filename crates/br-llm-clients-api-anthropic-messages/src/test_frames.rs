pub(crate) fn message_start() -> String {
    r#"event: message_start
data: {"type":"message_start","message":{"id":"msg_1","model":"claude-test-model","usage":{"input_tokens":10,"output_tokens":2}}}

"#
    .to_owned()
}

pub(crate) fn frame(event: &str, data: &str) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

pub(crate) fn finish(stop_reason: Option<&str>) -> String {
    let reason = stop_reason.map_or("null".to_owned(), |reason| format!("\"{reason}\""));
    frame(
        "message_delta",
        &format!(
            r#"{{"type":"message_delta","delta":{{"stop_reason":{reason}}},"usage":{{"output_tokens":9}}}}"#
        ),
    ) + &frame("message_stop", r#"{"type":"message_stop"}"#)
}

pub(crate) fn text_block(text: &str, closed: bool) -> String {
    let text = serde_json::to_string(text).expect("json");
    let mut stream = frame(
        "content_block_start",
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
    );
    stream += &frame(
        "content_block_delta",
        &format!(
            r#"{{"type":"content_block_delta","index":0,"delta":{{"type":"text_delta","text":{text}}}}}"#
        ),
    );
    if closed {
        stream += &frame(
            "content_block_stop",
            r#"{"type":"content_block_stop","index":0}"#,
        );
    }
    stream
}

pub(crate) fn tool_block(partial: Option<&str>, closed: bool) -> String {
    let mut stream = frame(
        "content_block_start",
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":"toolu_1","name":"ping","input":{}}}"#,
    );
    if let Some(partial) = partial {
        let partial = serde_json::to_string(partial).expect("json");
        stream += &frame(
            "content_block_delta",
            &format!(
                r#"{{"type":"content_block_delta","index":0,"delta":{{"type":"input_json_delta","partial_json":{partial}}}}}"#
            ),
        );
    }
    if closed {
        stream += &frame(
            "content_block_stop",
            r#"{"type":"content_block_stop","index":0}"#,
        );
    }
    stream
}

// The final message_delta of a reply with the given stop_details (raw JSON), then
// message_stop.
pub(crate) fn finish_with_details(stop_reason: &str, stop_details: &str) -> String {
    frame(
        "message_delta",
        &format!(
            r#"{{"type":"message_delta","delta":{{"stop_reason":"{stop_reason}","stop_sequence":null,"stop_details":{stop_details}}},"usage":{{"output_tokens":9}}}}"#
        ),
    ) + &frame("message_stop", r#"{"type":"message_stop"}"#)
}
