use br_llm_clients_core::{
    CacheRequirement, ClientError, ClientSettings, MaxOutputTokens, ReasoningLevel,
};
use serde_json::{Value, json};

use crate::cache_ttl::CacheTtl;
use crate::options::MessagesOptions;

pub(crate) struct EncodeSettings {
    model: String,
    max_tokens: MaxOutputTokens,
    reasoning: ReasoningLevel,
    cache: CacheRequirement,
    options: MessagesOptions,
}

impl EncodeSettings {
    pub(crate) fn from_settings(settings: &ClientSettings, options: MessagesOptions) -> Self {
        Self {
            model: settings.model().as_str().to_owned(),
            max_tokens: settings.max_output_tokens(),
            reasoning: settings.reasoning(),
            cache: settings.cache(),
            options,
        }
    }

    pub(crate) fn options(&self) -> &MessagesOptions {
        &self.options
    }

    pub(crate) fn model(&self) -> &str {
        &self.model
    }

    pub(crate) fn max_tokens(&self) -> MaxOutputTokens {
        self.max_tokens
    }

    pub(crate) fn reasoning(&self) -> ReasoningLevel {
        self.reasoning
    }

    pub(crate) fn cache(&self) -> CacheRequirement {
        self.cache
    }
}

pub(crate) struct Thinking {
    pub(crate) field: Value,
    pub(crate) effort: Option<&'static str>,
}

pub(crate) fn thinking(level: ReasoningLevel) -> Result<Thinking, ClientError> {
    let adaptive = |effort| Thinking {
        field: json!({"type": "adaptive", "display": "summarized"}),
        effort: Some(effort),
    };
    match level {
        ReasoningLevel::Off => Ok(Thinking {
            field: json!({"type": "disabled"}),
            effort: None,
        }),
        ReasoningLevel::Low => Ok(adaptive("low")),
        ReasoningLevel::Medium => Ok(adaptive("medium")),
        ReasoningLevel::High => Ok(adaptive("high")),
        ReasoningLevel::Extra => Ok(adaptive("xhigh")),
        ReasoningLevel::Max => Ok(adaptive("max")),
        _ => Err(ClientError::ReasoningNotSupported {
            level,
            reason: "this version of the dialect does not know this reasoning level".to_owned(),
        }),
    }
}

pub(crate) fn cache_control(
    cache: CacheRequirement,
    ttl: CacheTtl,
) -> Result<Option<Value>, ClientError> {
    match cache {
        CacheRequirement::Required => Ok(Some(match ttl {
            CacheTtl::FiveMinutes => json!({"type": "ephemeral"}),
            CacheTtl::OneHour => json!({"type": "ephemeral", "ttl": ttl.as_str()}),
        })),
        CacheRequirement::NotRequired => Ok(None),
        _ => Err(ClientError::CacheNotSupported),
    }
}
