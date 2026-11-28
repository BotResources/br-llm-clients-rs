use br_llm_clients_common_call::{ObservedClient, RawUsageCell, Value};
use br_llm_clients_core::{CallOutcome, ClientRequest, StreamSink};

use crate::out::line;

// Every check that gets an answer is made with `call_observed`: it prints the endpoint of
// the client and the raw usage that the cell holds after the call.
pub(crate) async fn observed_call(
    client: &dyn ObservedClient,
    request: &ClientRequest,
    sink: &mut dyn StreamSink,
) -> CallOutcome {
    let cell = RawUsageCell::new();
    let outcome = client.call_observed(request, sink, &cell).await;
    let endpoint = client.endpoint();
    line(format_args!(
        "    endpoint: provider={} dialect={} region={} base={}",
        endpoint.provider(),
        endpoint.dialect(),
        endpoint.region().unwrap_or("-"),
        endpoint.base_url()
    ));
    match cell.get() {
        Some(raw) => line(format_args!("    raw usage: {}", Value::Object(raw))),
        None => line(format_args!("    raw usage: none")),
    }
    outcome
}
