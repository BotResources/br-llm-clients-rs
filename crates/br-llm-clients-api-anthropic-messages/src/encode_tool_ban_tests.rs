use br_llm_clients_core::{ClientRequest, OutputMode};
use serde_json::{Map, json};

use crate::test_fixtures::*;
use crate::{MessagesOptions, ToolBanParameter};

fn with_tools() -> ClientRequest {
    request_with(
        Some("be brief"),
        vec![user("hello")],
        vec![tool("weather", "", vec![])],
        OutputMode::Plain,
    )
}

#[test]
fn given_tools_and_the_ban_when_encoded_then_tool_choice_is_none_and_every_other_member_is_unchanged()
 {
    let plain = with_tools();
    let banned = plain.clone().with_tool_calls_forbidden();
    let mut body = body_of(&dialect(), &banned);
    assert_eq!(body["tool_choice"], json!({"type": "none"}));
    body.as_object_mut().expect("object").remove("tool_choice");
    assert_eq!(body, body_of(&dialect(), &plain));
}

#[test]
fn given_the_ban_and_no_tool_when_encoded_then_no_tool_choice_is_sent() {
    let banned = request(vec![user("hello")]).with_tool_calls_forbidden();
    assert!(body_of(&dialect(), &banned).get("tool_choice").is_none());
}

#[test]
fn given_the_ban_parameter_omitted_when_encoded_then_no_tool_choice_is_sent() {
    let dialect =
        dialect_options(MessagesOptions::new().with_tool_ban_parameter(ToolBanParameter::Omitted));
    let banned = with_tools().with_tool_calls_forbidden();
    assert_eq!(body_of(&dialect, &banned), body_of(&dialect, &with_tools()));
}

#[test]
fn given_an_extra_body_with_tool_choice_when_encoded_with_the_ban_then_the_member_of_the_caller_is_sent()
 {
    let mut extra = Map::new();
    extra.insert("tool_choice".to_owned(), json!({"type": "auto"}));
    let dialect = dialect_options(
        MessagesOptions::new()
            .with_extra_body(extra)
            .expect("options"),
    );
    let banned = with_tools().with_tool_calls_forbidden();
    assert_eq!(
        body_of(&dialect, &banned)["tool_choice"],
        json!({"type": "auto"})
    );
}

#[test]
fn given_the_default_options_when_read_then_the_ban_parameter_is_sent() {
    assert_eq!(ToolBanParameter::default(), ToolBanParameter::Sent);
    let debug = format!(
        "{:?}",
        MessagesOptions::new()
            .with_native_compaction("anthropic")
            .with_tool_ban_parameter(ToolBanParameter::Omitted)
    );
    assert!(debug.contains("anthropic"), "{debug}");
    assert!(debug.contains("Omitted"), "{debug}");
}
