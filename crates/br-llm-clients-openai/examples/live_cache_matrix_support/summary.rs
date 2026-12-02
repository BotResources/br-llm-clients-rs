use std::time::Duration;

use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_core::OutputMode;
use br_llm_messages::{PlainText, Uuid};

use crate::client_call::client_call;
use crate::fail;
use crate::filler::long_context;
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::{results_of, weather_tool};

const QUESTION: &str =
    "What is the weather in Paris? Call get_weather once, then answer in one sentence.";
const SUMMARY: &str = "Summarize the conversation so far in three sentences. Keep the city \
names and the weather reports. Do not call any tool.";
const PAUSE: Duration = Duration::from_secs(3);

#[derive(Clone, Copy)]
enum Kind {
    /// The summary request: the step request plus one last user text, tool calls forbidden.
    Ban,
    /// The same request, tool calls not forbidden: no `tool_choice` on the wire.
    NoBan,
    /// The step request sent again, unchanged.
    Control,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Ban => "ban",
            Kind::NoBan => "noban",
            Kind::Control => "control",
        }
    }
}

// Does forbidding tools on the summary request lose the cache? Each kind has its own nonce.
// Call 1 is the first step of a tool loop, call 2 the step that follows the tool result (it
// writes the prefix the summary reads), call 3 the summary request on the same thread: call 2
// plus one last user text, with the ban or without. The cached tokens of call 3 are compared with
// the input tokens of call 2.
pub async fn run(
    group: &str,
    client: &dyn ObservedClient,
    table: &mut Table,
) -> Result<(), String> {
    for kind in [Kind::Ban, Kind::NoBan, Kind::Control] {
        let system = format!(
            "Run summary {}. Use get_weather to know the weather. Never guess it.\n{}",
            Uuid::now_v7(),
            long_context("Recipe book")
        );
        let tools = vec![weather_tool()?];
        let mut thread = Thread::new()?;
        thread.say(QUESTION)?;
        let first = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
        let outcome = client_call(client, &first, table, (group, kind.label(), "1 step"), "").await;
        let (_, result) = outcome.into_parts();
        let Ok(response) = result else {
            table.note(group, kind.label(), "stopped: the first call failed");
            continue;
        };
        let results = results_of(&response)?;
        if results.is_empty() {
            table.note(group, kind.label(), "stopped: the model made no tool call");
            continue;
        }
        thread.record(response)?;
        thread.deliver(results)?;
        std::thread::sleep(PAUSE);
        let step = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
        client_call(client, &step, table, (group, kind.label(), "2 step"), "").await;
        std::thread::sleep(PAUSE);
        let (closing, note) = match kind {
            Kind::Ban => (
                step.clone()
                    .with_last_user_text(PlainText::new(SUMMARY).map_err(fail)?)
                    .map_err(fail)?
                    .with_tool_calls_forbidden(),
                "step + last user text, ban",
            ),
            Kind::NoBan => (
                step.clone()
                    .with_last_user_text(PlainText::new(SUMMARY).map_err(fail)?)
                    .map_err(fail)?,
                "step + last user text, no ban",
            ),
            Kind::Control => (step.clone(), "step again"),
        };
        client_call(
            client,
            &closing,
            table,
            (group, kind.label(), "3 closing"),
            note,
        )
        .await;
    }
    Ok(())
}
