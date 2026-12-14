use br_llm_clients_core::ClientError;
use br_llm_messages::ResponseEnding;

use crate::test_call::*;

#[tokio::test]
async fn given_a_mid_stream_overloaded_error_when_run_then_it_is_unavailable_and_nothing_more_is_read()
 {
    let called = call_stream(&hello(), crate::test_streams::MID_STREAM_ERROR).await;
    assert_eq!(
        called.error(),
        &ClientError::Unavailable {
            retry_after: None,
            detail: Some("Overloaded".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_stream_with_no_event_names_when_run_then_the_type_of_the_data_decides() {
    let called = call_stream(&hello(), &without_event_names(crate::test_streams::BASIC)).await;
    assert_eq!(called.response().ending(), &ResponseEnding::finished());
    let called = call_stream(
        &hello(),
        &without_event_names(crate::test_streams::MID_STREAM_ERROR),
    )
    .await;
    assert_eq!(
        called.error(),
        &ClientError::Unavailable {
            retry_after: None,
            detail: Some("Overloaded".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_mid_stream_error_of_another_type_when_run_then_it_is_a_failure_of_the_provider() {
    let stream = crate::test_streams::MID_STREAM_ERROR.replace("overloaded_error", "api_error");
    let called = call_stream(&hello(), &stream).await;
    assert!(matches!(
        called.error(),
        ClientError::ProviderFailed { status: None, code: Some(code), .. } if code == "api_error"
    ));
}

#[tokio::test]
async fn given_mid_stream_errors_with_the_table_codes_when_run_then_each_follows_the_code_table() {
    let rows = [
        (
            "rate_limit_error",
            ClientError::RateLimited {
                retry_after: None,
                detail: Some("Overloaded".to_owned()),
            },
        ),
        (
            "billing_error",
            ClientError::QuotaExceeded {
                detail: Some("Overloaded".to_owned()),
            },
        ),
        (
            "authentication_error",
            ClientError::Authentication {
                detail: Some("Overloaded".to_owned()),
            },
        ),
        (
            "permission_error",
            ClientError::PermissionDenied {
                detail: Some("Overloaded".to_owned()),
            },
        ),
    ];
    for (code, expected) in rows {
        let stream = crate::test_streams::MID_STREAM_ERROR.replace("overloaded_error", code);
        let called = call_stream(&hello(), &stream).await;
        assert_eq!(called.error(), &expected, "{code}");
    }
}
