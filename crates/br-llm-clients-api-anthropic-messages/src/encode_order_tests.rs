use br_llm_clients_core::{
    CacheRequirement, ClientRequest, OutputMode, ParameterKind, ReasoningLevel,
};
use br_llm_messages::PlainText;
use serde_json::{Map, json};

use crate::test_fixtures::{encode, param, request_with, settings, tool, user, vertex};
use crate::test_thread::assistant_text;
use crate::{AnthropicMessages, MessagesOptions, ModelPlacement};

// The order of the members that the live matrix proved readable on every step of a tool loop
// (the `*_ordered` groups): the prompt prefix first (`tools`, `system`), the other members by
// name, the growing `messages` last.
const FULL_ORDER: [&str; 13] = [
    "tools",
    "system",
    "anthropic_version",
    "cache_control",
    "compaction",
    "max_tokens",
    "metadata",
    "model",
    "output_config",
    "stream",
    "thinking",
    "tool_choice",
    "messages",
];

fn every_member() -> AnthropicMessages {
    let mut extra = Map::new();
    extra.insert("metadata".to_owned(), json!({"user_id": "u", "a": 1}));
    AnthropicMessages::with_options(
        &settings(ReasoningLevel::Low, CacheRequirement::Required, 1024),
        MessagesOptions::new()
            .with_model_placement(ModelPlacement::Body)
            .with_version_placement(vertex())
            .with_native_compaction("anthropic")
            .with_extra_body(extra)
            .expect("extra body"),
    )
}

fn weather_request() -> ClientRequest {
    request_with(
        Some("rules"),
        vec![user("hello"), assistant_text("hi"), user("weather?")],
        vec![tool(
            "get_weather",
            "Gives the weather",
            vec![
                param("city", "The city", true, ParameterKind::String),
                param("days", "How many days", false, ParameterKind::Integer),
            ],
        )],
        OutputMode::Plain,
    )
}

fn raw(dialect: &AnthropicMessages, request: &ClientRequest) -> String {
    let encoded = encode(dialect, request).expect("an encoded request");
    String::from_utf8(encoded.body().to_vec()).expect("a UTF-8 body")
}

// The members of every object of a raw JSON text, in the order of the bytes, the outer object
// first. A small scanner: it reads only what the body holds (objects, arrays, strings, scalars).
fn objects_in_order(raw: &str) -> Vec<Vec<String>> {
    let mut done = Vec::new();
    let mut open: Vec<Option<Vec<String>>> = Vec::new();
    let mut chars = raw.chars().peekable();
    let mut expect_key = false;
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                open.push(Some(Vec::new()));
                expect_key = true;
            }
            '[' => open.push(None),
            '}' | ']' => {
                if let Some(Some(keys)) = open.pop() {
                    done.push(keys);
                }
                expect_key = false;
            }
            ',' => expect_key = matches!(open.last(), Some(Some(_))),
            '"' => {
                let mut text = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => {
                            text.push(c);
                            text.push(chars.next().expect("an escaped character"));
                        }
                        '"' => break,
                        other => text.push(other),
                    }
                }
                if expect_key {
                    if let Some(Some(keys)) = open.last_mut() {
                        keys.push(text);
                    }
                    expect_key = false;
                }
            }
            _ => {}
        }
    }
    done.reverse();
    done
}

#[test]
fn given_a_request_with_every_member_when_encoded_then_the_raw_members_come_in_the_fixed_order() {
    let request = weather_request().with_tool_calls_forbidden();
    let outer = objects_in_order(&raw(&every_member(), &request))
        .into_iter()
        .next()
        .expect("the outer object");
    let expected: Vec<&str> = FULL_ORDER
        .iter()
        .copied()
        .filter(|member| *member != "compaction")
        .collect();
    assert_eq!(outer, expected);
}

