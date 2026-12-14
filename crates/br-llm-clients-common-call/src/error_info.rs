use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInfo {
    status: Option<u16>,
    code: Option<String>,
    message: Option<String>,
    retry_after: Option<Duration>,
    text: String,
    // A code read outside the body (a header): it names only the generic rejection or
    // failure, never the refinement.
    fallback_code: Option<String>,
}

impl ErrorInfo {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            status: None,
            code: None,
            message: None,
            retry_after: None,
            text: text.into(),
            fallback_code: None,
        }
    }

    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    // The provider's own explanation of the error, kept trimmed; a message that is
    // blank once trimmed is no message.
    pub fn with_message(mut self, message: &str) -> Self {
        let message = message.trim();
        self.message = (!message.is_empty()).then(|| message.to_owned());
        self
    }

    pub fn with_retry_after(mut self, retry_after: Duration) -> Self {
        self.retry_after = Some(retry_after);
        self
    }

    pub fn status(&self) -> Option<u16> {
        self.status
    }

    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn retry_after(&self) -> Option<Duration> {
        self.retry_after
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn with_fallback_code(mut self, code: String) -> Self {
        self.fallback_code = Some(code);
        self
    }

    pub(crate) fn fallback_code(&self) -> Option<&str> {
        self.fallback_code.as_deref()
    }
}
