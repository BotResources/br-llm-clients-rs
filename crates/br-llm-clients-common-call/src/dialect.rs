use br_llm_clients_common_http::Headers;
use br_llm_clients_core::{
    ClientError, ClientRequest, MaxOutputTokens, OutputMode, RenderedHistory,
};

use crate::encoded_request::EncodedRequest;
use crate::error_info::ErrorInfo;
use crate::payload_decoder::PayloadDecoder;

pub trait Dialect: Send + Sync {
    fn encode(
        &self,
        request: &ClientRequest,
        history: &RenderedHistory,
    ) -> Result<EncodedRequest, ClientError>;

    fn decoder(&self, output: &OutputMode) -> Box<dyn PayloadDecoder>;

    fn error_code(&self, body: &str) -> Option<String>;

    // A code of an error answer read outside the body, from its headers. It names only
    // the generic rejection or failure of an answer whose body gives no code: the
    // refinement and the status table never see it, so a header never hides a status
    // the table maps. None by default.
    fn error_code_of(&self, _headers: &Headers, _body: &str) -> Option<String> {
        None
    }

    // The provider's own explanation of an error, verbatim, as written in its body.
    fn error_message(&self, _body: &str) -> Option<String> {
        None
    }

    fn refine_error(&self, info: &ErrorInfo) -> Option<ClientError>;

    fn request_id(&self, headers: &Headers) -> Option<String>;

    fn answered_model(&self, _headers: &Headers) -> Option<String> {
        None
    }

    // The limit of output tokens this dialect sends, as the settings give it.
    fn max_output_tokens(&self) -> Option<MaxOutputTokens> {
        None
    }

    fn encode_after_refusal(
        &self,
        _request: &ClientRequest,
        _history: &RenderedHistory,
        _refusal: &ErrorInfo,
    ) -> Option<Result<EncodedRequest, ClientError>> {
        None
    }
}
