use br_llm_clients_core::{Client, ClientError};

use crate::messages_route_tests::messages_client;
use crate::test_server::{Reply, TestServer};
use crate::test_support::{KEY, NullSink, client, hello};

async fn failure(reply: Reply, messages_route: bool) -> ClientError {
    let server = TestServer::start(reply).await;
    let outcome = if messages_route {
        messages_client(server.base())
            .call(&hello(), &mut NullSink)
            .await
    } else {
        client(server.base(), Vec::new())
            .call(&hello(), &mut NullSink)
            .await
    };
    outcome.into_parts().1.expect_err("a failure")
}

fn json(status: &'static str, body: &str) -> Reply {
    Reply {
        status,
        headers: vec![("content-type", "application/json")],
        body: body.as_bytes().to_vec(),
    }
}

fn proxy_body(message: &str, kind: &str, code: &str) -> String {
    serde_json::json!({"error": {"message": message, "type": kind, "param": "None", "code": code}})
        .to_string()
}

#[tokio::test]
async fn given_proxy_errors_with_the_statuses_of_the_table_when_called_then_each_carries_the_proxy_message()
 {
    let said = |words: &str| Some(words.to_owned());
    let rows = [
        (
            "401 Unauthorized",
            proxy_body("Authentication Error, invalid key", "auth_error", "401"),
            ClientError::Authentication {
                detail: said("Authentication Error, invalid key"),
            },
        ),
        (
            "403 Forbidden",
            proxy_body("team not allowed", "None", "403"),
            ClientError::PermissionDenied {
                detail: said("team not allowed"),
            },
        ),
        (
            "429 Too Many Requests",
            proxy_body(
                "litellm.RateLimitError: slow down",
                "throttling_error",
                "429",
            ),
            ClientError::RateLimited {
                retry_after: None,
                detail: said("litellm.RateLimitError: slow down"),
            },
        ),
        (
            "503 Service Unavailable",
            proxy_body("No deployments available", "None", "503"),
            ClientError::Unavailable {
                retry_after: None,
                detail: said("No deployments available"),
            },
        ),
        (
            "400 Bad Request",
            proxy_body("Budget has been exceeded", "budget_exceeded", "400"),
            ClientError::QuotaExceeded {
                detail: said("Budget has been exceeded"),
            },
        ),
        (
            "401 Unauthorized",
            r#"{"message":" top-level words "}"#.to_owned(),
            ClientError::Authentication {
                detail: said("top-level words"),
            },
        ),
        (
            "401 Unauthorized",
            r#"{"error":{"type":"auth_error"}}"#.to_owned(),
            ClientError::Authentication { detail: None },
        ),
    ];
    for (status, body, expected) in rows {
        assert_eq!(
            failure(json(status, &body), false).await,
            expected,
            "{body}"
        );
    }
}

#[tokio::test]
async fn given_a_proxy_message_that_holds_the_abbreviated_key_and_its_hash_when_called_then_both_are_redacted()
 {
    let tail = &KEY[KEY.len() - 4..];
    let body = proxy_body(
        &format!(
            "Invalid proxy server token passed. Received API Key = sk-...{tail}, Key Hash (Token) =88dc28d0f030c55ed4ab77ed8faf098196cb1c05df778539800c9f1243fe6b4b. Unable to find token in cache"
        ),
        "auth_error",
        "401",
    );
    assert_eq!(
        failure(json("401 Unauthorized", &body), false).await,
        ClientError::Authentication {
            detail: Some(
                "Invalid proxy server token passed. Received API Key = [redacted], Key Hash (Token) =[redacted]. Unable to find token in cache".to_owned()
            )
        }
    );
}

#[test]
fn given_messages_with_or_without_a_key_hash_when_cleaned_then_only_the_hash_is_redacted() {
    use crate::secrets::without_key_hash;
    let rows = [
        ("Key Hash (Token) = abc123", "Key Hash (Token) = [redacted]"),
        (
            "x Key Hash (Token) =abc, y",
            "x Key Hash (Token) =[redacted], y",
        ),
        ("Key Hash (Token) =", "Key Hash (Token) ="),
        ("no hash here", "no hash here"),
    ];
    for (message, cleaned) in rows {
        assert_eq!(without_key_hash(message), cleaned, "{message}");
    }
}

#[tokio::test]
async fn given_an_error_frame_with_a_status_code_inside_the_stream_when_called_then_it_carries_the_message()
 {
    let frame = proxy_body("Overloaded", "None", "529");
    let reply = Reply {
        status: "200 OK",
        headers: vec![("content-type", "text/event-stream")],
        body: format!("data: {frame}\n\n").into_bytes(),
    };
    assert_eq!(
        failure(reply, false).await,
        ClientError::Unavailable {
            retry_after: None,
            detail: Some("Overloaded".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_refusal_with_stop_details_on_the_messages_route_when_called_then_the_content_is_blocked_with_the_words()
 {
    let stream = concat!(
        "event: message_start\n",
        r#"data: {"type":"message_start","message":{"id":"msg_1","model":"claude-group","usage":{"input_tokens":5,"output_tokens":1}}}"#,
        "\n\nevent: message_delta\n",
        r#"data: {"type":"message_delta","delta":{"stop_reason":"refusal","stop_details":{"type":"refusal","category":"cyber","explanation":"working malware"}},"usage":{"output_tokens":1}}"#,
        "\n\nevent: message_stop\n",
        r#"data: {"type":"message_stop"}"#,
        "\n\n",
    );
    let reply = Reply {
        status: "200 OK",
        headers: vec![("content-type", "text/event-stream")],
        body: stream.as_bytes().to_vec(),
    };
    assert_eq!(
        failure(reply, true).await,
        ClientError::ContentBlocked {
            detail: Some("cyber: working malware".to_owned())
        }
    );
}
