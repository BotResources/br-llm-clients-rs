use br_llm_clients_core::{CacheRequirement, Client, ClientError};
use serde_json::{Value, json};

use crate::test_support::{build, chat, responses, settings};
use crate::test_wire::{Capture, IgnoreSink, hello, lookup_tool, wire};
use crate::{AzureOpenAiApi, ResponsesOptions};

async fn failure(api: AzureOpenAiApi, reply: Vec<u8>, with_tool: bool) -> ClientError {
    let capture = Capture::replying(reply);
    let client = build(
        settings(CacheRequirement::NotRequired, None),
        api,
        Some(&capture),
        None,
    )
    .expect("client");
    let tools = if with_tool {
        vec![lookup_tool()]
    } else {
        vec![]
    };
    let outcome = client.call(&hello(tools), &mut IgnoreSink).await;
    outcome.result().expect_err("an error").clone()
}

fn apis() -> [AzureOpenAiApi; 2] {
    [chat(), responses(ResponsesOptions::default())]
}

async fn refused(
    api: AzureOpenAiApi,
    status: &str,
    code: Option<&str>,
    message: &str,
) -> ClientError {
    let body = json!({"error": {"code": code, "message": message, "param": null, "type": null}});
    let reply = wire(status, "application/json", &body.to_string());
    failure(api, reply, false).await
}

fn detail(message: &str) -> Option<String> {
    Some(message.to_owned())
}

// The Responses route names each event; the chat route sends data lines and `[DONE]`.
fn responses_stream(events: &[Value]) -> Vec<u8> {
    let text: String = events
        .iter()
        .map(|event| {
            format!(
                "event: {}\ndata: {event}\n\n",
                event["type"].as_str().unwrap_or("")
            )
        })
        .collect();
    wire("200 OK", "text/event-stream", &text)
}

fn chat_stream(chunks: &[Value]) -> Vec<u8> {
    let mut text: String = chunks
        .iter()
        .map(|chunk| format!("data: {chunk}\n\n"))
        .collect();
    text.push_str("data: [DONE]\n\n");
    wire("200 OK", "text/event-stream", &text)
}

fn chat_chunk(delta: Value, finish: Option<&str>) -> Value {
    json!({"id": "chatcmpl-1", "object": "chat.completion.chunk", "created": 1, "model": "gpt-6-1-sol",
           "choices": [{"index": 0, "delta": delta, "logprobs": null, "finish_reason": finish}]})
}

