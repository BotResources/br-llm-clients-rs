use std::time::Duration;

use br_llm_clients_common_http::{Endpoint, HttpClient, HttpConfig, Secret};
use br_llm_clients_core::{CacheRequirement, Capabilities, Client, ClientError, ClientRequest};
use serde_json::{Value, json};

use crate::Options;
use crate::api_family::ApiFamily;
use crate::client::LiteLlmClient;
use crate::config::LiteLlmConfig;
use crate::test_server::{Reply, TestServer};
use crate::test_support::{KEY, NullSink, client, hello, settings};

const HASH: &str = "88dc28d0f030c55ed4ab77ed8faf098196cb1c05df778539800c9f1243fe6b4b";

fn responses_client(base: Endpoint) -> LiteLlmClient {
    let config = LiteLlmConfig::new(
        base,
        Secret::new(KEY).unwrap(),
        ApiFamily::Responses(Options::default()),
        Capabilities::everything(),
    );
    let short = Duration::from_secs(5);
    let http = HttpClient::new(HttpConfig::new(short, short, short)).unwrap();
    LiteLlmClient::new(settings(CacheRequirement::NotRequired, None), config, http).unwrap()
}

async fn failure_of(reply: Reply, responses: bool, request: &ClientRequest) -> ClientError {
    let server = TestServer::start(reply).await;
    let outcome = if responses {
        responses_client(server.base())
            .call(request, &mut NullSink)
            .await
    } else {
        client(server.base(), Vec::new())
            .call(request, &mut NullSink)
            .await
    };
    outcome.into_parts().1.expect_err("a failure")
}

fn event_stream(body: Vec<u8>) -> Reply {
    Reply {
        status: "200 OK",
        headers: vec![("content-type", "text/event-stream")],
        body,
    }
}

fn chat_frames(frames: &[Value]) -> Reply {
    let mut body: Vec<u8> = frames
        .iter()
        .flat_map(|frame| format!("data: {frame}\n\n").into_bytes())
        .collect();
    body.extend_from_slice(b"data: [DONE]\n\n");
    event_stream(body)
}

fn responses_events(events: &[Value]) -> Reply {
    let body = events
        .iter()
        .flat_map(|event| {
            let name = event["type"].as_str().expect("type");
            format!("event: {name}\ndata: {event}\n\n").into_bytes()
        })
        .collect();
    event_stream(body)
}

fn created() -> Value {
    json!({"type": "response.created", "sequence_number": 0, "response": {
        "id": "resp_1", "object": "response", "status": "in_progress", "error": null,
        "incomplete_details": null, "model": "test-group", "output": [], "usage": null}})
}

fn completed() -> Value {
    json!({"type": "response.completed", "sequence_number": 9, "response": {
        "id": "resp_1", "object": "response", "status": "completed", "model": "test-group",
        "output": [], "error": null, "incomplete_details": null,
        "usage": {"input_tokens": 1, "input_tokens_details": {"cached_tokens": 0},
            "output_tokens": 1, "output_tokens_details": {"reasoning_tokens": 0},
            "total_tokens": 2}}})
}

fn hashed(prefix: &str) -> String {
    format!("{prefix} Key Hash (Token) ={HASH}; retry later")
}

fn redacted(prefix: &str) -> String {
    format!("{prefix} Key Hash (Token) =[redacted]; retry later")
}

