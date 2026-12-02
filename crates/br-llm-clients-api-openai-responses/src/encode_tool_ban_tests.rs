use br_llm_clients_core::{ClientRequest, OutputMode, ParameterKind};
use serde_json::{Map, Value, json};

use crate::test_requests::{dialect_with, encode_body, parameter, request_with, tool, user_text};
use crate::{Options, ToolBanParameter};
use br_llm_clients_core::ReasoningLevel;

fn with_tool(ban: bool) -> ClientRequest {
    let request = request_with(
        None,
        vec![user_text("go")],
        vec![tool(
            "lookup",
            "finds",
            vec![parameter("q", "query", true, ParameterKind::String)],
        )],
        OutputMode::Plain,
    );
    if ban {
        request.with_tool_calls_forbidden()
    } else {
        request
    }
}

fn body(request: &ClientRequest, options: Options) -> Value {
    encode_body(&dialect_with(ReasoningLevel::Off, options), request).expect("encoded")
}

#[test]
fn given_the_ban_and_a_tool_when_encoded_then_tool_choice_is_none_and_the_rest_is_the_same() {
    let banned = body(&with_tool(true), Options::default());
    let free = body(&with_tool(false), Options::default());
    assert_eq!(banned["tool_choice"], json!("none"));
    assert!(free.get("tool_choice").is_none());
    let mut rest = banned.as_object().cloned().expect("object");
    rest.remove("tool_choice");
    assert_eq!(Value::Object(rest), free);
}

#[test]
fn given_the_ban_and_no_tool_when_encoded_then_no_tool_choice() {
    let request = request_with(None, vec![user_text("go")], vec![], OutputMode::Plain)
        .with_tool_calls_forbidden();
    assert!(
        body(&request, Options::default())
            .get("tool_choice")
            .is_none()
    );
}

#[test]
fn given_the_parameter_omitted_when_the_ban_is_asked_then_no_tool_choice() {
    let options = Options {
        tool_ban_parameter: ToolBanParameter::Omitted,
        ..Options::default()
    };
    assert!(body(&with_tool(true), options).get("tool_choice").is_none());
}

#[test]
fn given_an_extra_body_with_tool_choice_when_the_ban_is_asked_then_the_callers_member_is_sent() {
    let mut extra = Map::new();
    extra.insert("tool_choice".to_owned(), json!("auto"));
    let options = Options::default().with_extra_body(extra).expect("allowed");
    assert_eq!(
        body(&with_tool(true), options)["tool_choice"],
        json!("auto")
    );
}

#[test]
fn given_the_default_options_then_the_tool_ban_parameter_is_sent() {
    assert_eq!(
        Options::default().tool_ban_parameter,
        ToolBanParameter::Sent
    );
}
