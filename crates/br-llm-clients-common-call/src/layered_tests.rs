use std::sync::{Arc, Mutex};

use br_llm_clients_core::{ClientError, OutputMode};

use crate::dialect::Dialect;
use crate::dialect_hooks::DialectHooks;
use crate::encoded_request::EncodedRequest;
use crate::error_info::ErrorInfo;
use crate::layered::Layered;
use crate::payload_decoder::PayloadDecoder;
use crate::test_dialect::ScriptedDialect;
use crate::test_fixtures::{rendered_of, user_request};

struct Tracing {
    inner: Arc<ScriptedDialect>,
    trace: Mutex<Vec<String>>,
    check_error: Option<ClientError>,
    after_error: Option<ClientError>,
}

impl Tracing {
    fn new(inner: &Arc<ScriptedDialect>) -> Self {
        Self {
            inner: Arc::clone(inner),
            trace: Mutex::new(Vec::new()),
            check_error: None,
            after_error: None,
        }
    }

    fn note(&self, step: &str) {
        let line = format!("{step} after {} inner encodes", self.inner.encode_calls());
        self.trace.lock().expect("trace").push(line);
    }

    fn trace(&self) -> Vec<String> {
        self.trace.lock().expect("trace").clone()
    }
}

impl DialectHooks for Arc<Tracing> {
    fn check(&self, _request: &br_llm_clients_core::ClientRequest) -> Result<(), ClientError> {
        self.note("check");
        self.check_error.clone().map_or(Ok(()), Err)
    }

    fn after_encode(&self, encoded: EncodedRequest) -> Result<EncodedRequest, ClientError> {
        self.note("after_encode");
        match &self.after_error {
            Some(error) => Err(error.clone()),
            None => Ok(encoded.with_header("x-after", "1")),
        }
    }
}

fn layered(inner: &Arc<ScriptedDialect>, hooks: &Arc<Tracing>) -> Layered<Arc<Tracing>> {
    Layered::new(inner.clone(), Arc::clone(hooks))
}

#[test]
fn given_tracing_hooks_when_compiled_then_layered_is_send_and_sync() {
    fn is_send_sync<T: Send + Sync>() {}
    is_send_sync::<Layered<Arc<Tracing>>>();
}

#[test]
fn given_a_request_when_layered_encodes_then_check_comes_before_the_inner_encode_and_after_encode_last()
 {
    let inner = Arc::new(ScriptedDialect::default());
    let hooks = Arc::new(Tracing::new(&inner));
    let encoded = layered(&inner, &hooks)
        .encode(&user_request(), &rendered_of(&user_request()))
        .expect("encoded");
    assert_eq!(
        hooks.trace(),
        vec![
            "check after 0 inner encodes",
            "after_encode after 1 inner encodes"
        ]
    );
    assert!(
        encoded
            .headers()
            .contains(&("x-after".to_owned(), "1".to_owned()))
    );
    assert_eq!(encoded.body(), inner.body.as_slice());
    assert_eq!(
        inner.seen_histories(),
        vec![(user_request(), rendered_of(&user_request()))]
    );
}

#[test]
fn given_a_check_error_when_layered_encodes_then_the_inner_dialect_is_not_asked() {
    let inner = Arc::new(ScriptedDialect::default());
    let mut tracing = Tracing::new(&inner);
    tracing.check_error = Some(ClientError::StructuredOutputWithToolsNotSupported);
    let hooks = Arc::new(tracing);
    let error = layered(&inner, &hooks).encode(&user_request(), &rendered_of(&user_request()));
    assert_eq!(
        error,
        Err(ClientError::StructuredOutputWithToolsNotSupported)
    );
    assert_eq!(inner.encode_calls(), 0);
    assert_eq!(hooks.trace(), vec!["check after 0 inner encodes"]);
}

#[test]
fn given_an_inner_error_when_layered_encodes_then_it_is_returned_unchanged_and_after_encode_is_not_called()
 {
    let failure = ClientError::ToolSchemaRejected {
        tool: None,
        reason: "no".to_owned(),
    };
    let inner = Arc::new(ScriptedDialect {
        encode_error: Some(failure.clone()),
        ..ScriptedDialect::default()
    });
    let hooks = Arc::new(Tracing::new(&inner));
    let error = layered(&inner, &hooks).encode(&user_request(), &rendered_of(&user_request()));
    assert_eq!(error, Err(failure));
    assert_eq!(hooks.trace(), vec!["check after 0 inner encodes"]);
}

