use br_llm_clients_common_http::Secret;
use br_llm_clients_core::ClientError;

use crate::classify::{classify_refusal, classify_stream_error};
use crate::error_detail::with_detail;
use crate::error_info::ErrorInfo;
use crate::test_dialect::{Refine, ScriptedDialect};
use crate::text_clean::Secrets;

fn refining(refine: Refine) -> ScriptedDialect {
    ScriptedDialect {
        refine,
        ..ScriptedDialect::default()
    }
}

fn said(text: &str) -> Option<String> {
    Some(text.to_owned())
}

fn answer(status: u16, message: Option<&str>) -> ErrorInfo {
    let info = ErrorInfo::new("{}").with_status(status);
    match message {
        Some(message) => info.with_message(message),
        None => info,
    }
}

#[test]
fn given_a_status_the_library_reads_when_the_provider_explains_it_then_the_error_carries_its_words()
{
    let dialect = ScriptedDialect::default();
    let rows = [
        (
            401,
            ClientError::Authentication {
                detail: said("bad key"),
            },
        ),
        (
            403,
            ClientError::PermissionDenied {
                detail: said("bad key"),
            },
        ),
        (
            429,
            ClientError::RateLimited {
                retry_after: None,
                detail: said("bad key"),
            },
        ),
        (
            503,
            ClientError::Unavailable {
                retry_after: None,
                detail: said("bad key"),
            },
        ),
        (
            529,
            ClientError::Unavailable {
                retry_after: None,
                detail: said("bad key"),
            },
        ),
    ];
    for (status, expected) in rows {
        assert_eq!(
            classify_refusal(&dialect, answer(status, Some("bad key"))),
            expected
        );
    }
}

#[test]
fn given_a_status_the_library_reads_when_the_provider_gives_no_message_then_the_error_has_no_detail()
 {
    let dialect = ScriptedDialect::default();
    assert_eq!(
        classify_refusal(&dialect, answer(401, None)),
        ClientError::Authentication { detail: None }
    );
    assert_eq!(
        classify_refusal(&dialect, answer(403, Some("   "))),
        ClientError::PermissionDenied { detail: None }
    );
}

#[test]
fn given_a_dialect_that_refines_when_the_provider_explains_then_the_refined_error_carries_its_words()
 {
    let dialect = refining(Box::new(|_| {
        Some(ClientError::QuotaExceeded { detail: None })
    }));
    assert_eq!(
        classify_refusal(&dialect, answer(400, Some("  credit balance too low \n"))),
        ClientError::QuotaExceeded {
            detail: said("credit balance too low")
        }
    );
}

#[test]
fn given_a_dialect_that_gives_its_own_detail_when_classified_then_its_detail_stays() {
    let dialect = refining(Box::new(|_| {
        Some(ClientError::ContentBlocked {
            detail: said("own"),
        })
    }));
    assert_eq!(
        classify_refusal(&dialect, answer(400, Some("message"))),
        ClientError::ContentBlocked {
            detail: said("own")
        }
    );
}

#[test]
fn given_an_error_that_carries_no_detail_when_the_provider_explains_then_it_is_unchanged() {
    let dialect = ScriptedDialect::default();
    assert_eq!(
        classify_refusal(&dialect, answer(422, Some("bad field"))),
        ClientError::ProviderRejected {
            status: Some(422),
            code: None,
            body: "{}".to_owned()
        }
    );
}

#[test]
fn given_a_stream_error_with_a_message_holding_a_secret_when_classified_then_the_detail_is_cleaned()
{
    let secrets = Secrets::new(vec![Secret::new("sk-123").expect("secret")]);
    let info = ErrorInfo::new("{}")
        .with_status(429)
        .with_message("key sk-123 is over its limit");
    assert_eq!(
        classify_stream_error(&ScriptedDialect::default(), &secrets, info),
        ClientError::RateLimited {
            retry_after: None,
            detail: said("key [redacted] is over its limit")
        }
    );
}

#[test]
fn given_a_stream_error_without_a_message_when_the_dialect_reads_one_in_its_text_then_it_is_the_detail()
 {
    let info = ErrorInfo::new(r#"{"message":"Overloaded"}"#).with_status(529);
    assert_eq!(
        classify_stream_error(&ScriptedDialect::default(), &Secrets::new(Vec::new()), info),
        ClientError::Unavailable {
            retry_after: None,
            detail: said("Overloaded")
        }
    );
}

#[test]
fn given_words_with_spaces_or_blank_when_given_to_an_error_then_they_are_trimmed_or_dropped() {
    let blocked = || ClientError::ContentBlocked { detail: None };
    assert_eq!(
        with_detail(blocked(), Some("  cyber: no  ")),
        ClientError::ContentBlocked {
            detail: said("cyber: no")
        }
    );
    assert_eq!(with_detail(blocked(), Some(" \n ")), blocked());
    assert_eq!(with_detail(blocked(), None), blocked());
}
