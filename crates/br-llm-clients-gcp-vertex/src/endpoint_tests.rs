use crate::PROVIDER_NAME;
use crate::client::observed_endpoint;
use crate::route::base_of;

// `VertexClient::new` builds its endpoint with these two functions, from the location and
// the base of its config. A client cannot be built here without a real service account key.
fn endpoint_of(location: &str, base: Option<&str>) -> br_llm_clients_common_call::CallEndpoint {
    let base = base.map(|text| crate::Endpoint::https(text).expect("base"));
    let base = base_of(location, base).expect("a base");
    observed_endpoint(location, &base)
}

#[test]
fn given_a_regional_location_and_no_base_when_built_then_the_endpoint_is_the_regional_host() {
    let endpoint = endpoint_of("europe-west1", None);
    assert_eq!(endpoint.provider(), "gcp-vertex");
    assert_eq!(endpoint.dialect(), "anthropic-messages");
    assert_eq!(
        endpoint.base_url(),
        "https://europe-west1-aiplatform.googleapis.com/"
    );
    assert_eq!(endpoint.region(), Some("europe-west1"));
}

#[test]
fn given_the_global_location_when_built_then_the_endpoint_is_the_global_host() {
    let endpoint = endpoint_of("global", None);
    assert_eq!(endpoint.base_url(), "https://aiplatform.googleapis.com/");
    assert_eq!(endpoint.region(), Some("global"));
}

#[test]
fn given_a_multi_region_and_a_base_when_built_then_the_endpoint_gives_the_base_and_the_location() {
    let endpoint = endpoint_of("eu", Some("https://psc.example/vertex/"));
    assert_eq!(endpoint.base_url(), "https://psc.example/vertex/");
    assert_eq!(endpoint.region(), Some("eu"));
    assert!(
        base_of(
            "eu",
            Some(crate::Endpoint::plain_http("http://psc.example/").expect("base"))
        )
        .is_err()
    );
}

#[test]
fn given_the_provider_name_when_read_then_it_is_gcp_vertex() {
    assert_eq!(PROVIDER_NAME, "gcp-vertex");
}
