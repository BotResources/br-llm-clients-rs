use br_llm_clients_common_call::{Dialect, EncodedRequest, ErrorInfo, Headers, PayloadDecoder};
use br_llm_clients_core::{
    ClientError, ClientRequest, ClientSettings, MaxOutputTokens, OutputMode, RenderedHistory,
};

use crate::decode::Decoder;
use crate::encode::{self, CompactionForm, EncodeSettings};
use crate::errors;
use crate::native_refusal::is_native_block_refusal;
use crate::options::MessagesOptions;

pub struct AnthropicMessages {
    settings: EncodeSettings,
}

impl AnthropicMessages {
    pub fn new(settings: &ClientSettings) -> Self {
        Self::with_options(settings, MessagesOptions::new())
    }

    pub fn with_options(settings: &ClientSettings, options: MessagesOptions) -> Self {
        Self {
            settings: EncodeSettings::from_settings(settings, options),
        }
    }
}

impl Dialect for AnthropicMessages {
    fn encode(
        &self,
        request: &ClientRequest,
        history: &RenderedHistory,
    ) -> Result<EncodedRequest, ClientError> {
        encode::encode(
            &self.settings,
            request,
            history,
            CompactionForm::NativeWhenFit,
        )
        .map(|encoded| encoded.request)
    }

    fn decoder(&self, output: &OutputMode) -> Box<dyn PayloadDecoder> {
        Box::new(Decoder::new(
            matches!(output, OutputMode::Structured(_)),
            self.settings.options().native_compaction().is_some(),
        ))
    }

    fn error_code(&self, body: &str) -> Option<String> {
        errors::error_code(body)
    }

    fn error_message(&self, body: &str) -> Option<String> {
        errors::error_message(body)
    }

    fn refine_error(&self, info: &ErrorInfo) -> Option<ClientError> {
        errors::refine_error(self.settings.reasoning(), info)
    }

    fn max_output_tokens(&self) -> Option<MaxOutputTokens> {
        Some(self.settings.max_tokens())
    }

    fn request_id(&self, headers: &Headers) -> Option<String> {
        errors::request_id(headers)
    }

    fn encode_after_refusal(
        &self,
        request: &ClientRequest,
        history: &RenderedHistory,
        refusal: &ErrorInfo,
    ) -> Option<Result<EncodedRequest, ClientError>> {
        if request.compaction_instructions().is_some() || !is_native_block_refusal(refusal) {
            return None;
        }
        let first = encode::encode(
            &self.settings,
            request,
            history,
            CompactionForm::NativeWhenFit,
        )
        .ok()?;
        first.carries_native_block.then(|| {
            encode::encode(&self.settings, request, history, CompactionForm::TextOnly)
                .map(|encoded| encoded.request)
        })
    }
}
