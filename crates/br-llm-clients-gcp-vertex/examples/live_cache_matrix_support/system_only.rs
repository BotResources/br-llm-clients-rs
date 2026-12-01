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
use crate::weather::weather_tool;

const GROUP: &str = "loop_sysonly";
const VARIANT: &str = "same system+tools, other user";
const PAUSE: Duration = Duration::from_secs(10);
const QUESTIONS: [&str; 3] = [
    "What is the weather in Paris? Call get_weather once, then answer in one sentence.",
    "Which recipe has the most steps? Answer in one sentence.",
    "Which ingredient is used most often? Answer in one sentence.",
];

// Three requests with the same system and tools and a different first user message each: the
// second at once after the first, the third after a pause. Only the system + tools entry (the
// marker on the system prompt) can be read, so this tells whether that entry alone is readable.
pub async fn run(
    client: &VertexClient,
    dialect: &dyn Dialect,
    table: &mut Table,
) -> Result<(), String> {
    let system = format!(
        "Run sysonly {}. Use get_weather to know the weather. Never guess it.\n{}",
        Uuid::now_v7(),
        long_context("Recipe book")
    );
    let tools = vec![weather_tool()?];
    for (index, question) in QUESTIONS.iter().enumerate() {
        if index == 2 {
            std::thread::sleep(PAUSE);
        }
        let mut thread = Thread::new()?;
        thread.say(question)?;
        let request = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
        let label = match index {
            0 => "1 first user".to_owned(),
            1 => "2 other user, at once".to_owned(),
            _ => format!("3 other user, after {}s", PAUSE.as_secs()),
        };
        let note = describe(dialect, &request);
        client_call(client, &request, table, (GROUP, VARIANT, &label), &note).await;
    }
    Ok(())
}
