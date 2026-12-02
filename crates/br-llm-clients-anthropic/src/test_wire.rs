use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use br_llm_clients_core::{
    BoxFuture, ClientRequest, IdSource, OutputMode, Parameters, StreamSink, ToolSpec,
};
use br_llm_messages::{
    AgentId, BlockId, Compaction, CompactionProducer, Conversation, ConversationId, EntryId,
    HumanId, HumanMessage, IncomingEntry, InputTurn, Perspective, PlainBlock, PlainText,
    ReplayFormat, ReplayMaterial, ReplayPayload, ResponseDelta, TextBlock, ToolName, Turn, TurnId,
    Uuid,
};

pub(crate) const COMPACTION_FORMAT: &str = "br-llm-clients-api-anthropic-messages/compaction";
pub(crate) const COMPACTION_BETA: &str = "compact-2026-09-04";
pub(crate) const SUMMARY: &str = "Summary: the user named Recipe, Ingredient and Step.";
pub(crate) const SIGNATURE: &str = "EuYBCkQYsig-of-the-block";

pub(crate) const REPLY: &str = concat!(
    "event: message_start\n",
    r#"data: {"type":"message_start","message":{"id":"msg_test","model":"m","usage":{"input_tokens":5,"output_tokens":1}}}"#,
    "\n\nevent: content_block_start\n",
    r#"data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
    "\n\nevent: content_block_delta\n",
    r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}"#,
    "\n\nevent: content_block_stop\n",
    r#"data: {"type":"content_block_stop","index":0}"#,
    "\n\nevent: message_delta\n",
    r#"data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":2}}"#,
    "\n\nevent: message_stop\n",
    r#"data: {"type":"message_stop"}"#,
    "\n\n",
);

/// A 400 body of the shape recorded live for a refused native block (ids replaced).
pub(crate) const SIGNATURE_INVALID: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"messages.0.content.0: `compaction` block `signature` is not valid","details":{"error_code":"compaction_signature_invalid"}},"request_id":"req_test_2"}"#;

static NEXT: AtomicU64 = AtomicU64::new(0x10_0000);

fn uuid_of(n: u64) -> Uuid {
    Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0000 | u128::from(n))
}

fn fresh() -> Uuid {
    uuid_of(NEXT.fetch_add(1, Ordering::Relaxed))
}

fn entry_id() -> EntryId {
    EntryId::from_uuid(fresh()).expect("an entry id")
}

fn turn_id() -> TurnId {
    TurnId::from_uuid(fresh()).expect("a turn id")
}

fn agent() -> AgentId {
    AgentId::from_uuid(uuid_of(0x3000)).expect("an agent id")
}

fn text(value: &str) -> PlainBlock {
    let id = BlockId::from_uuid(fresh()).expect("a block id");
    PlainBlock::Text(TextBlock::new(id, value).expect("a text"))
}

fn user_turn(entry: EntryId, value: &str) -> Turn {
    let human = HumanId::from_uuid(uuid_of(0x3100)).expect("a human id");
    let message = HumanMessage::new(entry, human, vec![text(value)]).expect("a message");
    Turn::InputTurn(InputTurn::new(turn_id(), vec![IncomingEntry::from(message)]).expect("a turn"))
}

fn request_of(turns: Vec<Turn>) -> ClientRequest {
    request_with(None, Vec::new(), turns)
}

fn request_with(system: Option<&str>, tools: Vec<ToolSpec>, turns: Vec<Turn>) -> ClientRequest {
    let id = ConversationId::from_uuid(uuid_of(0x3200)).expect("a conversation id");
    let conversation = Conversation::from_parts(id, turns).expect("a conversation");
    let history = Perspective::of(agent()).project(&conversation);
    let reply_turn = TurnId::from_uuid(uuid_of(0x1000)).expect("a turn id");
    let reply_entry = EntryId::from_uuid(uuid_of(0x2000)).expect("an entry id");
    ClientRequest::new(
        system.map(|value| PlainText::new(value).expect("a system prompt")),
        history,
        reply_turn,
        reply_entry,
        tools,
        OutputMode::Plain,
    )
    .expect("a request")
}

pub(crate) fn hello() -> ClientRequest {
    request_of(vec![user_turn(entry_id(), "hello")])
}

/// `hello` with a system prompt and one tool: the members of the cache prefix are there.
pub(crate) fn hello_with_rules() -> ClientRequest {
    let name = ToolName::new("get_weather").expect("a tool name");
    let parameters = Parameters::new(Vec::new()).expect("parameters");
    let tool = ToolSpec::new(name, "Gives the weather", parameters).expect("a tool");
    request_with(
        Some("rules"),
        vec![tool],
        vec![user_turn(entry_id(), "hello")],
    )
}

pub(crate) fn compaction_request() -> ClientRequest {
    hello()
        .with_compaction(PlainText::new("Keep the entity names.").expect("instructions"))
        .expect("a compaction request")
}

/// A history that starts with a Compaction entry produced natively by `platform`.
pub(crate) fn after_native_compaction(platform: &str) -> ClientRequest {
    let covered = entry_id();
    let replay = ReplayMaterial::new(
        ReplayFormat::new(COMPACTION_FORMAT).expect("a format"),
        ReplayPayload::text(SIGNATURE),
    );
    let producer = CompactionProducer::new(platform, "claude-haiku-5-5").expect("a producer");
    let compaction = Compaction::new(entry_id(), agent(), SUMMARY, covered)
        .expect("a compaction")
        .with_replay(replay)
        .with_producer(producer);
    let mark = Turn::InputTurn(
        InputTurn::new(turn_id(), vec![IncomingEntry::Compaction(compaction)])
            .expect("a checkpoint turn"),
    );
    request_of(vec![
        user_turn(covered, "old question"),
        mark,
        user_turn(entry_id(), "go on"),
    ])
}

struct CountingIds {
    next: AtomicU64,
}

impl IdSource for CountingIds {
    fn next_block_id(&self) -> BlockId {
        BlockId::from_uuid(uuid_of(self.next.fetch_add(1, Ordering::SeqCst))).expect("a block id")
    }
}

pub(crate) fn ids() -> Arc<dyn IdSource> {
    Arc::new(CountingIds {
        next: AtomicU64::new(0x8000_0000),
    })
}

#[derive(Default)]
pub(crate) struct Deltas;

impl StreamSink for Deltas {
    fn send<'a>(&'a mut self, _delta: ResponseDelta) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}
