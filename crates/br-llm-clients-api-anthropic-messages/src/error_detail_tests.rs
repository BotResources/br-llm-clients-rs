use br_llm_clients_core::ClientError;

use crate::errors::error_message;
use crate::test_call::call_refusal;

fn body(kind: &str, message: &str) -> String {
    serde_json::json!({
        "type": "error",
        "error": {"type": kind, "message": message},
        "request_id": "req_1"
    })
    .to_string()
}

#[test]
fn given_an_anthropic_error_body_when_read_then_the_message_is_its_error_message() {
    assert_eq!(
        error_message(&body("api_error", "Internal server error")).as_deref(),
        Some("Internal server error")
    );
    for other in [
        "not json",
        r#"{"error":{"type":"api_error"}}"#,
        r#"{"error":{"message":7}}"#,
        r#"{"message":"top level"}"#,
    ] {
        assert_eq!(error_message(other), None, "{other}");
    }
}

#[tokio::test]
async fn given_a_503_with_a_message_when_run_then_the_error_carries_it() {
    assert_eq!(
        call_refusal("503 Service Unavailable", &[], &body("api_error", " Down ")).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: Some("Down".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_404_when_run_then_it_stays_a_rejection_that_keeps_the_body() {
    let answer = body("not_found_error", "model: claude-nothing");
    assert_eq!(
        call_refusal("404 Not Found", &[], &answer).await,
        ClientError::ProviderRejected {
            status: Some(404),
            code: Some("not_found_error".to_owned()),
            body: answer.clone()
        }
    );
}

#[tokio::test]
async fn given_an_error_body_with_a_blank_or_no_message_when_run_then_the_error_has_no_detail() {
    for answer in [body("authentication_error", "  "), "denied".to_owned()] {
        assert_eq!(
            call_refusal("401 Unauthorized", &[], &answer).await,
            ClientError::Authentication { detail: None },
            "{answer}"
        );
    }
}

#[tokio::test]
async fn given_a_4xx_of_the_code_table_when_run_then_the_case_carries_the_error_message() {
    let rows = [
        (
            "401 Unauthorized",
            "authentication_error",
            ClientError::Authentication {
                detail: Some("invalid x-api-key".to_owned()),
            },
        ),
        (
            "403 Forbidden",
            "permission_error",
            ClientError::PermissionDenied {
                detail: Some("invalid x-api-key".to_owned()),
            },
        ),
        (
            "402 Payment Required",
            "billing_error",
            ClientError::QuotaExceeded {
                detail: Some("invalid x-api-key".to_owned()),
            },
        ),
        (
            "429 Too Many Requests",
            "rate_limit_error",
            ClientError::RateLimited {
                retry_after: None,
                detail: Some("invalid x-api-key".to_owned()),
            },
        ),
    ];
    for (status, kind, expected) in rows {
        assert_eq!(
            call_refusal(status, &[], &body(kind, " invalid x-api-key ")).await,
            expected,
            "{kind}"
        );
    }
}

#[tokio::test]
async fn given_a_400_whose_case_a_rule_chose_from_the_message_when_run_then_the_whole_message_is_the_detail()
 {
    let context = "prompt is too long: 250000 tokens > 200000 maximum";
    assert_eq!(
        call_refusal(
            "400 Bad Request",
            &[],
            &body("invalid_request_error", context)
        )
        .await,
        ClientError::ContextTooLong {
            limit: None,
            detail: Some(context.to_owned())
        }
    );
    let quota =
        "You have reached your specified API usage limits. You will regain access on 2026-12-31.";
    assert_eq!(
        call_refusal(
            "400 Bad Request",
            &[],
            &body("invalid_request_error", quota)
        )
        .await,
        ClientError::QuotaExceeded {
            detail: Some(quota.to_owned())
        }
    );
}
