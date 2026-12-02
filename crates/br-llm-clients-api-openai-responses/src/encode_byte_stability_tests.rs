use br_llm_clients_core::{ClientRequest, OutputMode, ParameterKind, ReasoningLevel};
use br_llm_messages::{ContentBlock, Turn};

use crate::test_history::{call, reply, response, result_of, say};
use crate::test_requests::{dialect_with, encoded, parameter, request_with, tool};
use crate::{Options, ToolBanParameter};

const SYSTEM: &str = "Use the tool. Never guess.";

// Three steps of one tool loop: the reply turn grows by one call and one result at each step.
fn loop_steps() -> Vec<ClientRequest> {
    let first = call(Some("call_1"), "lookup", "{\"q\":\"a\"}");
    let second = call(Some("call_2"), "lookup", "{\"q\":\"b\"}");
    let one = |entries| vec![say("go"), reply(entries)];
    let step_one = vec![say("go")];
    let step_two = one(vec![
        response(vec![ContentBlock::RuntimeToolCall(first.clone())]),
        crate::test_history::results(vec![result_of(&first, vec![], false)]),
    ]);
    let step_three = one(vec![
        response(vec![ContentBlock::RuntimeToolCall(first.clone())]),
        crate::test_history::results(vec![result_of(&first, vec![], false)]),
        response(vec![ContentBlock::RuntimeToolCall(second.clone())]),
        crate::test_history::results(vec![result_of(&second, vec![], false)]),
    ]);
    [step_one, step_two, step_three]
        .into_iter()
        .map(|turns: Vec<Turn>| {
            request_with(
                Some(SYSTEM),
                turns,
                vec![tool(
                    "lookup",
                    "finds",
                    vec![parameter("q", "query", true, ParameterKind::String)],
                )],
                OutputMode::Plain,
            )
        })
        .collect()
}

fn body_text(options: Options, request: &ClientRequest) -> String {
    let encoded = encoded(&dialect_with(ReasoningLevel::Off, options), request).expect("encoded");
    String::from_utf8(encoded.body().to_vec()).expect("utf-8")
}

/// The bytes before the input array, the bytes of the array without its closing `]`, and the
/// bytes after the array.
fn split(body: &str) -> (&str, &str, &str) {
    let start = body.find("\"input\":[").expect("an input member") + "\"input\":[".len();
    let value: serde_json::Value = serde_json::from_str(body).expect("json");
    let array = serde_json::to_string(&value["input"]).expect("array");
    let end = start - 1 + array.len();
    assert_eq!(
        &body[start - 1..end],
        array,
        "the array is written compactly"
    );
    (&body[..start], &body[start..end - 1], &body[end..])
}

#[test]
fn given_the_same_request_when_encoded_twice_then_the_bytes_are_the_same() {
    let request = loop_steps().remove(2);
    assert_eq!(
        body_text(Options::default(), &request),
        body_text(Options::default(), &request)
    );
}

#[test]
fn given_the_steps_of_a_tool_loop_when_encoded_then_each_input_is_a_byte_prefix_of_the_next_and_the_rest_of_the_body_is_the_same()
 {
    let steps = loop_steps();
    let bodies: Vec<String> = steps
        .iter()
        .map(|request| body_text(Options::default(), request))
        .collect();
    for pair in bodies.windows(2) {
        let (head_a, items_a, tail_a) = split(&pair[0]);
        let (head_b, items_b, tail_b) = split(&pair[1]);
        assert_eq!(head_a, head_b, "the bytes before the input are the same");
        assert!(
            items_b.starts_with(items_a),
            "the earlier items are a byte prefix of the later ones"
        );
        assert_eq!(tail_a, tail_b, "the bytes after the input are the same");
    }
}

#[test]
fn given_the_ban_when_encoded_then_the_bytes_before_the_input_and_the_input_are_those_of_the_step_without_it()
 {
    let step = loop_steps().remove(1);
    let free = body_text(Options::default(), &step);
    let banned = body_text(
        Options::default(),
        &step.clone().with_tool_calls_forbidden(),
    );
    let (head_a, items_a, _) = split(&free);
    let (head_b, items_b, _) = split(&banned);
    assert_eq!(head_a, head_b);
    assert_eq!(items_a, items_b);
    assert!(banned.contains("\"tool_choice\":\"none\""));
    assert!(!free.contains("tool_choice"));
}

#[test]
fn given_the_ban_parameter_omitted_when_encoded_then_the_body_is_the_one_without_the_ban() {
    let step = loop_steps().remove(1);
    let options = Options {
        tool_ban_parameter: ToolBanParameter::Omitted,
        ..Options::default()
    };
    assert_eq!(
        body_text(options, &step.clone().with_tool_calls_forbidden()),
        body_text(Options::default(), &step)
    );
}

#[test]
fn given_a_request_when_encoded_then_the_members_are_written_in_the_order_of_their_names() {
    // The body is a `serde_json::Map`: with the default features of `serde_json` it is ordered
    // by name (`input` before `instructions` and `tools`); a build that enables `preserve_order`
    // gives insertion order. Both are stable from step to step; this test records the first.
    let body = body_text(Options::default(), &loop_steps().remove(0));
    let value: serde_json::Value = serde_json::from_str(&body).expect("json");
    let keys: Vec<&String> = value.as_object().expect("object").keys().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
    assert!(body.starts_with("{\"input\":["));
}
