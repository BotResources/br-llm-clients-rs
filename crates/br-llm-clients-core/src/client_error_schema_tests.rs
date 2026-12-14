use serde_json::json;

use crate::{CallOutcome, ClientError};

fn stored(schema: &str, error: serde_json::Value) -> serde_json::Value {
    json!({
        "schema": schema,
        "report": {"total_duration": {"secs": 1, "nanos": 0}},
        "result": {"status": "failure", "error": error}
    })
}

fn refusal(schema: &str, error: serde_json::Value) -> String {
    serde_json::from_value::<CallOutcome>(stored(schema, error))
        .unwrap_err()
        .to_string()
}

#[test]
fn given_an_outcome_holding_detail_when_stored_then_it_carries_the_schema_4() {
    let outcome = serde_json::to_value(CallOutcome::failure(
        crate::CallReport::new(std::time::Duration::from_secs(1)),
        ClientError::Authentication {
            detail: Some("bad key".to_owned()),
        },
    ))
    .unwrap();
    assert_eq!(outcome["schema"], json!("br-llm-clients-core/4"));
    assert_eq!(outcome["result"]["error"]["detail"], json!("bad key"));
}

#[test]
fn given_a_document_of_the_schema_3_or_2_holding_detail_when_loaded_then_refused_naming_its_schema()
{
    for schema in ["br-llm-clients-core/3", "br-llm-clients-core/2"] {
        for error in [
            json!({"type": "authentication", "detail": "bad key"}),
            json!({"type": "rate_limited", "detail": "slow down"}),
        ] {
            let text = refusal(schema, error);
            assert!(text.contains("`detail`"), "{text}");
            assert!(text.contains(schema), "{text}");
        }
    }
}

#[test]
fn given_a_document_of_the_schema_3_or_2_holding_max_output_tokens_when_loaded_then_refused() {
    for schema in ["br-llm-clients-core/3", "br-llm-clients-core/2"] {
        let error = json!({
            "type": "reply_unusable",
            "ending": {"type": "output_exhaustion"},
            "max_output_tokens": 8192
        });
        let text = refusal(schema, error);
        assert!(text.contains("`max_output_tokens`"), "{text}");
    }
}

#[test]
fn given_an_old_document_of_the_schema_3_without_the_new_keys_when_loaded_then_it_is_read() {
    for (error, expected) in [
        (
            json!({"type": "authentication"}),
            ClientError::Authentication { detail: None },
        ),
        (
            json!({"type": "rate_limited"}),
            ClientError::RateLimited {
                retry_after: None,
                detail: None,
            },
        ),
    ] {
        let loaded =
            serde_json::from_value::<CallOutcome>(stored("br-llm-clients-core/3", error)).unwrap();
        assert_eq!(loaded.result(), Err(&expected));
    }
}

#[test]
fn given_a_document_of_the_schema_4_holding_the_new_keys_when_loaded_then_it_is_read() {
    let loaded = serde_json::from_value::<CallOutcome>(stored(
        "br-llm-clients-core/4",
        json!({"type": "content_blocked", "detail": "cyber: x"}),
    ))
    .unwrap();
    assert_eq!(
        loaded.result(),
        Err(&ClientError::ContentBlocked {
            detail: Some("cyber: x".to_owned())
        })
    );
}
