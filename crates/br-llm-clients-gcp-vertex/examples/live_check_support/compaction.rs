use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_core::{ClientRequest, OutputMode};
use br_llm_messages::{
    AgentId, BlockId, Compaction, CompactionBlock, CompactionProducer, ContentBlock, Conversation,
    ConversationId, EntryId, HumanId, HumanMessage, IncomingEntry, InputTurn, Perspective,
    PlainBlock, PlainText, TextBlock, Turn, TurnId, Uuid,
};

use crate::fail;
use crate::observed::observed_call;
use crate::report::{has_text, variant};
use crate::sink::CountingSink;

const COMPACTION_FORMAT: &str = "br-llm-clients-api-anthropic-messages/compaction";
const CONTEXT: &str = "We design a recipe app. The entities are Recipe, Ingredient and Step. \
A Recipe holds Steps in order; a Step names the Ingredients it uses.";
const FOLLOW_UP: &str = "Which entities did we name? Answer in one sentence.";

// A native compaction round trip: a compaction request, then a request whose history starts
// with the returned block. The second call is answered either way: when the native block is
// refused, the client sends it once more as text. The raw usage of each call is printed.
pub async fn native_round_trip(client: &dyn ObservedClient, platform: &str) -> Result<(), String> {
    if !client.capabilities().compaction() {
        println!("  the model declares no compaction: nothing to check");
        return Ok(());
    }
    let ids = Ids::new()?;
    let asked = EntryId::mint();
    let context = user_turn(&ids, asked, CONTEXT)?;
    let compact = request(&ids, vec![context.clone()])?
        .with_compaction(PlainText::new("Keep the entity names.").map_err(fail)?)
        .map_err(fail)?;
    let outcome = observed_call(client, &compact, &mut CountingSink::default()).await;
    let response = outcome
        .result()
        .map_err(|error| format!("the compaction call failed with {}", variant(error)))?;
    println!("  ending: {:?}", response.ending());
    let block = compaction_block(response.blocks())?;
    println!("  summary: {} characters", block.summary().chars().count());
    let replay = block
        .replay()
        .cloned()
        .ok_or("the compaction block carries no signature")?;
    if replay.format().as_str() != COMPACTION_FORMAT {
        return Err(format!(
            "the replay format is {}, not {COMPACTION_FORMAT}",
            replay.format().as_str()
        ));
    }
    let model = client.settings().model().as_str().to_owned();
    let entry = Compaction::new(EntryId::mint(), ids.agent, block.summary(), asked)
        .map_err(fail)?
        .with_replay(replay)
        .with_producer(CompactionProducer::new(platform, model).map_err(fail)?);
    let mark = Turn::InputTurn(
        InputTurn::new(TurnId::mint(), vec![IncomingEntry::Compaction(entry)]).map_err(fail)?,
    );
    let follow_up = user_turn(&ids, EntryId::mint(), FOLLOW_UP)?;
    let after = request(&ids, vec![context, mark, follow_up])?;
    let outcome = observed_call(client, &after, &mut CountingSink::default()).await;
    let response = outcome.result().map_err(|error| {
        format!(
            "the call after the compaction failed with {}",
            variant(error)
        )
    })?;
    if !has_text(response) {
        return Err("the call after the compaction gave no text".to_owned());
    }
    Ok(())
}

struct Ids {
    conversation: ConversationId,
    agent: AgentId,
    human: HumanId,
}

impl Ids {
    fn new() -> Result<Self, String> {
        Ok(Self {
            conversation: ConversationId::mint(),
            agent: AgentId::from_uuid(Uuid::now_v7()).map_err(fail)?,
            human: HumanId::from_uuid(Uuid::now_v7()).map_err(fail)?,
        })
    }
}

fn compaction_block(blocks: &[ContentBlock]) -> Result<CompactionBlock, String> {
    blocks
        .iter()
        .find_map(|block| match block {
            ContentBlock::Compaction(compaction) => Some(compaction.clone()),
            _ => None,
        })
        .ok_or_else(|| "the reply holds no compaction block".to_owned())
}

fn user_turn(ids: &Ids, entry: EntryId, text: &str) -> Result<Turn, String> {
    let block = PlainBlock::Text(TextBlock::new(BlockId::mint(), text).map_err(fail)?);
    let message = HumanMessage::new(entry, ids.human, vec![block]).map_err(fail)?;
    let input = InputTurn::new(TurnId::mint(), vec![IncomingEntry::from(message)]).map_err(fail)?;
    Ok(Turn::InputTurn(input))
}

fn request(ids: &Ids, turns: Vec<Turn>) -> Result<ClientRequest, String> {
    let conversation = Conversation::from_parts(ids.conversation, turns).map_err(fail)?;
    let history = Perspective::of(ids.agent).project(&conversation);
    ClientRequest::new(
        None,
        history,
        TurnId::mint(),
        EntryId::mint(),
        Vec::new(),
        OutputMode::Plain,
    )
    .map_err(fail)
}
