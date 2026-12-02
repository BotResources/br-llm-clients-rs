use br_llm_clients_core::{BoxFuture, StreamSink};
use br_llm_messages::ResponseDelta;

/// A sink that drops the deltas: the matrix reads only the outcome and the raw usage.
pub struct Quiet;

impl StreamSink for Quiet {
    fn send<'a>(&'a mut self, _delta: ResponseDelta) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}
