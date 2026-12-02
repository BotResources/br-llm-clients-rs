use br_llm_clients_core::{CacheRequirement, OutputMode, ParameterKind, ReasoningLevel};
use br_llm_messages::{PlainText, RuntimeToolCall, Turn, TurnEntry};
use serde_json::{Value, json};

use crate::test_fixtures::{encode, param, request_with, settings, tool, user};
use crate::test_thread::assistant_text;
use crate::test_thread::{
    call, call_block, calling, in_progress, result_of, results, signature, texts, thinking,
};
use crate::{AnthropicMessages, MessagesOptions};

fn required() -> AnthropicMessages {
    AnthropicMessages::with_options(
        &settings(ReasoningLevel::Low, CacheRequirement::Required, 1024),
        MessagesOptions::new(),
    )
}

fn step(think: &str, call: &RuntimeToolCall) -> Vec<TurnEntry> {
    vec![
        calling(vec![
            thinking(think, Some(signature(&format!("sig-{think}")))),
            call_block(call),
        ]),
        results(vec![result_of(call, texts(&["18 C"]), false)]),
    ]
}

// The requests of a tool loop of 3 calls: the first step, then one more round each time.
fn loop_requests() -> Vec<Vec<Turn>> {
    let calls: Vec<RuntimeToolCall> = ["Paris", "Lyon", "Nice"]
        .iter()
        .enumerate()
        .map(|(index, city)| {
            call(
                &format!("toolu_{index}"),
                "get_weather",
                json!({"city": city, "days": 2.50, "limit": 1e3, "nested": {"z": 1, "a": [1.0, -0.0]}}),
            )
        })
        .collect();
    let mut requests = vec![vec![user("task")]];
    let mut entries = Vec::new();
    for (index, call) in calls.iter().enumerate() {
        entries.extend(step(&format!("t{index}"), call));
        requests.push(vec![user("task"), in_progress(entries.clone())]);
    }
    requests
}

fn markers(value: &Value, path: &str, found: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                if name == "cache_control" {
                    found.push(path.to_owned());
                } else {
                    markers(member, &format!("{path}.{name}"), found);
                }
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                markers(item, &format!("{path}[{index}]"), found);
            }
        }
        _ => {}
    }
}

#[test]
fn given_the_steps_of_a_tool_loop_when_encoded_then_everything_before_the_messages_is_byte_identical()
 {
    let weather = tool(
        "get_weather",
        "Gives the weather",
        vec![param("city", "The city", true, ParameterKind::String)],
    );
    let encoded: Vec<_> = loop_requests()
        .into_iter()
        .map(|turns| {
            encode(
                &required(),
                &request_with(
                    Some("rules"),
                    turns,
                    vec![weather.clone()],
                    OutputMode::Plain,
                ),
            )
            .expect("an encoded request")
        })
        .collect();
    let bodies: Vec<Value> = encoded
        .iter()
        .map(|request| serde_json::from_slice(request.body()).expect("a JSON body"))
        .collect();
    let first = &bodies[0];
    for (request, body) in encoded.iter().zip(&bodies) {
        for member in [
            "tools",
            "system",
            "thinking",
            "output_config",
            "cache_control",
        ] {
            assert_eq!(
                body[member].to_string(),
                first[member].to_string(),
                "{member}"
            );
        }
        assert_eq!(request.headers(), encoded[0].headers());
        assert!(
            request
                .headers()
                .iter()
                .all(|(name, _)| name != "anthropic-beta")
        );
        let mut found = Vec::new();
        markers(body, "", &mut found);
        assert_eq!(found, vec!["", ".system[0]"]);
    }
    let messages = |body: &Value| body["messages"].as_array().expect("messages").clone();
    for pair in bodies.windows(2) {
        let (before, after) = (messages(&pair[0]), messages(&pair[1]));
        assert_eq!(after[..before.len() - 1], before[..before.len() - 1]);
    }
}

// The messages section of a raw body: the bytes after `"messages":[`, up to the `]}` that ends
// the body (`messages` is its last member).
fn messages_section(raw: &str) -> &str {
    let start = raw.find("\"messages\":[").expect("a messages member") + "\"messages\":[".len();
    raw[start..]
        .strip_suffix("]}")
        .expect("messages close the body")
}

