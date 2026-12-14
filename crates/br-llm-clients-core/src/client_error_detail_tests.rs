use br_llm_messages::ResponseEnding;
use serde_json::json;

use crate::client_error::ClientError;
use crate::client_error_tests::with_provider_words;
use crate::max_output_tokens::MaxOutputTokens;

const WITH_DETAIL: [&str; 9] = [
    "model_not_found",
    "model_not_accessible",
    "authentication",
    "permission_denied",
    "context_too_long",
    "content_blocked",
    "quota_exceeded",
    "rate_limited",
    "unavailable",
];

#[test]
fn given_each_error_with_the_provider_words_when_round_tripped_then_identical() {
    for error in with_provider_words() {
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(serde_json::from_value::<ClientError>(json).unwrap(), error);
    }
}

#[test]
fn given_an_error_with_the_provider_words_when_stored_then_they_are_under_detail() {
    let error = ClientError::ContentBlocked {
        detail: Some("cyber: the request asks for malware".to_owned()),
    };
    assert_eq!(
        serde_json::to_value(error).unwrap(),
        json!({"type": "content_blocked", "detail": "cyber: the request asks for malware"})
    );
}

#[test]
fn given_a_payload_stored_before_detail_existed_when_loaded_then_it_has_no_detail() {
    for kind in WITH_DETAIL {
        let loaded = serde_json::from_value::<ClientError>(json!({ "type": kind })).unwrap();
        let again = serde_json::to_value(&loaded).unwrap();
        assert_eq!(again, json!({ "type": kind }), "{kind}");
    }
}

#[test]
fn given_a_detail_stored_as_null_or_not_text_when_loaded_then_refused() {
    for kind in WITH_DETAIL {
        for stored in [json!(null), json!(7)] {
            let document = json!({ "type": kind, "detail": stored });
            assert!(
                serde_json::from_value::<ClientError>(document).is_err(),
                "{kind}"
            );
        }
    }
}

#[test]
fn given_an_error_with_the_provider_words_when_displayed_then_they_follow_the_sentence() {
    let error = ClientError::RateLimited {
        retry_after: None,
        detail: Some("Too many requests".to_owned()),
    };
    assert_eq!(error.to_string(), "rate limited: Too many requests");
}

#[test]
fn given_an_error_without_the_provider_words_when_displayed_then_the_sentence_is_unchanged() {
    assert_eq!(
        ClientError::ContentBlocked { detail: None }.to_string(),
        "the content was blocked"
    );
    assert_eq!(
        ClientError::Authentication { detail: None }.to_string(),
        "authentication failed"
    );
}

#[test]
fn given_an_output_exhaustion_with_the_setting_when_displayed_then_it_names_the_setting_and_its_value()
 {
    let error = ClientError::ReplyUnusable {
        ending: ResponseEnding::output_exhaustion(),
        max_output_tokens: Some(MaxOutputTokens::new(8192).unwrap()),
    };
    assert_eq!(
        error.to_string(),
        "the reply holds nothing usable: the output limit max_output_tokens (8192) was reached"
    );
}

#[test]
fn given_an_output_exhaustion_without_the_setting_when_displayed_then_it_names_the_setting() {
    let error = ClientError::ReplyUnusable {
        ending: ResponseEnding::output_exhaustion(),
        max_output_tokens: None,
    };
    assert_eq!(
        error.to_string(),
        "the reply holds nothing usable: the output limit max_output_tokens was reached"
    );
}

#[test]
fn given_an_unclassified_ending_when_displayed_then_the_provider_reason_shows_and_no_sentence_of_core()
 {
    let error = ClientError::ReplyUnusable {
        ending: ResponseEnding::unclassified("model_context_window_exceeded").unwrap(),
        max_output_tokens: Some(MaxOutputTokens::new(8192).unwrap()),
    };
    let text = error.to_string();
    assert!(
        text.starts_with("the reply holds nothing usable (ending "),
        "{text}"
    );
    assert!(text.contains("model_context_window_exceeded"), "{text}");
}

#[test]
fn given_another_ending_when_displayed_then_the_ending_shows_as_before() {
    let error = ClientError::ReplyUnusable {
        ending: ResponseEnding::finished(),
        max_output_tokens: Some(MaxOutputTokens::new(8192).unwrap()),
    };
    assert_eq!(
        error.to_string(),
        "the reply holds nothing usable (ending Finished)"
    );
}

#[test]
fn given_the_setting_stored_as_zero_or_null_when_loaded_then_refused() {
    for stored in [json!(0), json!(null)] {
        let document = json!({
            "type": "reply_unusable",
            "ending": {"type": "output_exhaustion"},
            "max_output_tokens": stored
        });
        assert!(serde_json::from_value::<ClientError>(document).is_err());
    }
}

#[test]
fn given_a_provider_error_with_a_code_when_displayed_then_status_and_code_show() {
    let rejected = ClientError::ProviderRejected {
        status: Some(424),
        code: Some("ModelErrorException".to_owned()),
        body: "{\"message\":\"boom\"}".to_owned(),
    };
    assert_eq!(
        rejected.to_string(),
        "rejected by the provider (HTTP 424, ModelErrorException): {\"message\":\"boom\"}"
    );
    let failed = ClientError::ProviderFailed {
        status: None,
        code: Some("internal".to_owned()),
        body: "x".to_owned(),
    };
    assert_eq!(failed.to_string(), "failed at the provider (internal): x");
    let bare = ClientError::ProviderFailed {
        status: None,
        code: None,
        body: "x".to_owned(),
    };
    assert_eq!(bare.to_string(), "failed at the provider: x");
}
