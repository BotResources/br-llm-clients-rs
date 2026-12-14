use br_llm_clients_common_call::ProviderEvent;
use br_llm_clients_core::ClientError;
use br_llm_messages::ResponseEnding;

use crate::test_call::*;
use crate::test_decode::{Session, stop};
use crate::test_frames::{finish, finish_with_details, message_start, text_block, tool_block};

const CYBER: &str = r#"{"type":"refusal","category":"cyber","explanation":"the request asks for working malware","recommended_model":null}"#;

fn blocked(detail: Option<&str>) -> ClientError {
    ClientError::ContentBlocked {
        detail: detail.map(str::to_owned),
    }
}

fn stopped_with_details(details: &str) -> Vec<ProviderEvent> {
    let mut session = Session::started();
    session.ok(&format!(
        r#"{{"type":"message_delta","delta":{{"stop_reason":"refusal","stop_details":{details}}}}}"#
    ));
    session.ok(r#"{"type":"message_stop"}"#)
}

#[test]
fn given_a_refusal_with_stop_details_when_decoded_then_the_words_come_before_the_ending() {
    assert_eq!(
        stopped_with_details(CYBER),
        vec![
            ProviderEvent::StopDetail("cyber: the request asks for working malware".to_owned()),
            stop(ResponseEnding::refusal()),
            ProviderEvent::Complete
        ]
    );
}

#[test]
fn given_stop_details_with_one_value_when_decoded_then_the_words_are_that_value_trimmed() {
    let rows = [
        (r#"{"type":"refusal","category":" cyber "}"#, "cyber"),
        (
            r#"{"type":"refusal","category":null,"explanation":"not this"}"#,
            "not this",
        ),
        (
            r#"{"type":"refusal","category":"","explanation":"not this"}"#,
            "not this",
        ),
    ];
    for (details, words) in rows {
        assert_eq!(
            stopped_with_details(details)[0],
            ProviderEvent::StopDetail(words.to_owned()),
            "{details}"
        );
    }
}

#[test]
fn given_stop_details_without_words_when_decoded_then_no_words_are_given() {
    for details in [
        "null",
        r#"{"type":"refusal"}"#,
        r#"{"type":"refusal","category":"  ","explanation":null}"#,
        r#""cyber""#,
        "7",
    ] {
        assert_eq!(
            stopped_with_details(details),
            vec![stop(ResponseEnding::refusal()), ProviderEvent::Complete],
            "{details}"
        );
    }
}

#[tokio::test]
async fn given_a_streamed_refusal_with_stop_details_when_run_then_the_content_is_blocked_with_anthropic_words()
 {
    let stream = message_start() + &finish_with_details("refusal", CYBER);
    let error = call_stream(&hello(), &stream).await.error().clone();
    assert_eq!(
        error,
        blocked(Some("cyber: the request asks for working malware"))
    );
    assert_eq!(
        error.to_string(),
        "the content was blocked: cyber: the request asks for working malware"
    );
}

#[tokio::test]
async fn given_a_streamed_refusal_with_null_stop_details_when_run_then_the_content_is_blocked_without_words()
 {
    let stream = message_start() + &finish_with_details("refusal", "null");
    assert_eq!(call_stream(&hello(), &stream).await.error(), &blocked(None));
}

#[tokio::test]
async fn given_a_refusal_after_partial_text_when_run_then_the_content_is_blocked_with_the_words() {
    let stream = message_start()
        + &text_block("Here is how to", true)
        + &finish_with_details("refusal", CYBER);
    assert_eq!(
        call_stream(&hello(), &stream).await.error(),
        &blocked(Some("cyber: the request asks for working malware"))
    );
}

#[tokio::test]
async fn given_a_refusal_after_a_tool_call_when_run_then_the_content_is_blocked_with_the_words() {
    let stream =
        message_start() + &tool_block(Some("{}"), true) + &finish_with_details("refusal", CYBER);
    assert_eq!(
        call_stream(&hello(), &stream).await.error(),
        &blocked(Some("cyber: the request asks for working malware"))
    );
}

#[tokio::test]
async fn given_a_refusal_in_the_structured_mode_when_run_then_the_content_is_blocked_with_the_words()
 {
    let stream = message_start()
        + &text_block("{\"value\":1}", true)
        + &finish_with_details("refusal", CYBER);
    let called = call_with(plain_dialect(), &structured_hello(), move |_| {
        crate::test_server::http("200 OK", &[], stream.as_bytes())
    })
    .await;
    assert_eq!(
        called.error(),
        &blocked(Some("cyber: the request asks for working malware"))
    );
}

#[tokio::test]
async fn given_a_full_context_window_with_nothing_usable_when_run_then_the_error_gives_the_stop_reason()
 {
    let stream = message_start() + &finish(Some("model_context_window_exceeded"));
    let text = call_stream(&hello(), &stream).await.error().to_string();
    assert!(text.contains("model_context_window_exceeded"), "{text}");
}

#[tokio::test]
async fn given_max_tokens_with_nothing_usable_when_run_then_the_error_names_the_setting_and_its_value()
 {
    let stream = message_start() + &finish(Some("max_tokens"));
    assert_eq!(
        call_stream(&hello(), &stream).await.error().to_string(),
        "the reply holds nothing usable: the output limit max_output_tokens (1024) was reached"
    );
}
