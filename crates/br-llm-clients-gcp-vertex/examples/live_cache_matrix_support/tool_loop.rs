use std::time::Duration;

use br_llm_clients_common_call::Dialect;
use br_llm_clients_core::OutputMode;
use br_llm_clients_gcp_vertex::VertexClient;
use br_llm_messages::Uuid;

use crate::bytes::describe;
use crate::client_call::client_call;
use crate::filler::long_context;
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::{results_of, weather_tool};

/// How one run of the loop is made.
pub struct LoopRun<'a> {
    pub group: &'a str,
    /// Waited before each step after the first.
    pub pause: Duration,
    /// Each step is sent twice in a row, with the same bytes.
    pub repeat: bool,
}
const MAX_STEPS: usize = 5;
const TASK: &str = "Give me the weather in Paris, then in Lyon, then in Nice. Call get_weather \
for one city per reply, never two calls in one reply, then answer in one sentence.";

// A tool loop with a long system prompt: each step is a row, so the read tokens of each step
// show whether the breakpoint after the system and the tools, and the automatic one on the
// last block, are read by the next step. `pause` is waited before each step after the first;
// the note of each row describes the bytes before the messages, the markers and the beta
// header list, as the dialect encodes them.
pub async fn run(
    client: &VertexClient,
    dialect: &dyn Dialect,
    how: LoopRun<'_>,
    table: &mut Table,
) -> Result<(), String> {
    let variant = format!("pause {}s", how.pause.as_secs());
    let system = format!(
        "Run loop {}. Use get_weather to know the weather. Never guess it.\n{}",
        Uuid::now_v7(),
        long_context("Recipe book")
    );
    let tools = vec![weather_tool()?];
    let mut thread = Thread::new()?;
    thread.say(TASK)?;
    for step in 1..=MAX_STEPS {
        if step > 1 {
            std::thread::sleep(how.pause);
        }
        let request = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
        let label = format!("step {step}");
        let note = describe(dialect, &request);
        let mut outcome = client_call(
            client,
            &request,
            table,
            (how.group, &variant, &label),
            &note,
        )
        .await;
        if how.repeat {
            let again = format!("{label} again");
            outcome = client_call(client, &request, table, (how.group, &variant, &again), "").await;
        }
        let (_, result) = outcome.into_parts();
        let Ok(response) = result else {
            return Ok(());
        };
        let results = results_of(&response)?;
        thread.record(response)?;
        if results.is_empty() {
            return Ok(());
        }
        thread.deliver(results)?;
    }
    Ok(())
}
