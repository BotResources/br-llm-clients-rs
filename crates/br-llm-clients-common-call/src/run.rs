use br_llm_clients_common_http::Response;
use br_llm_clients_core::{CallOutcome, ClientError, ClientRequest, StreamSink, render_history};
use br_llm_messages::ModelResponse;

use crate::answered_model::answered_model;
use crate::call_record::CallRecord;
use crate::call_spec::CallSpec;
use crate::classify::classify_refusal;
use crate::encoded_request::EncodedRequest;
use crate::failure_map::send_failure;
use crate::outcome::outcome;
use crate::raw_usage_cell::RawUsageCell;
use crate::read_reply::read_reply;
use crate::refusal::{refusal_info, refuse};
use crate::request_build::build_request;
use crate::secrets_cache::SecretsCache;

pub async fn run(
    spec: &CallSpec,
    request: &ClientRequest,
    sink: &mut dyn StreamSink,
) -> CallOutcome {
    run_observed(spec, request, sink, &RawUsageCell::new()).await
}

pub async fn run_observed(
    spec: &CallSpec,
    request: &ClientRequest,
    sink: &mut dyn StreamSink,
    raw_usage: &RawUsageCell,
) -> CallOutcome {
    run_with(spec, &SecretsCache::default(), request, sink, raw_usage).await
}

pub(crate) async fn run_with(
    spec: &CallSpec,
    secrets: &SecretsCache,
    request: &ClientRequest,
    sink: &mut dyn StreamSink,
    raw_usage: &RawUsageCell,
) -> CallOutcome {
    let mut record = CallRecord::start();
    let result = exchange(spec, secrets, request, sink, &mut record, raw_usage).await;
    outcome(
        &secrets.in_effect(spec),
        spec.provider.as_deref(),
        record,
        result,
    )
}

async fn exchange(
    spec: &CallSpec,
    secrets: &SecretsCache,
    request: &ClientRequest,
    sink: &mut dyn StreamSink,
    record: &mut CallRecord,
    raw_usage: &RawUsageCell,
) -> Result<ModelResponse, ClientError> {
    let rendered = render_history(request)?;
    let encoded = spec.dialect.encode(request, &rendered)?;
    let response = send(spec, secrets, &encoded, record).await?;
    if is_reply(&response) {
        return read_reply(spec, secrets, request, response, sink, record, raw_usage).await;
    }
    let info = refusal_info(spec, secrets, response).await;
    let resent = match spec.dialect.encode_after_refusal(request, &rendered, &info) {
        None => return Err(classify_refusal(&*spec.dialect, info)),
        Some(resent) => resent?,
    };
    let response = send(spec, secrets, &resent, record).await?;
    if is_reply(&response) {
        read_reply(spec, secrets, request, response, sink, record, raw_usage).await
    } else {
        Err(refuse(spec, secrets, response).await)
    }
}

fn is_reply(response: &Response) -> bool {
    (200..300).contains(&response.status())
}

async fn send(
    spec: &CallSpec,
    secrets: &SecretsCache,
    encoded: &EncodedRequest,
    record: &mut CallRecord,
) -> Result<Response, ClientError> {
    let http_request = build_request(spec, encoded)?;
    let response = spec
        .http
        .send(http_request, &*spec.authorizer)
        .await
        .map_err(|error| send_failure(&error))?;
    record.request_id = spec.dialect.request_id(response.headers());
    record.answered_model = answered_model(spec, secrets, response.headers());
    Ok(response)
}
