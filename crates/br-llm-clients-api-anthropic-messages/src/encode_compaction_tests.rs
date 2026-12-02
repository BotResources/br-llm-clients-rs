use br_llm_clients_core::{ClientError, ClientRequest, OutputMode};
use br_llm_messages::PlainText;
use serde_json::{Value, json};

use crate::test_compaction::*;
use crate::test_fixtures::*;
use crate::test_thread::{assistant_text, signature};
use crate::{AnthropicMessages, MessagesOptions};

const BETA: (&str, &str) = ("anthropic-beta", "compact-2026-09-04");

fn native(platform: &str) -> AnthropicMessages {
    dialect_options(MessagesOptions::new().with_native_compaction(platform))
}

fn headers_of(dialect: &AnthropicMessages, request: &ClientRequest) -> Vec<(String, String)> {
    encode(dialect, request)
        .expect("encoded")
        .headers()
        .to_vec()
}

fn has_beta(headers: &[(String, String)]) -> bool {
    headers
        .iter()
        .any(|(name, value)| name == BETA.0 && value == BETA.1)
}

fn native_block() -> Value {
    json!({"type": "compaction", "content": SUMMARY, "signature": SIGNATURE})
}

fn text_form() -> Value {
    json!({"type": "text", "text": summary_text()})
}

#[test]
fn given_the_default_options_and_a_native_entry_when_encoded_then_the_summary_is_user_text_and_no_beta()
 {
    let request = request(checkpoint(native_entry("anthropic"), vec![]));
    let dialect = dialect();
    assert_eq!(
        body_of(&dialect, &request)["messages"],
        json!([{"role": "user", "content": [text_form()]}])
    );
    assert!(!has_beta(&headers_of(&dialect, &request)));
}

#[test]
fn given_the_platform_and_an_entry_of_that_platform_when_encoded_then_the_native_block_opens_an_assistant_message()
 {
    let request = request(checkpoint(native_entry("anthropic"), vec![user("go on")]));
    let dialect = native("anthropic");
    assert_eq!(
        body_of(&dialect, &request)["messages"],
        json!([
            {"role": "assistant", "content": [native_block()]},
            {"role": "user", "content": [{"type": "text", "text": "go on"}]},
        ])
    );
    assert!(has_beta(&headers_of(&dialect, &request)));
}

#[test]
fn given_the_entry_alone_when_encoded_natively_then_one_assistant_message_holds_the_block_and_it_is_not_refused()
 {
    let request = request(checkpoint(native_entry("anthropic"), vec![]));
    assert_eq!(
        body_of(&native("anthropic"), &request)["messages"],
        json!([{"role": "assistant", "content": [native_block()]}])
    );
}

#[test]
fn given_the_entry_alone_in_its_message_and_an_assistant_message_next_when_encoded_then_the_block_heads_that_message()
 {
    let request = request(checkpoint(
        native_entry("anthropic"),
        vec![assistant_text("an answer"), user("next")],
    ));
    assert_eq!(
        body_of(&native("anthropic"), &request)["messages"],
        json!([
            {"role": "assistant", "content": [native_block(), {"type": "text", "text": "an answer"}]},
            {"role": "user", "content": [{"type": "text", "text": "next"}]},
        ])
    );
}

#[test]
fn given_the_block_and_a_last_assistant_message_when_encoded_then_it_is_a_prefill_and_refused() {
    let request = request(checkpoint(
        native_entry("anthropic"),
        vec![assistant_text("an answer")],
    ));
    assert!(matches!(
        refusal_of(&native("anthropic"), &request),
        ClientError::InvalidMessages { .. }
    ));
}

#[test]
fn given_an_entry_that_does_not_fit_when_encoded_natively_then_the_text_form_is_sent_with_no_beta()
{
    let cases = [
        ("another platform", native_entry("aws-bedrock")),
        ("no producer", entry(Some(native_replay()), None)),
        ("no replay", entry(None, Some(producer("anthropic")))),
        (
            "replay of the thinking format",
            entry(Some(signature(SIGNATURE)), Some(producer("anthropic"))),
        ),
    ];
    for (case, compaction) in cases {
        let request = request(checkpoint(compaction, vec![user("go on")]));
        let dialect = native("anthropic");
        assert_eq!(
            body_of(&dialect, &request)["messages"],
            json!([{"role": "user", "content": [text_form(), {"type": "text", "text": "go on"}]}]),
            "{case}"
        );
        assert!(!has_beta(&headers_of(&dialect, &request)), "{case}");
    }
}

fn compaction_request(turns: Vec<br_llm_messages::Turn>) -> (ClientRequest, ClientRequest) {
    let plain = request_with(
        Some("be brief"),
        turns,
        vec![tool("weather", "", vec![])],
        OutputMode::Plain,
    );
    let asking = plain
        .clone()
        .with_compaction(PlainText::new("Keep the remaining work.").expect("instructions"))
        .expect("a compaction request");
    (plain, asking)
}

#[test]
fn given_compaction_instructions_and_the_platform_when_encoded_then_the_body_asks_for_a_summary_with_the_beta()
 {
    let (plain, asking) = compaction_request(vec![user("hello")]);
    let dialect = native("anthropic");
    let mut body = body_of(&dialect, &asking);
    assert_eq!(
        body["compaction"],
        json!({"type": "summarize", "instructions": "Keep the remaining work."})
    );
    body.as_object_mut().expect("object").remove("compaction");
    assert_eq!(body, body_of(&dialect, &plain));
    assert!(has_beta(&headers_of(&dialect, &asking)));
}

#[test]
fn given_compaction_instructions_without_the_platform_when_encoded_then_compaction_is_not_supported()
 {
    let (_, asking) = compaction_request(vec![user("hello")]);
    assert_eq!(
        refusal_of(&dialect(), &asking),
        ClientError::CompactionNotSupported
    );
}

#[test]
fn given_a_request_without_compaction_when_encoded_with_the_platform_then_the_body_and_headers_are_those_of_the_default()
 {
    let request = request_with(
        Some("be brief"),
        vec![user("hello")],
        vec![tool("weather", "", vec![])],
        OutputMode::Plain,
    );
    assert_eq!(
        body_of(&native("anthropic"), &request),
        body_of(&dialect(), &request)
    );
    assert_eq!(
        headers_of(&native("anthropic"), &request),
        headers_of(&dialect(), &request)
    );
}

#[test]
fn given_an_entry_in_the_text_form_when_encoded_then_the_summary_is_framed_and_the_native_block_is_not()
 {
    let text = summary_text();
    assert!(text.contains("<conversation_summary>"), "{text}");
    assert!(text.ends_with("</conversation_summary>"), "{text}");
    assert_ne!(text, SUMMARY);
    assert_eq!(native_block()["content"], json!(SUMMARY));
}
