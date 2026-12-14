use br_llm_clients_common_call::DialectHooks;
use br_llm_clients_core::{
    CacheRequirement, Capabilities, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::hooks::VertexHooks;

const ARRAY_WRAPPED: &str = r#"[{"error":{"code":429,"message":"Quota exceeded for aiplatform.googleapis.com/online_prediction_requests_per_base_model.","status":"RESOURCE_EXHAUSTED"}}]"#;

fn hooks() -> VertexHooks {
    VertexHooks::new(
        Capabilities::everything(),
        ClientSettings::new(
            ModelName::new("claude-haiku-5-5").expect("model"),
            ReasoningLevel::Off,
            CacheRequirement::NotRequired,
            MaxOutputTokens::new(64).expect("max"),
        ),
    )
}

#[test]
fn given_an_array_wrapped_google_error_when_its_words_are_read_then_they_are_the_message_of_the_first_item()
 {
    assert_eq!(
        hooks().error_message(ARRAY_WRAPPED, None).as_deref(),
        Some(
            "Quota exceeded for aiplatform.googleapis.com/online_prediction_requests_per_base_model."
        )
    );
    assert_eq!(
        hooks().error_code(ARRAY_WRAPPED, None).as_deref(),
        Some("RESOURCE_EXHAUSTED")
    );
}

#[test]
fn given_a_message_read_by_the_anthropic_dialect_when_read_then_it_wins() {
    assert_eq!(
        hooks()
            .error_message(ARRAY_WRAPPED, Some("Overloaded".to_owned()))
            .as_deref(),
        Some("Overloaded")
    );
}

#[test]
fn given_a_body_without_a_google_message_when_read_then_there_are_no_words() {
    for body in [
        "not json",
        "[]",
        r#"[{"error":{"code":429}}]"#,
        r#"[{"error":"text"}]"#,
        r#"{"error":{"message":7}}"#,
    ] {
        assert_eq!(hooks().error_message(body, None), None, "{body}");
    }
}
