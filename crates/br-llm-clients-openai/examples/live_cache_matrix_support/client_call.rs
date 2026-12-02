use br_llm_clients_common_call::{ObservedClient, RawUsageCell};
use br_llm_clients_core::{CallOutcome, ClientRequest};

use crate::quiet::Quiet;
use crate::row::Table;

/// One call, added to the table.
pub async fn client_call(
    client: &dyn ObservedClient,
    request: &ClientRequest,
    table: &mut Table,
    row: (&str, &str, &str),
    note: &str,
) -> CallOutcome {
    let cell = RawUsageCell::new();
    let outcome = client.call_observed(request, &mut Quiet, &cell).await;
    table.add(row, &outcome, &cell, note);
    outcome
}
