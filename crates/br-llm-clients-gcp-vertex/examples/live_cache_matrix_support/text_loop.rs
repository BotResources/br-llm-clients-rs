use br_llm_clients_common_call::Dialect;
use br_llm_clients_core::OutputMode;
use br_llm_clients_gcp_vertex::VertexClient;
use br_llm_messages::Uuid;

use crate::bytes::describe;
use crate::client_call::client_call;
use crate::filler::long_context;
use crate::row::Table;
use crate::thread::Thread;

const GROUP: &str = "loop_text";
const VARIANT: &str = "text rounds, no tools";
const QUESTIONS: [&str; 4] = [
    "Which recipe has the most steps? Answer in one sentence.",
    "Which ingredient is used most often? Answer in one sentence.",
    "Which step takes the longest? Answer in one sentence.",
    "Which temperature is used most often? Answer in one sentence.",
];

// A conversation that grows by plain rounds: an assistant text, then a user text. No tool,
// and the client of the group with no thinking. Compared with the tool loop, it tells whether
// any growth by an assistant message loses the cache, or only a tool round.
pub async fn run(
    client: &VertexClient,
    dialect: &dyn Dialect,
    table: &mut Table,
) -> Result<(), String> {
    let system = format!(
        "Run text {}. Answer from the notes.\n{}",
        Uuid::now_v7(),
        long_context("Recipe book")
    );
    let mut thread = Thread::new()?;
    for (index, question) in QUESTIONS.iter().enumerate() {
        thread.say(question)?;
        let request = thread.request(Some(&system), Vec::new(), OutputMode::Plain)?;
        let label = format!("step {}", index + 1);
        let note = describe(dialect, &request);
        let outcome = client_call(client, &request, table, (GROUP, VARIANT, &label), &note).await;
        let (_, result) = outcome.into_parts();
        let Ok(response) = result else {
            return Ok(());
        };
        thread.record(response)?;
    }
    Ok(())
}
