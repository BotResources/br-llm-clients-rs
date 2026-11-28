use br_llm_clients_common_http::Endpoint;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallEndpoint {
    provider: String,
    dialect: String,
    region: Option<String>,
    base_url: String,
}

impl CallEndpoint {
    pub fn new(provider: impl Into<String>, dialect: impl Into<String>, base: &Endpoint) -> Self {
        Self {
            provider: provider.into(),
            dialect: dialect.into(),
            region: None,
            base_url: base.to_string(),
        }
    }

    pub fn with_region(mut self, region: impl Into<String>) -> Self {
        self.region = Some(region.into());
        self
    }

    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub fn dialect(&self) -> &str {
        &self.dialect
    }

    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}
