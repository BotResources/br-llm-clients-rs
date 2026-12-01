use br_llm_clients_common_call::{ObservedClient, RawUsageCell};
use br_llm_clients_core::{CallOutcome, ClientRequest};
use br_llm_clients_gcp_vertex::VertexClient;

use crate::quiet::Quiet;
use crate::row::Table;

/// One call of the client as the platform builds it, added to the table.
pub async fn client_call(
    client: &VertexClient,
    request: &ClientRequest,
    table: &mut Table,
    row: (&str, &str, &str),
    note: &str,
) -> CallOutcome {
    let (group, variant, step) = row;
    let cell = RawUsageCell::new();
    let outcome = client.call_observed(request, &mut Quiet, &cell).await;
    table.add(group, variant, step, &outcome, &cell, note);
    outcome
}
