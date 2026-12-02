use crate::PROVIDER_NAME;
use crate::build_error::MlxVlmBuildError;

pub(crate) fn check(
    settings: &br_llm_clients_core::ClientSettings,
) -> Result<(), MlxVlmBuildError> {
    let Some(section) = settings.cache_options().get(PROVIDER_NAME) else {
        return Ok(());
    };
    let Some(members) = section.as_object() else {
        return Err(refused(format!(
            "the section `{PROVIDER_NAME}` is not a JSON object"
        )));
    };
    match members.keys().next() {
        None => Ok(()),
        Some(member) => Err(refused(format!(
            "the section `{PROVIDER_NAME}` holds the member `{member}`, which it does not define"
        ))),
    }
}

fn refused(reason: String) -> MlxVlmBuildError {
    MlxVlmBuildError::InvalidCacheOptions { reason }
}
