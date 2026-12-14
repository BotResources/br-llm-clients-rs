use br_llm_clients_common_call::{DialectHooks, ErrorInfo};
use br_llm_clients_core::{CacheRequirement, Capabilities, ClientError};

use crate::hooks::MlxVlmHooks;
use crate::refine::refine;
use crate::test_support::settings;

const OVER_BUDGET: &str = r#"{"detail":"Request needs 9000 tokens (prompt 8000 + max_tokens 1000), but MAX_KV_SIZE is 8192."}"#;

fn hooks() -> MlxVlmHooks {
    MlxVlmHooks::new(
        settings(None, CacheRequirement::NotRequired),
        Capabilities::everything(),
    )
}

#[test]
fn given_a_server_error_body_when_its_words_are_read_then_they_are_its_detail() {
    assert_eq!(
        hooks().error_message(OVER_BUDGET, None).as_deref(),
        Some("Request needs 9000 tokens (prompt 8000 + max_tokens 1000), but MAX_KV_SIZE is 8192.")
    );
    assert_eq!(
        hooks()
            .error_message(OVER_BUDGET, Some("route words".to_owned()))
            .as_deref(),
        Some("route words")
    );
    for body in ["not json", r#"{"detail":[{"loc":["body"]}]}"#, "{}"] {
        assert_eq!(hooks().error_message(body, None), None, "{body}");
    }
}

#[test]
fn given_a_400_over_the_kv_size_when_refined_then_the_context_is_too_long_with_the_limit() {
    let info = ErrorInfo::new(OVER_BUDGET).with_status(400);
    assert_eq!(
        refine(&info),
        Some(ClientError::ContextTooLong {
            limit: Some(8192),
            detail: None
        })
    );
    assert_eq!(refine(&ErrorInfo::new(OVER_BUDGET).with_status(500)), None);
}