#[test]
fn given_the_steps_of_a_tool_loop_when_encoded_then_the_messages_of_each_step_are_the_same_bytes_at_the_head_of_the_next()
 {
    let weather = tool(
        "get_weather",
        "Gives the weather",
        vec![param("city", "The city", true, ParameterKind::String)],
    );
    let raws: Vec<String> = loop_requests()
        .into_iter()
        .map(|turns| {
            let request = encode(
                &required(),
                &request_with(
                    Some("rules"),
                    turns,
                    vec![weather.clone()],
                    OutputMode::Plain,
                ),
            )
            .expect("an encoded request");
            String::from_utf8(request.body().to_vec()).expect("a UTF-8 body")
        })
        .collect();
    for pair in raws.windows(2) {
        let before = messages_section(&pair[0]);
        let after = messages_section(&pair[1]);
        assert!(
            after.starts_with(&format!("{before},{{")),
            "step N:   {before}\nstep N+1: {after}"
        );
    }
}

#[test]
fn given_the_steps_of_a_tool_loop_when_encoded_then_the_body_of_a_step_without_its_closing_brackets_is_a_byte_prefix_of_the_next()
 {
    let weather = tool(
        "get_weather",
        "Gives the weather",
        vec![param("city", "The city", true, ParameterKind::String)],
    );
    let raws: Vec<String> = loop_requests()
        .into_iter()
        .map(|turns| {
            let request = encode(
                &required(),
                &request_with(
                    Some("rules"),
                    turns,
                    vec![weather.clone()],
                    OutputMode::Plain,
                ),
            )
            .expect("an encoded request");
            String::from_utf8(request.body().to_vec()).expect("a UTF-8 body")
        })
        .collect();
    for pair in raws.windows(2) {
        let head = pair[0].strip_suffix("]}").expect("messages close the body");
        assert!(
            pair[1].starts_with(&format!("{head},{{")),
            "step N:   {}\nstep N+1: {}",
            pair[0],
            pair[1]
        );
    }
}

fn not_required() -> AnthropicMessages {
    AnthropicMessages::with_options(
        &settings(ReasoningLevel::Low, CacheRequirement::NotRequired, 1024),
        MessagesOptions::new(),
    )
}

fn raw_body(dialect: &AnthropicMessages, request: &br_llm_clients_core::ClientRequest) -> String {
    let encoded = encode(dialect, request).expect("an encoded request");
    String::from_utf8(encoded.body().to_vec()).expect("a UTF-8 body")
}

fn weather() -> br_llm_clients_core::ToolSpec {
    tool(
        "get_weather",
        "Gives the weather",
        vec![param("city", "The city", true, ParameterKind::String)],
    )
}

// The first exception of the intent: the next call adds a part to the last message (a closing
// user text after the tool results), so the encoded messages of the call are not its head. The
// messages before the last one still are. The cache is not required: no marker moves.
#[test]
fn given_a_closing_user_text_added_to_the_last_message_when_encoded_then_the_messages_of_the_step_are_not_the_head_of_the_next()
 {
    let paris = call("toolu_0", "get_weather", json!({"city": "Paris"}));
    let turns = vec![user("task"), in_progress(step("t0", &paris))];
    let step_request = request_with(Some("rules"), turns, vec![weather()], OutputMode::Plain);
    let summary = step_request
        .clone()
        .with_last_user_text(PlainText::new("Summarize.").expect("a text"))
        .expect("a summary request");
    let before = raw_body(&not_required(), &step_request);
    let after = raw_body(&not_required(), &summary);
    let (before, after) = (messages_section(&before), messages_section(&after));
    assert!(!after.starts_with(&format!("{before},{{")), "{after}");
    let last = before
        .rfind(",{\"content\":[{\"content\"")
        .expect("the tool result message");
    assert!(after.starts_with(&before[..last]), "{after}");
}

// The second exception of the intent: the marker before a closing user text is written inside an
// earlier block. A call that ends with a user text marks the assistant text before it; the next
// call, which ends with tool results, does not, so the messages of the call are not its head
// until that marker is taken out.
#[test]
fn given_a_call_with_the_marker_before_a_closing_user_text_when_the_next_call_ends_with_tool_results_then_only_that_marker_breaks_the_head()
 {
    let paris = call("toolu_0", "get_weather", json!({"city": "Paris"}));
    let asked = vec![user("hello"), assistant_text("hi"), user("weather?")];
    let mut grown = asked.clone();
    grown.push(in_progress(step("t0", &paris)));
    let before = raw_body(
        &required(),
        &request_with(Some("rules"), asked, vec![weather()], OutputMode::Plain),
    );
    let after = raw_body(
        &required(),
        &request_with(Some("rules"), grown, vec![weather()], OutputMode::Plain),
    );
    let (before, after) = (messages_section(&before), messages_section(&after));
    let marker = "\"cache_control\":{\"type\":\"ephemeral\"},";
    assert_eq!(before.matches(marker).count(), 1, "{before}");
    assert!(!after.starts_with(&format!("{before},{{")), "{after}");
    let unmarked = before.replacen(marker, "", 1);
    assert!(after.starts_with(&format!("{unmarked},{{")), "{after}");
}
