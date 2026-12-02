use br_llm_clients_common_call::{ObservedClient, Value};

/// The route of the call: the OpenAI family serves the Responses route, and some providers also
/// the Chat Completions route.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Responses,
    Chat,
}

impl Route {
    pub fn name(self) -> &'static str {
        match self {
            Route::Responses => "responses",
            Route::Chat => "chat",
        }
    }
}

/// The cache part of the client settings: `required` is `CacheRequirement::Required`, and
/// `section` is the value under the key of the provider in the cache options.
pub struct CacheSetting {
    pub required: bool,
    pub section: Option<Value>,
}

/// What a provider gives the matrix. The groups (see `matrix`) are the same for every provider.
pub trait Provider {
    /// The model or deployment and the place the calls go to, printed at the head of the run.
    fn describe(&self) -> String;

    /// The routes this provider serves with the variables that are set.
    fn routes(&self) -> Vec<Route>;

    /// The client for `route`, built as the platform builds it, with `cache` in its settings.
    fn client(&self, route: Route, cache: &CacheSetting)
    -> Result<Box<dyn ObservedClient>, String>;
}
