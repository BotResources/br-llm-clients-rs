use br_llm_clients_core::{CacheRequirement, OutputMode, ParameterKind, ReasoningLevel};
use br_llm_messages::{RuntimeToolCall, Turn, TurnEntry};
use serde_json::json;

use crate::test_fixtures::{encode, param, request_with, settings, tool, user};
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

// The raw bodies of the steps of the loop, with the same tools, system prompt and options.
fn loop_bodies() -> Vec<String> {
    let weather = tool(
        "get_weather",
        "Gives the weather",
        vec![param("city", "The city", true, ParameterKind::String)],
    );
    loop_requests()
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
        .collect()
}

const MESSAGES: &str = "\"messages\":[";

// The bytes of a raw body before its member `messages`.
fn before_messages(raw: &str) -> &str {
    &raw[..raw.find(MESSAGES).expect("a messages member")]
}

// The messages section of a raw body: the bytes after `"messages":[`, up to the `]}` that ends
// the body (`messages` is its last member).
fn messages_section(raw: &str) -> &str {
    let start = raw.find(MESSAGES).expect("a messages member") + MESSAGES.len();
    raw[start..]
        .strip_suffix("]}")
        .expect("messages close the body")
}

#[test]
fn given_the_steps_of_a_tool_loop_when_encoded_then_everything_before_the_messages_is_byte_identical()
 {
    let raws = loop_bodies();
    let first = before_messages(&raws[0]);
    assert!(first.starts_with("{\"tools\":["), "{first}");
    for raw in &raws {
        assert_eq!(before_messages(raw), first);
    }
}

#[test]
fn given_the_steps_of_a_tool_loop_when_encoded_then_the_messages_of_each_step_are_the_same_bytes_at_the_head_of_the_next()
 {
    let raws = loop_bodies();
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
fn given_the_steps_of_a_tool_loop_when_encoded_then_each_raw_body_without_its_closing_is_the_head_of_the_next()
 {
    let raws = loop_bodies();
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
