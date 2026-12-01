use br_llm_clients_common_call::{CallSpec, ObservedClient, RawUsageCell, run_observed};
use br_llm_clients_core::{CallOutcome, ClientRequest};
use br_llm_clients_gcp_vertex::VertexClient;

use crate::quiet::Quiet;
use crate::row::Table;

/// What sends the calls of a group: the client as the platform builds it, or a call spec whose
/// dialect reshapes the body (see `form`).
#[derive(Clone, Copy)]
pub enum Sender<'a> {
    Client(&'a VertexClient),
    Spec(&'a CallSpec),
}

/// One call, added to the table.
pub async fn client_call(
    sender: Sender<'_>,
    request: &ClientRequest,
    table: &mut Table,
    row: (&str, &str, &str),
    note: &str,
) -> CallOutcome {
    let (group, variant, step) = row;
    let cell = RawUsageCell::new();
    let outcome = match sender {
        Sender::Client(client) => client.call_observed(request, &mut Quiet, &cell).await,
        Sender::Spec(spec) => run_observed(spec, request, &mut Quiet, &cell).await,
    };
    table.add(group, variant, step, &outcome, &cell, note);
    outcome
}