#[test]
fn given_a_native_compaction_request_when_encoded_then_the_raw_members_come_in_the_fixed_order() {
    let request = request_with(
        Some("rules"),
        vec![user("hello"), assistant_text("hi")],
        vec![tool("get_weather", "Gives the weather", vec![])],
        OutputMode::Plain,
    )
    .with_compaction(PlainText::new("Keep the names.").expect("instructions"))
    .expect("a compaction request");
    let outer = objects_in_order(&raw(&every_member(), &request))
        .into_iter()
        .next()
        .expect("the outer object");
    let expected: Vec<&str> = FULL_ORDER
        .iter()
        .copied()
        .filter(|member| *member != "tool_choice")
        .collect();
    assert_eq!(outer, expected);
}

#[test]
fn given_the_default_options_when_encoded_then_the_body_opens_on_the_tools_and_closes_on_the_messages()
 {
    let dialect = AnthropicMessages::with_options(
        &settings(ReasoningLevel::Low, CacheRequirement::Required, 1024),
        MessagesOptions::new(),
    );
    let text = raw(&dialect, &weather_request());
    assert!(text.starts_with("{\"tools\":[{"), "{text}");
    assert!(text.contains("}],\"system\":[{"), "{text}");
    assert!(
        text.ends_with("{\"text\":\"weather?\",\"type\":\"text\"}],\"role\":\"user\"}]}"),
        "{text}"
    );
}

#[test]
fn given_a_body_when_encoded_then_every_inner_object_writes_its_members_by_name() {
    let text = raw(
        &every_member(),
        &weather_request().with_tool_calls_forbidden(),
    );
    for keys in objects_in_order(&text).into_iter().skip(1) {
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "{text}");
    }
}

#[test]
fn given_a_body_when_encoded_then_it_is_the_compact_json_of_its_value() {
    let text = raw(&every_member(), &weather_request());
    let value: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(value.to_string().len(), text.len());
}

// The options of the Vertex client: no model in the body, the version in the body. The order
// stays the same; the members the client leaves out are only missing from it.
#[test]
fn given_the_options_of_the_vertex_client_when_encoded_then_the_raw_members_come_in_the_fixed_order()
 {
    let dialect = AnthropicMessages::with_options(
        &settings(ReasoningLevel::Low, CacheRequirement::Required, 1024),
        MessagesOptions::new()
            .with_model_placement(ModelPlacement::Omitted)
            .with_version_placement(vertex()),
    );
    let outer = objects_in_order(&raw(&dialect, &weather_request()))
        .into_iter()
        .next()
        .expect("the outer object");
    assert_eq!(
        outer,
        [
            "tools",
            "system",
            "anthropic_version",
            "cache_control",
            "max_tokens",
            "output_config",
            "stream",
            "thinking",
            "messages"
        ]
    );
}

fn outer_members(raw: &str) -> Vec<String> {
    objects_in_order(raw)
        .into_iter()
        .next()
        .expect("the outer object")
}

#[test]
fn given_a_request_without_tools_or_system_when_encoded_then_the_absent_members_are_only_missing() {
    let request = request_with(None, vec![user("hello")], Vec::new(), OutputMode::Plain);
    let dialect = AnthropicMessages::with_options(
        &settings(ReasoningLevel::Off, CacheRequirement::NotRequired, 1024),
        MessagesOptions::new(),
    );
    assert_eq!(
        outer_members(&raw(&dialect, &request)),
        ["max_tokens", "model", "stream", "thinking", "messages"]
    );
}

#[test]
fn given_an_extra_member_when_encoded_then_it_takes_its_place_by_name() {
    let mut extra = Map::new();
    extra.insert("temperature".to_owned(), json!(0.5));
    extra.insert("a_first".to_owned(), json!(true));
    let dialect = AnthropicMessages::with_options(
        &settings(ReasoningLevel::Off, CacheRequirement::NotRequired, 1024),
        MessagesOptions::new()
            .with_extra_body(extra)
            .expect("extra body"),
    );
    assert_eq!(
        outer_members(&raw(&dialect, &weather_request())),
        [
            "tools",
            "system",
            "a_first",
            "max_tokens",
            "model",
            "stream",
            "temperature",
            "thinking",
            "messages"
        ]
    );
}
