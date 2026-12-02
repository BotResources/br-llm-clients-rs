use std::time::Duration;

use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_core::OutputMode;
use br_llm_messages::Uuid;

use crate::client_call::client_call;
use crate::filler::long_context;
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::weather_tool;

const PAUSES: [u64; 3] = [0, 5, 20];
const QUESTION: &str = "Which recipe has the most steps? Answer in one sentence.";

// The same request twice, with a pause between them and a fresh nonce for each pause. The second
// call sends the same bytes as the first, so cached tokens of 0 can only come from the provider.
pub async fn run(
    group: &str,
    client: &dyn ObservedClient,
    table: &mut Table,
) -> Result<(), String> {
    for pause in PAUSES {
        let system = format!(
            "Run lag {}. Answer from the notes.\n{}",
            Uuid::now_v7(),
            long_context("Recipe book")
        );
        let mut thread = Thread::new()?;
        thread.say(QUESTION)?;
        let request = thread.request(Some(&system), vec![weather_tool()?], OutputMode::Plain)?;
        let variant = format!("same request, pause {pause}s");
        client_call(client, &request, table, (group, &variant, "1 first"), "").await;
        std::thread::sleep(Duration::from_secs(pause));
        client_call(
            client,
            &request,
            table,
            (group, &variant, "2 same again"),
            "",
        )
        .await;
    }
    Ok(())
}