#[tokio::test]
async fn given_a_refusal_after_text_on_the_chat_route_when_called_then_the_content_is_blocked_with_the_refusal_text()
 {
    let reply = chat_frames(&[
        json!({"model": "test-group", "choices": [{"delta": {"content": "Sure, "}}]}),
        json!({"choices": [{"delta": {"refusal": "I can't help"}}]}),
        json!({"choices": [{"delta": {"refusal": " with that."}}]}),
        json!({"choices": [{"delta": {}, "finish_reason": "stop"}]}),
        json!({"choices": [], "usage": {"prompt_tokens": 1, "completion_tokens": 2}}),
    ]);
    assert_eq!(
        failure_of(reply, false, &hello()).await,
        ClientError::ContentBlocked {
            detail: Some("I can't help with that.".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_refusal_after_text_on_the_responses_route_when_called_then_the_content_is_blocked_with_the_refusal_text()
 {
    let item = json!({"id": "msg_1", "type": "message", "status": "in_progress",
        "role": "assistant", "content": []});
    let done = json!({"id": "msg_1", "type": "message", "status": "completed", "role": "assistant",
        "content": [
            {"type": "output_text", "text": "Sure, ", "annotations": [], "logprobs": []},
            {"type": "refusal", "refusal": "I can't help with that."}]});
    let reply = responses_events(&[
        created(),
        json!({"type": "response.output_item.added", "output_index": 0, "item": item, "sequence_number": 1}),
        json!({"type": "response.content_part.added", "item_id": "msg_1", "output_index": 0,
            "content_index": 0, "sequence_number": 2,
            "part": {"type": "output_text", "text": "", "annotations": [], "logprobs": []}}),
        json!({"type": "response.output_text.delta", "item_id": "msg_1", "output_index": 0,
            "content_index": 0, "delta": "Sure, ", "logprobs": [], "sequence_number": 3}),
        json!({"type": "response.content_part.added", "item_id": "msg_1", "output_index": 0,
            "content_index": 1, "sequence_number": 4, "part": {"type": "refusal", "refusal": ""}}),
        json!({"type": "response.refusal.delta", "item_id": "msg_1", "output_index": 0,
            "content_index": 1, "delta": "I can't help with that.", "sequence_number": 5}),
        json!({"type": "response.output_item.done", "output_index": 0, "item": done, "sequence_number": 6}),
        completed(),
    ]);
    assert_eq!(
        failure_of(reply, true, &hello()).await,
        ClientError::ContentBlocked {
            detail: Some("I can't help with that.".to_owned())
        }
    );
}

#[tokio::test]
async fn given_an_error_event_with_a_key_hash_on_the_responses_route_when_called_then_the_detail_holds_no_hash()
 {
    let reply = responses_events(&[
        created(),
        json!({"type": "error", "code": "rate_limit_exceeded",
            "message": hashed("Rate limit reached."), "param": null, "sequence_number": 1}),
    ]);
    assert_eq!(
        failure_of(reply, true, &hello()).await,
        ClientError::RateLimited {
            retry_after: None,
            detail: Some(redacted("Rate limit reached."))
        }
    );
}

#[tokio::test]
async fn given_a_failed_response_with_a_key_hash_on_the_responses_route_when_called_then_the_detail_holds_no_hash()
 {
    let reply = responses_events(&[
        created(),
        json!({"type": "response.failed", "sequence_number": 1, "response": {
            "id": "resp_1", "object": "response", "status": "failed", "model": "test-group",
            "output": [], "usage": null, "incomplete_details": null,
            "error": {"code": "rate_limit_exceeded", "message": hashed("Rate limit reached.")}}}),
    ]);
    assert_eq!(
        failure_of(reply, true, &hello()).await,
        ClientError::RateLimited {
            retry_after: None,
            detail: Some(redacted("Rate limit reached."))
        }
    );
}

#[tokio::test]
async fn given_a_rejection_that_holds_the_key_and_its_hash_when_called_then_the_body_keeps_the_hash_without_the_key()
 {
    let tail = &KEY[KEY.len() - 4..];
    let message = format!("Bad request with key {KEY} and sk-...{tail}, Key Hash (Token) ={HASH}.");
    let body =
        json!({"error": {"message": message, "type": "None", "param": "None", "code": "422"}})
            .to_string();
    let reply = Reply {
        status: "422 Unprocessable Entity",
        headers: vec![("content-type", "application/json")],
        body: body.clone().into_bytes(),
    };
    let ClientError::ProviderRejected {
        status,
        code,
        body: carried,
    } = failure_of(reply, false, &hello()).await
    else {
        panic!("a rejection");
    };
    assert_eq!((status, code), (Some(422), None));
    assert!(!carried.contains(KEY), "{carried}");
    assert!(!carried.contains(&format!("sk-...{tail}")), "{carried}");
    assert!(
        carried.contains(&format!("Key Hash (Token) ={HASH}.")),
        "{carried}"
    );
    assert!(carried.contains("Bad request with key "), "{carried}");
}

#[test]
fn given_a_hash_followed_by_each_end_when_cleaned_then_the_hash_ends_there_and_the_rest_is_kept() {
    use crate::secrets::without_key_hash;
    let rows = [
        (
            "Key Hash (Token) =abc def",
            "Key Hash (Token) =[redacted] def",
        ),
        (
            "Key Hash (Token) =abc\tdef",
            "Key Hash (Token) =[redacted]\tdef",
        ),
        (
            "Key Hash (Token) =abc,def",
            "Key Hash (Token) =[redacted],def",
        ),
        (
            "Key Hash (Token) =abc.def",
            "Key Hash (Token) =[redacted].def",
        ),
        (
            "Key Hash (Token) =abc;def",
            "Key Hash (Token) =[redacted];def",
        ),
        ("Key Hash (Token) =abc:def", "Key Hash (Token) =[redacted]"),
        (
            "a Key Hash (Token) =one, b Key Hash (Token) = two.",
            "a Key Hash (Token) =[redacted], b Key Hash (Token) = [redacted].",
        ),
    ];
    for (message, cleaned) in rows {
        assert_eq!(without_key_hash(message), cleaned, "{message}");
    }
}
