use std::sync::Arc;

use br_llm_clients_common_http::{NoAuthorizer, Secret};
use br_llm_clients_core::ClientError;

use crate::call_spec::CallSpec;
use crate::classify::classify_stream_error;
use crate::dialect::Dialect;
use crate::dialect_hooks::DialectHooks;
use crate::error_info::ErrorInfo;
use crate::layered::Layered;
use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{failure_of, http_client, user_request};
use crate::test_server::{TestServer, http};
use crate::text_clean::Secrets;

const KEY: &str = "sk-123";

// A dialect that reads a message the text does not spell as such, as a dialect that
// decodes a JSON escape does: the cleaning of the text cannot have seen it.
struct Decoding;

impl DialectHooks for Decoding {
    fn error_message(&self, _body: &str, _inner: Option<String>) -> Option<String> {
        Some(format!("the key {KEY} is wrong"))
    }
}

fn decoding(inner: &Arc<ScriptedDialect>) -> Layered<Decoding> {
    Layered::new(Arc::clone(inner) as Arc<dyn Dialect>, Decoding)
}

fn key() -> Secret {
    Secret::new(KEY).expect("secret")
}

fn redacted_authentication() -> ClientError {
    ClientError::Authentication {
        detail: Some("the key [redacted] is wrong".to_owned()),
    }
}

#[test]
fn given_a_stream_error_whose_message_the_dialect_decodes_into_a_secret_when_classified_then_refine_sees_it_cleaned()
 {
    let inner = Arc::new(ScriptedDialect::default());
    let info = ErrorInfo::new(r#"{"message":"the key sk-123 is wrong"}"#).with_status(401);
    let error = classify_stream_error(&decoding(&inner), &Secrets::new(vec![key()]), info);
    assert_eq!(error, redacted_authentication());
    assert_eq!(
        inner.seen_infos()[0].message(),
        Some("the key [redacted] is wrong")
    );
}

#[tokio::test]
async fn given_a_refusal_whose_message_the_dialect_decodes_into_a_secret_when_run_then_refine_sees_it_cleaned()
 {
    let inner = Arc::new(ScriptedDialect::default());
    let server = TestServer::start(|_| {
        http(
            "401 Unauthorized",
            &[],
            br#"{"message":"the key sk-123 is wrong"}"#,
        )
    })
    .await;
    let spec = CallSpec::new(
        Arc::new(decoding(&inner)),
        server.endpoint("/v1/test"),
        Arc::new(NoAuthorizer),
        http_client(),
    )
    .with_secrets(vec![key()]);
    assert_eq!(
        failure_of(&spec, &user_request()).await,
        redacted_authentication()
    );
    assert_eq!(
        inner.seen_infos()[0].message(),
        Some("the key [redacted] is wrong")
    );
}
