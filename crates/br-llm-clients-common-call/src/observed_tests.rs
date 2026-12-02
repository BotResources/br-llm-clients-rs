use std::sync::Arc;

use br_llm_clients_common_http::Endpoint;
use br_llm_clients_core::{
    BoxFuture, CallOutcome, CallReport, Client, ClientError, ClientRequest, ClientSettings,
    StreamSink,
};
use br_llm_clients_core::{CacheRequirement, MaxOutputTokens, ReasoningLevel};
use br_llm_messages::ModelName;

use crate::call_endpoint::CallEndpoint;
use crate::observed_client::ObservedClient;
use crate::provider_event::ProviderEvent;
use crate::raw_usage_cell::RawUsageCell;

struct Fixed {
    settings: ClientSettings,
    endpoint: CallEndpoint,
}

impl Client for Fixed {
    fn call<'a>(
        &'a self,
        _request: &'a ClientRequest,
        _sink: &'a mut dyn StreamSink,
    ) -> BoxFuture<'a, CallOutcome> {
        Box::pin(async {
            CallOutcome::failure(
                CallReport::new(std::time::Duration::ZERO),
                ClientError::StreamTruncated,
            )
        })
    }

    fn settings(&self) -> &ClientSettings {
        &self.settings
    }

    fn capabilities(&self) -> br_llm_clients_core::Capabilities {
        br_llm_clients_core::Capabilities::nothing()
    }
}

impl ObservedClient for Fixed {
    fn endpoint(&self) -> &CallEndpoint {
        &self.endpoint
    }

    fn call_observed<'a>(
        &'a self,
        request: &'a ClientRequest,
        sink: &'a mut dyn StreamSink,
        _raw_usage: &'a RawUsageCell,
    ) -> BoxFuture<'a, CallOutcome> {
        self.call(request, sink)
    }
}

fn settings() -> ClientSettings {
    ClientSettings::new(
        ModelName::new("m-1").expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    )
}

fn takes_client(client: Arc<dyn Client>) -> String {
    client.settings().model().as_str().to_owned()
}

fn base() -> Endpoint {
    Endpoint::https("https://h.example/gw/?x=1").expect("endpoint")
}

#[test]
fn given_a_base_with_a_query_when_an_endpoint_is_built_then_the_base_url_has_no_query() {
    let endpoint = CallEndpoint::new("p", "d", &base());
    assert_eq!(endpoint.provider(), "p");
    assert_eq!(endpoint.dialect(), "d");
    assert_eq!(endpoint.base_url(), "https://h.example/gw/");
    assert_eq!(endpoint.region(), None);
    let regional = endpoint.clone().with_region("eu-north-1");
    assert_eq!(regional.region(), Some("eu-north-1"));
    assert_eq!(
        regional.clone().with_region("us-east-1").region(),
        Some("us-east-1")
    );
    assert_ne!(endpoint, regional);
}

#[test]
fn given_an_observed_client_when_given_where_a_client_is_asked_then_it_is_accepted() {
    let client: Arc<dyn ObservedClient> = Arc::new(Fixed {
        settings: settings(),
        endpoint: CallEndpoint::new("p", "d", &base()),
    });
    assert_eq!(client.endpoint().provider(), "p");
    let model = takes_client(client.clone());
    assert_eq!(model, settings().model().as_str());
}

#[test]
fn given_the_new_types_when_compiled_then_they_are_send_and_sync() {
    fn is_send_sync<T: Send + Sync + ?Sized>() {}
    is_send_sync::<CallEndpoint>();
    is_send_sync::<RawUsageCell>();
    is_send_sync::<dyn ObservedClient>();
}

#[test]
fn given_a_raw_usage_event_when_debugged_then_it_shows_its_members() {
    let mut raw = serde_json::Map::new();
    raw.insert("input_tokens".to_owned(), serde_json::json!(3));
    let text = format!("{:?}", ProviderEvent::RawUsage(raw));
    assert!(text.starts_with("RawUsage("), "{text}");
    assert!(text.contains("input_tokens"), "{text}");
}
