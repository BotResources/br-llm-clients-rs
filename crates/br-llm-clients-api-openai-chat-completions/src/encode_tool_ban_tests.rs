use br_llm_clients_core::{ClientRequest, OutputMode, ParameterKind};
use serde_json::{Map, Value, json};

use crate::test_support::{dialect_for, encoded_body, options, parameter, request_with, tool};
use crate::test_thread::user;
use crate::{ReasoningLevel, ToolBanParameter};

fn with_tool(ban: bool) -> ClientRequest {
    let request = request_with(
        None,
        vec![user("go")],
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

fn without_tool() -> ClientRequest {
    request_with(None, vec![user("go")], vec![], OutputMode::Plain).with_tool_calls_forbidden()
}

fn body(request: &ClientRequest, options: crate::ChatCompletionsOptions) -> Value {
    encoded_body(&dialect_for(ReasoningLevel::Off, options), request)
}

#[test]
fn given_the_ban_and_a_tool_when_encoded_then_tool_choice_is_none_and_the_rest_is_the_same() {
    let banned = body(&with_tool(true), options());
    let free = body(&with_tool(false), options());
    assert_eq!(banned["tool_choice"], json!("none"));
    let mut rest = banned.as_object().cloned().expect("object");
    rest.remove("tool_choice");
    assert_eq!(Value::Object(rest), free);
    assert!(free.get("tool_choice").is_none());
}

#[test]
fn given_the_ban_and_no_tool_when_encoded_then_no_tool_choice() {
    assert!(
        body(&without_tool(), options())
            .get("tool_choice")
            .is_none()
    );
}

#[test]
fn given_the_parameter_omitted_when_the_ban_is_asked_then_no_tool_choice() {
    let opts = options().with_tool_ban_parameter(ToolBanParameter::Omitted);
    assert!(body(&with_tool(true), opts).get("tool_choice").is_none());
}

#[test]
fn given_the_default_options_when_the_ban_is_asked_then_the_parameter_is_sent() {
    assert_eq!(
        body(&with_tool(true), options())["tool_choice"],
        json!("none")
    );
}

#[test]
fn given_an_extra_body_with_tool_choice_when_the_ban_is_asked_then_the_callers_member_is_sent_as_written()
 {
    let mut extra = Map::new();
    extra.insert("tool_choice".to_owned(), json!("auto"));
    let opts = options().with_extra_body(extra);
    assert_eq!(body(&with_tool(true), opts)["tool_choice"], json!("auto"));
}

#[test]
fn given_no_ban_when_encoded_then_the_body_has_no_tool_choice() {
    assert!(
        body(&with_tool(false), options())
            .get("tool_choice")
            .is_none()
    );
}
