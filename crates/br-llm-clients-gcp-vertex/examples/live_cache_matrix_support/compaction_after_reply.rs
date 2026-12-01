use br_llm_clients_core::{Client, OutputMode};
use br_llm_clients_gcp_vertex::{PROVIDER_NAME, VertexClient};
use br_llm_messages::{Compaction, CompactionProducer, ContentBlock, EntryId, PlainText, Uuid};

use crate::client_call::{Sender, client_call};
use crate::fail;
use crate::filler::long_context;
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::weather_tool;

const GROUP: &str = "compaction";
const VARIANT: &str = "native/after-reply";
const CONTEXT: &str = "We design a recipe app. The entities are Recipe, Ingredient and Step. \
A Recipe holds Steps in order; a Step names the Ingredients it uses. Say back the entity \
names in one sentence.";
const INSTRUCTIONS: &str = "Keep the entity names.";
const FOLLOW_UP: &str = "Which entities did we name? Answer in one sentence.";
const SECOND_FOLLOW_UP: &str = "Which entity holds the others? Answer in one sentence.";

// The history of the compaction request ends with the assistant reply (the form of 6b7e8b8).
// The system prompt is long, so the calls after the compaction can read the prefix of the
// system and the tools that the compaction call wrote.
pub async fn run(client: &VertexClient, table: &mut Table) -> Result<(), String> {
    let system = format!(
        "Run compaction {}. Use get_weather only for the weather.\n{}",
        Uuid::now_v7(),
        long_context("Recipe book")
    );
    let tools = vec![weather_tool()?];
    let mut thread = Thread::new()?;
    thread.say(CONTEXT)?;
    let step = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
    let covered = step.reply_entry();
    let row = |step: &'static str| (GROUP, VARIANT, step);
    let outcome = client_call(Sender::Client(client), &step, table, row("1 step"), "").await;
    let (_, result) = outcome.into_parts();
    let Ok(response) = result else {
        return Ok(());
    };
    thread.record(response)?;
    let compact = thread
        .request(Some(&system), tools.clone(), OutputMode::Plain)?
        .with_compaction(PlainText::new(INSTRUCTIONS).map_err(fail)?)
        .map_err(fail)?;
    let outcome = client_call(
        Sender::Client(client),
        &compact,
        table,
        row("2 compaction"),
        "",
    )
    .await;
    let Ok(response) = outcome.result() else {
        return Ok(());
    };
    let Some(block) = response.blocks().iter().find_map(|block| match block {
        ContentBlock::Compaction(compaction) => Some(compaction.clone()),
        _ => None,
    }) else {
        table.note(
            GROUP,
            VARIANT,
            "the compaction reply holds no block: stopped",
        );
        return Ok(());
    };
    let mut entry = Compaction::new(EntryId::mint(), thread.agent(), block.summary(), covered)
        .map_err(fail)?
        .with_producer(
            CompactionProducer::new(PROVIDER_NAME, client.settings().model().as_str())
                .map_err(fail)?,
        );
    if let Some(replay) = block.replay() {
        entry = entry.with_replay(replay.clone());
    }
    thread.compact(entry)?;
    thread.say(FOLLOW_UP)?;
    let after = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
    let outcome = client_call(Sender::Client(client), &after, table, row("3 after"), "").await;
    let (_, result) = outcome.into_parts();
    let Ok(response) = result else {
        return Ok(());
    };
    thread.record(response)?;
    thread.say(SECOND_FOLLOW_UP)?;
    let second = thread.request(Some(&system), tools, OutputMode::Plain)?;
    client_call(
        Sender::Client(client),
        &second,
        table,
        row("4 second after"),
        "",
    )
    .await;
    Ok(())
}
