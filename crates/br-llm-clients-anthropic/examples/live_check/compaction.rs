use br_llm_clients_anthropic::{AnthropicClient, PROVIDER_NAME};
use br_llm_clients_core::{Client, ClientRequest, OutputMode};
use br_llm_messages::{
    AgentId, BlockId, Compaction, CompactionBlock, CompactionProducer, ContentBlock, Conversation,
    ConversationId, EntryId, HumanId, HumanMessage, IncomingEntry, InputTurn, Perspective,
    PlainBlock, PlainText, TextBlock, Turn, TurnId, Uuid,
};

use crate::observed::observed_call;
use crate::report::{QuietSink, answered};
use crate::thread::Failure;

const COMPACTION_FORMAT: &str = "br-llm-clients-api-anthropic-messages/compaction";
const CONTEXT: &str = "We design a recipe app. The entities are Recipe, Ingredient and Step. \
A Recipe holds Steps in order; a Step names the Ingredients it uses.";
const FOLLOW_UP: &str = "Which entities did we name? Answer in one sentence.";

struct Ids {
    conversation: ConversationId,
    agent: AgentId,
    human: HumanId,
}

// A native compaction round trip: a compaction request, then a request whose history starts
// with the returned block. The second call is answered either way: when the native block is
// refused, the client sends it once more as text. The raw usage of each call is printed.
pub(crate) async fn native_round_trip(client: &AnthropicClient) -> Result<(), Failure> {
    if !client.capabilities().compaction() {
        say!("  the model declares no compaction: nothing to check");
        return Ok(());
    }
    let ids = Ids {
        conversation: ConversationId::mint(),
        agent: AgentId::from_uuid(Uuid::now_v7())?,
        human: HumanId::from_uuid(Uuid::now_v7())?,
    };
    let asked = EntryId::mint();
    let context = user_turn(&ids, asked, CONTEXT)?;
    let compact = request(&ids, vec![context.clone()])?
        .with_compaction(PlainText::new("Keep the entity names.")?)?;
    say!("  compaction call:");
    let response = answered(observed_call(client, &compact, &mut QuietSink::default()).await)?;
    let block = compaction_block(response.blocks())?;
    say!("  summary: {} characters", block.summary().chars().count());
    let replay = block
        .replay()
        .cloned()
        .ok_or("the compaction block carries no signature")?;
    if replay.format().as_str() != COMPACTION_FORMAT {
        return Err(format!(
            "the replay format is {}, not {COMPACTION_FORMAT}",
            replay.format().as_str()
        )
        .into());
    }
    let model = client.settings().model().as_str().to_owned();
    let entry = Compaction::new(EntryId::mint(), ids.agent, block.summary(), asked)?
        .with_replay(replay)
        .with_producer(CompactionProducer::new(PROVIDER_NAME, model)?);
    let mark = Turn::InputTurn(InputTurn::new(
        TurnId::mint(),
        vec![IncomingEntry::Compaction(entry)],
    )?);
    let follow_up = user_turn(&ids, EntryId::mint(), FOLLOW_UP)?;
    let after = request(&ids, vec![context, mark, follow_up])?;
    say!("  call after the compaction:");
    let response = answered(observed_call(client, &after, &mut QuietSink::default()).await)?;
    if response
        .blocks()
        .iter()
        .any(|block| matches!(block, ContentBlock::Text(_)))
    {
        Ok(())
    } else {
        Err("the call after the compaction gave no text".into())
    }
}

fn compaction_block(blocks: &[ContentBlock]) -> Result<CompactionBlock, Failure> {
    blocks
        .iter()
        .find_map(|block| match block {
            ContentBlock::Compaction(compaction) => Some(compaction.clone()),
            _ => None,
        })
        .ok_or_else(|| "the reply holds no compaction block".into())
}

fn user_turn(ids: &Ids, entry: EntryId, text: &str) -> Result<Turn, Failure> {
    let block = PlainBlock::Text(TextBlock::new(BlockId::mint(), text)?);
    let message = HumanMessage::new(entry, ids.human, vec![block])?;
    Ok(Turn::InputTurn(InputTurn::new(
        TurnId::mint(),
        vec![IncomingEntry::from(message)],
    )?))
}

fn request(ids: &Ids, turns: Vec<Turn>) -> Result<ClientRequest, Failure> {
    let conversation = Conversation::from_parts(ids.conversation, turns)?;
    let history = Perspective::of(ids.agent).project(&conversation);
    Ok(ClientRequest::new(
        None,
        history,
        TurnId::mint(),
        EntryId::mint(),
        Vec::new(),
        OutputMode::Plain,
    )?)
}
