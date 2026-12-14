use br_llm_clients_core::ClientError;

// The place of the provider's own words in the errors that can carry them.
pub(crate) fn detail_slot(error: &mut ClientError) -> Option<&mut Option<String>> {
    match error {
        ClientError::ModelNotFound { detail }
        | ClientError::ModelNotAccessible { detail }
        | ClientError::Authentication { detail }
        | ClientError::PermissionDenied { detail }
        | ClientError::ContextTooLong { detail, .. }
        | ClientError::ContentBlocked { detail }
        | ClientError::QuotaExceeded { detail }
        | ClientError::RateLimited { detail, .. }
        | ClientError::Unavailable { detail, .. } => Some(detail),
        _ => None,
    }
}

// Gives the provider's words, trimmed, to an error that can carry them and has none
// yet. Words that are blank once trimmed are no words.
pub(crate) fn with_detail(mut error: ClientError, said: Option<&str>) -> ClientError {
    let said = said.map(str::trim).filter(|said| !said.is_empty());
    if let (Some(slot), Some(said)) = (detail_slot(&mut error), said)
        && slot.is_none()
    {
        *slot = Some(said.to_owned());
    }
    error
}
