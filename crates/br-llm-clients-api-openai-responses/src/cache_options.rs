use std::fmt;

use serde_json::Value;

use crate::option_values::PromptCacheMode;
use crate::options_error::OptionsError;

#[derive(Clone, PartialEq, Eq, Default)]
pub struct ResponsesCacheOptions {
    key: Option<String>,
    mode: Option<PromptCacheMode>,
}

impl ResponsesCacheOptions {
    pub fn new(key: Option<String>, mode: Option<PromptCacheMode>) -> Self {
        Self { key, mode }
    }

    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    pub fn mode(&self) -> Option<PromptCacheMode> {
        self.mode
    }

    pub fn from_json(value: &Value) -> Result<Self, OptionsError> {
        let Value::Object(members) = value else {
            return Err(OptionsError::InvalidCacheOption { member: None });
        };
        if let Some(unknown) = members
            .keys()
            .find(|name| !matches!(name.as_str(), "key" | "mode"))
        {
            return Err(invalid(unknown));
        }
        let key = match members.get("key") {
            None => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(_) => return Err(invalid("key")),
        };
        let mode = match members.get("mode") {
            None => None,
            Some(Value::String(text)) if text == "implicit" => Some(PromptCacheMode::Implicit),
            Some(Value::String(text)) if text == "explicit" => Some(PromptCacheMode::Explicit),
            Some(_) => return Err(invalid("mode")),
        };
        Ok(Self { key, mode })
    }
}

fn invalid(member: &str) -> OptionsError {
    OptionsError::InvalidCacheOption {
        member: Some(member.to_owned()),
    }
}

impl fmt::Debug for ResponsesCacheOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = if self.key.is_some() { "set" } else { "unset" };
        f.debug_struct("ResponsesCacheOptions")
            .field("key", &key)
            .field("mode", &self.mode)
            .finish()
    }
}
