use br_llm_clients_common_call::{DialectHooks, Headers};
use br_llm_clients_core::{Capabilities, ClientError, ClientRequest, ClientSettings};
use serde_json::Value;

const AWS_REQUEST_ID_HEADER: &str = "x-amzn-requestid";
// Bedrock names the exception of a refused call here, as `Name` or `Name:namespace`.
const AWS_ERROR_TYPE_HEADER: &str = "x-amzn-ErrorType";
// The members that hold Bedrock's own message: `message` on the runtime API, `Message`
// on some gateway answers.
const AWS_MESSAGE_KEYS: [&str; 2] = ["message", "Message"];

pub(crate) struct BedrockHooks {
    capabilities: Capabilities,
    settings: ClientSettings,
}

impl BedrockHooks {
    pub(crate) fn new(capabilities: Capabilities, settings: ClientSettings) -> Self {
        Self {
            capabilities,
            settings,
        }
    }
}

impl DialectHooks for BedrockHooks {
    fn check(&self, request: &ClientRequest) -> Result<(), ClientError> {
        self.capabilities.check(&self.settings, request)
    }

    fn request_id(&self, headers: &Headers, inner: Option<String>) -> Option<String> {
        inner.or_else(|| {
            headers
                .get_text(AWS_REQUEST_ID_HEADER)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
        })
    }

    // The header names the Bedrock exception of a rejection or a failure whose body has
    // no code. It never takes part in the refinement, so 402 and 413 keep their rows.
    fn error_code_of(
        &self,
        headers: &Headers,
        _body: &str,
        inner: Option<String>,
    ) -> Option<String> {
        inner.or_else(|| error_type(headers))
    }

    fn error_message(&self, body: &str, inner: Option<String>) -> Option<String> {
        inner.or_else(|| bedrock_message(body))
    }
}

fn error_type(headers: &Headers) -> Option<String> {
    let value = headers.get_text(AWS_ERROR_TYPE_HEADER)?;
    let name = value.split(':').next().unwrap_or_default().trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn bedrock_message(body: &str) -> Option<String> {
    let Ok(Value::Object(root)) = serde_json::from_str::<Value>(body) else {
        return None;
    };
    AWS_MESSAGE_KEYS
        .iter()
        .find_map(|key| root.get(*key).and_then(Value::as_str))
        .map(str::to_owned)
}
