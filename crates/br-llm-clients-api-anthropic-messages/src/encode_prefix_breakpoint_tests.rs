use br_llm_clients_core::{CacheRequirement, OutputMode, ReasoningLevel};
use serde_json::{Value, json};

use crate::test_fixtures::{body_of, dialect_with, request_with, settings, tool, user};
use crate::test_thread::assistant_text;
use crate::{AnthropicMessages, CacheTtl, MessagesOptions};

fn required(ttl: CacheTtl) -> AnthropicMessages {
    AnthropicMessages::with_options(
        &settings(ReasoningLevel::Off, CacheRequirement::Required, 1024),
        MessagesOptions::new().with_cache_ttl(ttl),
    )
}

fn markers(value: &Value) -> usize {
    value.to_string().matches("\"cache_control\"").count()
}

#[test]
fn given_a_system_prompt_and_the_cache_required_when_encoded_then_the_system_is_one_text_block_with_a_breakpoint()
 {
    for (ttl, marker) in [
        (CacheTtl::FiveMinutes, json!({"type": "ephemeral"})),
        (CacheTtl::OneHour, json!({"type": "ephemeral", "ttl": "1h"})),
    ] {
        let body = body_of(
            &required(ttl),
            &request_with(
                Some("rules"),
                vec![user("hello")],
                vec![],
                OutputMode::Plain,
            ),
        );
        assert_eq!(
            body["system"],
            json!([{"type": "text", "text": "rules", "cache_control": marker.clone()}])
        );
        assert_eq!(body["cache_control"], marker);
    }
}

#[test]
fn given_a_system_prompt_and_no_cache_when_encoded_then_the_system_is_the_plain_text_of_0_4() {
    let body = body_of(
        &dialect_with(ReasoningLevel::Off, CacheRequirement::NotRequired),
        &request_with(
            Some("rules"),
            vec![user("hello")],
            vec![],
            OutputMode::Plain,
        ),
    );
    assert_eq!(body["system"], json!("rules"));
    assert_eq!(markers(&body), 0);
}

#[test]
fn given_tools_and_no_system_prompt_when_encoded_then_the_last_tool_carries_the_breakpoint() {
    let body = body_of(
        &required(CacheTtl::FiveMinutes),
        &request_with(
            None,
            vec![user("hello")],
            vec![tool("first", "one", vec![]), tool("second", "two", vec![])],
            OutputMode::Plain,
        ),
    );
    assert!(body["tools"][0].get("cache_control").is_none());
    assert_eq!(
        body["tools"][1]["cache_control"],
        json!({"type": "ephemeral"})
    );
    assert!(body.get("system").is_none());
}

#[test]
fn given_no_system_prompt_and_no_tools_when_encoded_then_only_the_automatic_breakpoint_is_sent() {
    let body = body_of(
        &required(CacheTtl::FiveMinutes),
        &request_with(None, vec![user("hello")], vec![], OutputMode::Plain),
    );
    assert_eq!(markers(&body), 1);
    assert_eq!(body["cache_control"], json!({"type": "ephemeral"}));
}

#[test]
fn given_system_tools_and_a_closing_user_text_when_encoded_then_three_breakpoints_of_one_lifetime_are_sent()
 {
    let body = body_of(
        &required(CacheTtl::OneHour),
        &request_with(
            Some("rules"),
            vec![
                user("question"),
                assistant_text("answer"),
                user("summarize"),
            ],
            vec![tool("lookup", "finds", vec![])],
            OutputMode::Plain,
        ),
    );
    assert_eq!(markers(&body), 3, "{body}");
    let one_hour = json!({"type": "ephemeral", "ttl": "1h"});
    assert_eq!(body["system"][0]["cache_control"], one_hour);
    assert_eq!(body["messages"][1]["content"][0]["cache_control"], one_hour);
    assert_eq!(body["cache_control"], one_hour);
}
