use std::fmt;

use serde_json::{Map, Value};

use crate::cache_ttl::CacheTtl;
use crate::options_error::OptionsError;
use crate::tool_ban::ToolBanParameter;

const RESERVED_MEMBERS: [&str; 11] = [
    "model",
    "max_tokens",
    "stream",
    "messages",
    "system",
    "tools",
    "thinking",
    "output_config",
    "cache_control",
    "anthropic_version",
    "compaction",
];

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelPlacement {
    Body,
    Omitted,
}

impl ModelPlacement {
    pub(crate) fn writes_model(&self) -> bool {
        match self {
            ModelPlacement::Body => true,
            ModelPlacement::Omitted => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VersionPlacement {
    Header,
    Body(String),
}

#[derive(Clone, PartialEq)]
pub struct MessagesOptions {
    model: ModelPlacement,
    version: VersionPlacement,
    cache_ttl: CacheTtl,
    native_compaction: Option<String>,
    tool_ban: ToolBanParameter,
    extra_body: Map<String, Value>,
}

impl MessagesOptions {
    pub fn new() -> Self {
        Self {
            model: ModelPlacement::Body,
            version: VersionPlacement::Header,
            cache_ttl: CacheTtl::FiveMinutes,
            native_compaction: None,
            tool_ban: ToolBanParameter::Sent,
            extra_body: Map::new(),
        }
    }

    pub fn with_model_placement(mut self, placement: ModelPlacement) -> Self {
        self.model = placement;
        self
    }

    pub fn with_version_placement(mut self, placement: VersionPlacement) -> Self {
        self.version = placement;
        self
    }

    pub fn with_cache_ttl(mut self, ttl: CacheTtl) -> Self {
        self.cache_ttl = ttl;
        self
    }

    pub fn with_native_compaction(mut self, platform: impl Into<String>) -> Self {
        self.native_compaction = Some(platform.into());
        self
    }

    pub fn with_tool_ban_parameter(mut self, parameter: ToolBanParameter) -> Self {
        self.tool_ban = parameter;
        self
    }

    pub fn with_extra_body(mut self, extra_body: Map<String, Value>) -> Result<Self, OptionsError> {
        if let Some(member) = RESERVED_MEMBERS
            .iter()
            .find(|member| extra_body.contains_key(**member))
        {
            return Err(OptionsError::ReservedExtraBodyMember {
                member: (*member).to_owned(),
            });
        }
        self.extra_body = extra_body;
        Ok(self)
    }

    pub(crate) fn model(&self) -> &ModelPlacement {
        &self.model
    }

    pub(crate) fn version(&self) -> &VersionPlacement {
        &self.version
    }

    pub(crate) fn cache_ttl(&self) -> CacheTtl {
        self.cache_ttl
    }

    pub(crate) fn native_compaction(&self) -> Option<&str> {
        self.native_compaction.as_deref()
    }

    pub(crate) fn tool_ban(&self) -> ToolBanParameter {
        self.tool_ban
    }

    pub(crate) fn extra_body(&self) -> &Map<String, Value> {
        &self.extra_body
    }
}

impl Default for MessagesOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for MessagesOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessagesOptions")
            .field("model", &self.model)
            .field("version", &self.version)
            .field("cache_ttl", &self.cache_ttl)
            .field("native_compaction", &self.native_compaction)
            .field("tool_ban", &self.tool_ban)
            .field(
                "extra_body_members",
                &self.extra_body.keys().collect::<Vec<_>>(),
            )
            .finish()
    }
}
