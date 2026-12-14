use std::time::Duration;

use br_llm_clients_common_http::{HttpClient, HttpConfig};
use br_llm_clients_core::{
    CacheRequirement, Client, ClientError, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use br_llm_messages::ModelName;

use crate::test_server::{TestServer, http_with};
use crate::test_wire::{Deltas, hello, ids};
use crate::{BedrockClient, BedrockConfig, BedrockCredential, Secret};

const MODEL: &str = "eu.anthropic.claude-haiku-5-5";
const MODEL_ERROR: &str = r#"{"message":"Received error from the model: the model could not answer","originalStatusCode":500,"resourceName":"arn:aws:bedrock:eu-north-1::foundation-model/m"}"#;
const MODEL_TIMEOUT: &str =
    r#"{"message":"Model has timed out in processing the request. Try your request again."}"#;

fn settings() -> ClientSettings {
    ClientSettings::new(
        ModelName::new(MODEL).expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    )
}

async fn refused(status: &str, headers: &[(&str, &str)], body: &str) -> ClientError {
    let owned: Vec<(String, String)> = headers
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    let (status, body) = (status.to_owned(), body.to_owned());
    let server = TestServer::start(move |_| {
        let headers: Vec<(&str, &str)> = owned
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        http_with(&status, "application/json", &headers, &body)
    })
    .await;
    let long = Duration::from_secs(30);
    let key = Secret::new("bedrock-api-key-0123456789").expect("key");
    let config = BedrockConfig::new("eu-north-1", BedrockCredential::ApiKey(key))
        .with_base(server.base())
        .with_id_source(ids());
    let http = HttpClient::new(HttpConfig::new(long, long, long)).expect("http");
    let client = BedrockClient::new(settings(), config, http).expect("client");
    let outcome = client.call(&hello(), &mut Deltas).await;
    outcome.into_parts().1.expect_err("a failure")
}

#[tokio::test]
async fn given_a_424_model_error_when_called_then_the_exception_is_the_code_and_it_is_not_retried()
{
    let error = refused(
        "424 Failed Dependency",
        &[(
            "x-amzn-ErrorType",
            "ModelErrorException:http://internal.amazon.com/coral/com.amazon.bedrock/",
        )],
        MODEL_ERROR,
    )
    .await;
    assert_eq!(
        error,
        ClientError::ProviderRejected {
            status: Some(424),
            code: Some("ModelErrorException".to_owned()),
            body: MODEL_ERROR.to_owned(),
        }
    );
    assert!(!error.is_retryable());
    assert!(
        error
            .to_string()
            .starts_with("rejected by the provider (HTTP 424, ModelErrorException): "),
        "{error}"
    );
}

#[tokio::test]
async fn given_a_408_model_timeout_when_called_then_the_exception_is_the_code_and_it_is_not_retried()
 {
    let error = refused(
        "408 Request Timeout",
        &[("x-amzn-ErrorType", "ModelTimeoutException")],
        MODEL_TIMEOUT,
    )
    .await;
    assert_eq!(
        error,
        ClientError::ProviderRejected {
            status: Some(408),
            code: Some("ModelTimeoutException".to_owned()),
            body: MODEL_TIMEOUT.to_owned(),
        }
    );
    assert!(!error.is_retryable());
}

#[tokio::test]
async fn given_a_blank_error_type_header_when_called_then_there_is_no_code() {
    let error = refused(
        "424 Failed Dependency",
        &[("x-amzn-ErrorType", " :ns")],
        MODEL_ERROR,
    )
    .await;
    assert!(
        matches!(error, ClientError::ProviderRejected { code: None, .. }),
        "{error:?}"
    );
}

#[tokio::test]
async fn given_bedrock_messages_with_the_statuses_of_the_table_when_called_then_each_error_carries_the_message()
 {
    let detail = Some("the words of Bedrock".to_owned());
    let rows = [
        (
            "401 Unauthorized",
            "UnrecognizedClientException",
            r#"{"Message":" the words of Bedrock "}"#,
            ClientError::Authentication {
                detail: detail.clone(),
            },
        ),
        (
            "403 Forbidden",
            "AccessDeniedException",
            r#"{"message":"the words of Bedrock"}"#,
            ClientError::PermissionDenied {
                detail: detail.clone(),
            },
        ),
        (
            "429 Too Many Requests",
            "ThrottlingException",
            r#"{"message":"the words of Bedrock"}"#,
            ClientError::RateLimited {
                retry_after: None,
                detail: detail.clone(),
            },
        ),
        (
            "503 Service Unavailable",
            "ServiceUnavailableException",
            r#"{"message":"the words of Bedrock"}"#,
            ClientError::Unavailable {
                retry_after: None,
                detail: detail.clone(),
            },
        ),
        (
            "429 Too Many Requests",
            "ThrottlingException",
            r#"{"message":7}"#,
            ClientError::RateLimited {
                retry_after: None,
                detail: None,
            },
        ),
    ];
    for (status, exception, body, expected) in rows {
        assert_eq!(
            refused(status, &[("x-amzn-ErrorType", exception)], body).await,
            expected,
            "{status} {body}"
        );
    }
}

#[tokio::test]
async fn given_an_anthropic_error_body_through_bedrock_when_called_then_its_code_and_message_win() {
    let body = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
    let error = refused(
        "529 Site Overloaded",
        &[("x-amzn-ErrorType", "ServiceUnavailableException")],
        body,
    )
    .await;
    assert_eq!(
        error,
        ClientError::Unavailable {
            retry_after: None,
            detail: Some("Overloaded".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_402_with_an_error_type_header_when_called_then_the_quota_is_exceeded_as_before() {
    let error = refused(
        "402 Payment Required",
        &[("x-amzn-ErrorType", "ServiceQuotaExceededException")],
        r#"{"message":"the account has no credit"}"#,
    )
    .await;
    assert_eq!(
        error,
        ClientError::QuotaExceeded {
            detail: Some("the account has no credit".to_owned())
        }
    );
}

#[tokio::test]
async fn given_a_413_with_an_error_type_header_when_called_then_a_limit_is_exceeded_as_before() {
    let body = r#"{"message":"Input is too long for requested model."}"#;
    let error = refused(
        "413 Payload Too Large",
        &[("x-amzn-ErrorType", "ValidationException")],
        body,
    )
    .await;
    assert_eq!(
        error,
        ClientError::LimitExceeded {
            kind: br_llm_clients_core::LimitKind::Other,
            description: body.to_owned(),
        }
    );
}
