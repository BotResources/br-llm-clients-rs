use br_llm_clients_core::OutputMode;
use br_llm_clients_gcp_vertex::VertexClient;
use br_llm_messages::Uuid;

use crate::client_call::client_call;
use crate::filler::long_context;
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::{results_of, weather_tool};

const GROUP: &str = "loop";
const VARIANT: &str = "system+tools breakpoint";
const MAX_STEPS: usize = 5;
const TASK: &str = "Give me the weather in Paris, then in Lyon, then in Nice. Call get_weather \
for one city per reply, never two calls in one reply, then answer in one sentence.";

// A tool loop with a long system prompt: each step is a row, so the read tokens of each step
// show whether the breakpoint after the system and the tools, and the automatic one on the
// last block, are read by the next step.
pub async fn run(client: &VertexClient, table: &mut Table) -> Result<(), String> {
    let system = format!(
        "Run loop {}. Use get_weather to know the weather. Never guess it.\n{}",
        Uuid::now_v7(),
        long_context("Recipe book")
    );
    let tools = vec![weather_tool()?];
    let mut thread = Thread::new()?;
    thread.say(TASK)?;
    for step in 1..=MAX_STEPS {
        let request = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
        let label = format!("step {step}");
        let outcome = client_call(client, &request, table, (GROUP, VARIANT, &label), "").await;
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
