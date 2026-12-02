use br_llm_clients_anthropic::AnthropicClient;
use br_llm_clients_core::{CallOutcome, OutputMode};
use br_llm_messages::{ContentBlock, Uuid};

use crate::checks::weather_tool;
use crate::observed::observed_call;
use crate::report::{QuietSink, answered};
use crate::thread::{Failure, Thread};

const SMALLEST_PROMPT: u64 = 4096;
const RULES: u32 = 320;
const QUESTION: &str = "On which shelf is folder 0042? Answer with the number only.";

struct Counts {
    input: u64,
    written: u64,
    read: u64,
}

// The same request of more than 4096 tokens, with one tool, is sent twice: first as is,
// then with the ban on tool calls. The ban changes `tool_choice`; the prompt-caching page
// says such a change invalidates the cached message blocks, so the check asks whether the
// second call still reads the cache.
pub(crate) async fn tool_ban_cache_read(client: &AnthropicClient) -> Result<(), Failure> {
    let thread = Thread::new(QUESTION)?;
    let request = thread.request(&archive(), vec![weather_tool()?], OutputMode::Plain)?;
    let first = counts(
        "first, tools allowed",
        observed_call(client, &request, &mut QuietSink::default()).await,
    )?;
    if first.input.saturating_add(first.written) <= SMALLEST_PROMPT {
        return Err("the request is not more than 4096 tokens".into());
    }
    let banned = request.with_tool_calls_forbidden();
    let outcome = observed_call(client, &banned, &mut QuietSink::default()).await;
    if let Ok(response) = outcome.result()
        && response
            .blocks()
            .iter()
            .any(|block| matches!(block, ContentBlock::RuntimeToolCall(_)))
    {
        return Err("the model called a tool under the ban".into());
    }
    let second = counts("second, tool calls banned", outcome)?;
    if second.read == 0 {
        return Err("the call with the ban read nothing from the cache".into());
    }
    Ok(())
}

fn counts(name: &str, outcome: CallOutcome) -> Result<Counts, Failure> {
    let usage = outcome.report().usage().cloned();
    say!("  {name} call:");
    answered(outcome)?;
    let usage = usage.ok_or_else(|| format!("the {name} call reports no usage"))?;
    Ok(Counts {
        input: usage.input_tokens().unwrap_or(0),
        written: usage.cache_creation_input_tokens().unwrap_or(0),
        read: usage.cache_read_input_tokens().unwrap_or(0),
    })
}

fn archive() -> String {
    let mut text = format!(
        "Run {}. You keep the archive below. You answer in one short sentence.\n",
        Uuid::now_v7()
    );
    for number in 1..=RULES {
        text.push_str(&format!(
            "Folder {number:04} is on shelf {} of aisle {}.\n",
            number % 17,
            number % 29
        ));
    }
    text
}
