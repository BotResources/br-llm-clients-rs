use br_llm_clients_core::{CallOutcome, CallReport, ClientError};
use br_llm_messages::ModelResponse;

use crate::call_record::CallRecord;
use crate::error_clean::clean_error;
use crate::text_clean::Secrets;

pub(crate) fn outcome(
    secrets: &Secrets,
    provider: Option<&str>,
    record: CallRecord,
    result: Result<ModelResponse, ClientError>,
) -> CallOutcome {
    match result {
        Ok(response) => success(record, response, secrets, provider),
        Err(error) => {
            let error = clean_error(error, secrets);
            let usage = record.usage.clone();
            CallOutcome::failure(report(&record, usage, secrets, provider), error)
        }
    }
}

fn success(
    record: CallRecord,
    response: ModelResponse,
    secrets: &Secrets,
    provider: Option<&str>,
) -> CallOutcome {
    let report = report(&record, response.usage().cloned(), secrets, provider);
    CallOutcome::success(report.clone(), response).unwrap_or_else(|_| {
        CallOutcome::failure(
            report,
            ClientError::MalformedResponse {
                detail: "the usage of the reply does not match the usage of its report".to_owned(),
            },
        )
    })
}

fn report(
    record: &CallRecord,
    usage: Option<br_llm_messages::Usage>,
    secrets: &Secrets,
    provider: Option<&str>,
) -> CallReport {
    let mut report = CallReport::new(record.started.elapsed());
    if let Some(provider) = provider {
        report = report.with_provider(provider);
    }
    if let Some(usage) = usage {
        report = report.with_usage(usage);
    }
    if let Some(model) = record
        .model
        .clone()
        .or_else(|| record.answered_model.clone())
    {
        report = report.with_model(model);
    }
    if let Some(request_id) = record
        .request_id
        .clone()
        .filter(|id| !secrets.appears_in(id))
    {
        report = report.with_request_id(request_id);
    }
    if let Some(first) = record.time_to_first_event {
        report = report.with_time_to_first_event(first);
    }
    report
}
