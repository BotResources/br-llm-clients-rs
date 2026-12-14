use br_llm_clients_core::{ClientError, ClientRequest, MaxOutputTokens};
use br_llm_messages::{ResponseDraft, ResponseEnding};

use crate::error_detail::with_detail;
use crate::failure_map::message_failure;
use crate::judge::judge;
use crate::normalizer::Normalizer;

pub(crate) fn decide(
    normalizer: &Normalizer,
    draft: &ResponseDraft,
    request: &ClientRequest,
    max_output_tokens: Option<MaxOutputTokens>,
) -> Result<ResponseEnding, ClientError> {
    let Some(stop) = normalizer.stop() else {
        return Err(ClientError::StreamTruncated);
    };
    let ending = judge(
        &normalizer.held(),
        stop,
        request.output(),
        !request.tools().is_empty(),
    )
    .map_err(|error| explained(error, normalizer.stop_detail(), max_output_tokens))?;
    rehearse(normalizer, draft, &ending)?;
    Ok(ending)
}

// A blocked reply carries the provider's words on its stop; an exhausted one names the
// limit of output tokens the call set.
fn explained(
    error: ClientError,
    stop_detail: Option<&str>,
    max_output_tokens: Option<MaxOutputTokens>,
) -> ClientError {
    match error {
        ClientError::ReplyUnusable {
            ending: ending @ ResponseEnding::OutputExhaustion { .. },
            max_output_tokens: None,
        } => ClientError::ReplyUnusable {
            ending,
            max_output_tokens,
        },
        blocked @ ClientError::ContentBlocked { .. } => with_detail(blocked, stop_detail),
        other => other,
    }
}

fn rehearse(
    normalizer: &Normalizer,
    draft: &ResponseDraft,
    ending: &ResponseEnding,
) -> Result<(), ClientError> {
    let mut draft = draft.clone();
    let mut normalizer = normalizer.rehearsal();
    for delta in normalizer.close_all() {
        draft
            .apply(&delta)
            .map_err(|error| message_failure(&error))?;
    }
    draft
        .apply(&normalizer.completed(ending.clone()))
        .map(drop)
        .map_err(|error| message_failure(&error))
}