#[test]
fn given_an_after_encode_error_when_layered_encodes_then_that_error_is_the_answer() {
    let inner = Arc::new(ScriptedDialect::default());
    let mut tracing = Tracing::new(&inner);
    tracing.after_error = Some(ClientError::StructuredOutputWithToolsNotSupported);
    let hooks = Arc::new(tracing);
    let error = layered(&inner, &hooks).encode(&user_request(), &rendered_of(&user_request()));
    assert_eq!(
        error,
        Err(ClientError::StructuredOutputWithToolsNotSupported)
    );
    assert_eq!(inner.encode_calls(), 1);
}

fn refusal_info() -> ErrorInfo {
    ErrorInfo::new("refused").with_status(400)
}

fn resending_inner() -> Arc<ScriptedDialect> {
    Arc::new(ScriptedDialect {
        after_refusal: Box::new(|_| Some(Ok(EncodedRequest::new(b"{\"second\":1}".to_vec())))),
        ..ScriptedDialect::default()
    })
}

#[test]
fn given_an_inner_dialect_that_resends_when_layered_is_asked_after_a_refusal_then_after_encode_gets_the_request_and_check_is_not_run()
 {
    let inner = resending_inner();
    let hooks = Arc::new(Tracing::new(&inner));
    let answer = layered(&inner, &hooks)
        .encode_after_refusal(
            &user_request(),
            &rendered_of(&user_request()),
            &refusal_info(),
        )
        .expect("an answer")
        .expect("a request");
    assert_eq!(answer.body(), b"{\"second\":1}");
    assert_eq!(hooks.trace(), vec!["after_encode after 0 inner encodes"]);
}

#[test]
fn given_after_encode_refuses_when_layered_is_asked_after_a_refusal_then_its_error_is_the_answer() {
    let inner = resending_inner();
    let mut tracing = Tracing::new(&inner);
    tracing.after_error = Some(ClientError::ToolsNotSupported);
    let hooks = Arc::new(tracing);
    let answer = layered(&inner, &hooks).encode_after_refusal(
        &user_request(),
        &rendered_of(&user_request()),
        &refusal_info(),
    );
    assert_eq!(
        answer.map(|a| a.err()),
        Some(Some(ClientError::ToolsNotSupported))
    );
}

#[test]
fn given_an_inner_dialect_that_gives_nothing_or_an_error_when_layered_is_asked_after_a_refusal_then_that_is_the_answer_and_no_hook_runs()
 {
    let silent = Arc::new(ScriptedDialect::default());
    let hooks = Arc::new(Tracing::new(&silent));
    assert!(
        layered(&silent, &hooks)
            .encode_after_refusal(
                &user_request(),
                &rendered_of(&user_request()),
                &refusal_info()
            )
            .is_none()
    );
    let failing = Arc::new(ScriptedDialect {
        after_refusal: Box::new(|_| Some(Err(ClientError::CompactionNotSupported))),
        ..ScriptedDialect::default()
    });
    let failing_hooks = Arc::new(Tracing::new(&failing));
    let answer = layered(&failing, &failing_hooks).encode_after_refusal(
        &user_request(),
        &rendered_of(&user_request()),
        &refusal_info(),
    );
    assert_eq!(
        answer.map(|a| a.err()),
        Some(Some(ClientError::CompactionNotSupported))
    );
    assert!(hooks.trace().is_empty());
    assert!(failing_hooks.trace().is_empty());
}

#[test]
fn given_a_dialect_written_for_0_3_when_asked_after_a_refusal_then_it_asks_for_no_resend() {
    struct Old;
    impl Dialect for Old {
        fn encode(
            &self,
            _request: &br_llm_clients_core::ClientRequest,
            _history: &br_llm_clients_core::RenderedHistory,
        ) -> Result<EncodedRequest, ClientError> {
            Ok(EncodedRequest::new(Vec::new()))
        }
        fn decoder(&self, _output: &OutputMode) -> Box<dyn PayloadDecoder> {
            unreachable!()
        }
        fn error_code(&self, _body: &str) -> Option<String> {
            None
        }
        fn refine_error(&self, _info: &ErrorInfo) -> Option<ClientError> {
            None
        }
        fn request_id(&self, _headers: &br_llm_clients_common_http::Headers) -> Option<String> {
            None
        }
    }
    assert!(
        Old.encode_after_refusal(
            &user_request(),
            &rendered_of(&user_request()),
            &refusal_info()
        )
        .is_none()
    );
}