fn chat_usage() -> Value {
    json!({"id": "chatcmpl-1", "object": "chat.completion.chunk", "created": 1, "model": "gpt-6-1-sol",
           "choices": [], "usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8}})
}

fn created() -> Value {
    json!({"type": "response.created", "sequence_number": 0, "response": {
        "id": "resp_1", "object": "response", "status": "in_progress", "model": "gpt-6-1-sol",
        "output": [], "usage": null, "error": null, "incomplete_details": null}})
}

fn completed() -> Value {
    json!({"type": "response.completed", "sequence_number": 9, "response": {
        "id": "resp_1", "object": "response", "status": "completed", "model": "gpt-6-1-sol",
        "output": [], "error": null, "incomplete_details": null,
        "usage": {"input_tokens": 5, "input_tokens_details": {"cached_tokens": 0},
                  "output_tokens": 3, "output_tokens_details": {"reasoning_tokens": 0},
                  "total_tokens": 8}}})
}

fn refusal_message(text: &str) -> Vec<Value> {
    vec![
        json!({"type": "response.output_item.added", "output_index": 0, "sequence_number": 1,
               "item": {"id": "msg_1", "type": "message", "status": "in_progress", "role": "assistant", "content": []}}),
        json!({"type": "response.content_part.added", "item_id": "msg_1", "output_index": 0,
               "content_index": 0, "part": {"type": "refusal", "refusal": ""}, "sequence_number": 2}),
        json!({"type": "response.refusal.delta", "item_id": "msg_1", "output_index": 0,
               "content_index": 0, "delta": text, "sequence_number": 3}),
        json!({"type": "response.output_item.done", "output_index": 0, "sequence_number": 4,
               "item": {"id": "msg_1", "type": "message", "status": "completed", "role": "assistant",
                        "content": [{"type": "refusal", "refusal": text}]}}),
    ]
}

fn responses_tool_call() -> Vec<Value> {
    vec![
        json!({"type": "response.output_item.added", "output_index": 1, "sequence_number": 5,
               "item": {"id": "fc_1", "type": "function_call", "status": "in_progress",
                        "arguments": "", "call_id": "call_1", "name": "lookup"}}),
        json!({"type": "response.output_item.done", "output_index": 1, "sequence_number": 6,
               "item": {"id": "fc_1", "type": "function_call", "status": "completed",
                        "arguments": "{\"q\":\"x\"}", "call_id": "call_1", "name": "lookup"}}),
    ]
}

#[tokio::test]
async fn given_the_rows_of_this_library_on_each_route_when_called_then_each_case_carries_the_message_of_azure()
 {
    let filtered = "The response was filtered due to the prompt triggering Azure OpenAI's content management policy.";
    let missing = "The API deployment for this resource does not exist.";
    let long = "This model's maximum context length is 128000 tokens.";
    for api in apis() {
        assert_eq!(
            refused(
                api.clone(),
                "400 Bad Request",
                Some("content_filter"),
                filtered
            )
            .await,
            ClientError::ContentBlocked {
                detail: detail(filtered)
            }
        );
        assert_eq!(
            refused(
                api.clone(),
                "404 Not Found",
                Some("DeploymentNotFound"),
                missing
            )
            .await,
            ClientError::ModelNotFound {
                detail: detail(missing)
            }
        );
        assert_eq!(
            refused(
                api,
                "400 Bad Request",
                Some("context_length_exceeded"),
                long
            )
            .await,
            ClientError::ContextTooLong {
                limit: None,
                detail: detail(long)
            }
        );
    }
}

#[tokio::test]
async fn given_no_capacity_in_a_responses_stream_when_called_then_it_is_unavailable_with_the_message_of_the_event()
 {
    let message = "No capacity is available for this deployment.";
    let error_event = json!({"type": "error", "code": "no_capacity", "message": message,
                             "param": null, "sequence_number": 1});
    let reply = responses_stream(&[created(), error_event]);
    let error = failure(responses(ResponsesOptions::default()), reply, false).await;
    assert_eq!(
        error,
        ClientError::Unavailable {
            retry_after: None,
            detail: detail(message)
        }
    );
}

#[tokio::test]
async fn given_the_statuses_of_the_tables_on_each_route_when_called_then_each_case_carries_the_message_of_azure()
 {
    let denied = "Access denied due to invalid subscription key or wrong API endpoint.";
    let rate = "Requests to the ChatCompletions_Create Operation have exceeded the rate limit.";
    for api in apis() {
        assert_eq!(
            refused(api.clone(), "401 Unauthorized", Some("401"), denied).await,
            ClientError::Authentication {
                detail: detail(denied)
            }
        );
        assert!(matches!(
            refused(api, "429 Too Many Requests", Some("429"), rate).await,
            ClientError::RateLimited { detail: Some(said), .. } if said == rate
        ));
    }
}

#[tokio::test]
async fn given_a_responses_reply_that_ends_with_a_refusal_when_called_then_the_content_is_blocked_with_its_text()
 {
    let mut events = vec![created()];
    events.extend(refusal_message("I can't help with that."));
    events.push(completed());
    let error = failure(
        responses(ResponsesOptions::default()),
        responses_stream(&events),
        false,
    )
    .await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: detail("I can't help with that.")
        }
    );
}

#[tokio::test]
async fn given_a_responses_refusal_beside_a_tool_call_when_called_then_the_content_is_blocked_whatever_it_holds()
 {
    let mut events = vec![created()];
    events.extend(refusal_message("I won't run that."));
    events.extend(responses_tool_call());
    events.push(completed());
    let error = failure(
        responses(ResponsesOptions::default()),
        responses_stream(&events),
        true,
    )
    .await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: detail("I won't run that.")
        }
    );
}

#[tokio::test]
async fn given_a_chat_reply_that_ends_with_a_refusal_when_called_then_the_content_is_blocked_with_its_text()
 {
    let reply = chat_stream(&[
        chat_chunk(json!({"role": "assistant", "content": "Sure, "}), None),
        chat_chunk(json!({"refusal": "I can't help with that."}), None),
        chat_chunk(json!({}), Some("stop")),
        chat_usage(),
    ]);
    let error = failure(chat(), reply, false).await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: detail("I can't help with that.")
        }
    );
}

#[tokio::test]
async fn given_a_chat_refusal_beside_a_tool_call_when_called_then_the_content_is_blocked_whatever_it_holds()
 {
    let call = json!([{"index": 0, "id": "call_1", "type": "function",
                       "function": {"name": "lookup", "arguments": "{\"q\":\"x\"}"}}]);
    let reply = chat_stream(&[
        chat_chunk(json!({"role": "assistant", "tool_calls": call}), None),
        chat_chunk(json!({"refusal": "I won't run that."}), None),
        chat_chunk(json!({}), Some("stop")),
        chat_usage(),
    ]);
    let error = failure(chat(), reply, true).await;
    assert_eq!(
        error,
        ClientError::ContentBlocked {
            detail: detail("I won't run that.")
        }
    );
}
