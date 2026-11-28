use br_llm_clients_core::{BoxFuture, CallOutcome, Client, ClientRequest, StreamSink};

use crate::call_endpoint::CallEndpoint;
use crate::raw_usage_cell::RawUsageCell;

pub trait ObservedClient: Client {
    fn endpoint(&self) -> &CallEndpoint;

    fn call_observed<'a>(
        &'a self,
        request: &'a ClientRequest,
        sink: &'a mut dyn StreamSink,
        raw_usage: &'a RawUsageCell,
    ) -> BoxFuture<'a, CallOutcome>;
}
