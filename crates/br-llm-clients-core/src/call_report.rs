use std::time::Duration;

use br_llm_messages::{ModelName, Usage};

use crate::duration::{duration, present_duration};
use crate::schema::present;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallReport {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    usage: Option<Usage>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    model: Option<ModelName>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    provider: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    request_id: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_duration"
    )]
    time_to_first_event: Option<Duration>,
    #[serde(deserialize_with = "duration")]
    total_duration: Duration,
}

impl CallReport {
    pub fn new(total_duration: Duration) -> Self {
        Self {
            usage: None,
            model: None,
            provider: None,
            request_id: None,
            time_to_first_event: None,
            total_duration,
        }
    }

    pub fn with_usage(mut self, usage: Usage) -> Self {
        self.usage = Some(usage);
        self
    }

    pub fn with_model(mut self, model: ModelName) -> Self {
        self.model = Some(model);
        self
    }

    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    pub fn with_time_to_first_event(mut self, time_to_first_event: Duration) -> Self {
        self.time_to_first_event = Some(time_to_first_event);
        self
    }

    pub fn usage(&self) -> Option<&Usage> {
        self.usage.as_ref()
    }

    pub fn model(&self) -> Option<&ModelName> {
        self.model.as_ref()
    }

    pub fn provider(&self) -> Option<&str> {
        self.provider.as_deref()
    }

    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    pub fn time_to_first_event(&self) -> Option<Duration> {
        self.time_to_first_event
    }

    pub fn total_duration(&self) -> Duration {
        self.total_duration
    }
}
