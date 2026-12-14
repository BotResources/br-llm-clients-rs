use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use br_llm_clients_common_call::Endpoint;
use br_llm_clients_core::{
    BoxFuture, ClientRequest, OutputMode, Parameter, ParameterKind, Parameters, StreamSink,
    ToolSpec,
};
use br_llm_messages::{
    AgentId, BlockId, Compaction, CompactionProducer, Conversation, ConversationId, EntryId,
    HumanId, HumanMessage, IncomingEntry, InputTurn, ModelName, Perspective, PlainBlock, PlainText,
    ReplayFormat, ReplayMaterial, ReplayPayload, ResponseDelta, TextBlock, ToolName, Turn, TurnId,
    Uuid,
};

pub(crate) struct Capture {
    addr: std::net::SocketAddr,
    bodies: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Capture {
    pub(crate) fn start() -> Self {
        Self::answering("400 Bad Request", &[], "{}")
    }

    /// A server that answers every request with `status`, the `headers` and `body`.
    pub(crate) fn answering(status: &str, headers: &[(&str, &str)], body: &str) -> Self {
        let mut head = format!("HTTP/1.1 {status}\r\n");
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str(&format!(
            "content-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        ));
        let mut answer = head.into_bytes();
        answer.extend_from_slice(body.as_bytes());
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&bodies);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                if let Some(body) = read_body(&mut stream) {
                    log.lock().expect("log").push(body);
                }
                let _ = stream.write_all(&answer);
            }
        });
        Self { addr, bodies }
    }

    pub(crate) fn base(&self) -> Endpoint {
        Endpoint::plain_http(&format!("http://{}", self.addr)).expect("endpoint")
    }

    pub(crate) fn bodies(&self) -> Vec<serde_json::Value> {
        self.bodies.lock().expect("log").clone()
    }

    pub(crate) fn only_body(&self) -> serde_json::Value {
        let bodies = self.bodies();
        assert_eq!(bodies.len(), 1, "one request was expected");
        bodies.into_iter().next().expect("one body")
    }
}

fn read_body(stream: &mut std::net::TcpStream) -> Option<serde_json::Value> {
    let mut buffer = Vec::new();
    let head_end = loop {
        if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        let mut chunk = [0u8; 4096];
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        buffer.extend_from_slice(chunk.get(..read)?);
    };
    let head = String::from_utf8_lossy(buffer.get(..head_end)?).to_lowercase();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0);
    let mut body = buffer.get(head_end + 4..)?.to_vec();
    while body.len() < length {
        let mut chunk = vec![0u8; length - body.len()];
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        body.extend_from_slice(chunk.get(..read)?);
    }
    serde_json::from_slice(&body).ok()
}

pub(crate) struct IgnoreSink;

impl StreamSink for IgnoreSink {
    fn send<'a>(&'a mut self, _delta: ResponseDelta) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}

fn uuid_of(n: u64) -> Uuid {
    Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0000 | u128::from(n))
}

fn block_id(n: u64) -> BlockId {
    BlockId::from_uuid(uuid_of(n)).expect("block id")
}

fn entry_id(n: u64) -> EntryId {
    EntryId::from_uuid(uuid_of(n)).expect("entry id")
}

fn text(n: u64, value: &str) -> PlainBlock {
    PlainBlock::Text(TextBlock::new(block_id(n), value).expect("text"))
}

fn input(turn: u64, entries: Vec<IncomingEntry>) -> Turn {
    Turn::InputTurn(
        InputTurn::new(TurnId::from_uuid(uuid_of(turn)).expect("turn id"), entries)
            .expect("input turn"),
    )
}

pub(crate) fn lookup_tool() -> ToolSpec {
    let parameter = Parameter::new("q", "query", true, ParameterKind::String).expect("parameter");
    ToolSpec::new(
        ToolName::new("lookup").expect("tool name"),
        "finds",
        Parameters::new(vec![parameter]).expect("parameters"),
    )
    .expect("tool")
}

fn request_of(turns: Vec<Turn>, tools: Vec<ToolSpec>) -> ClientRequest {
    let agent = AgentId::from_uuid(uuid_of(0x3000)).expect("agent");
    let id = ConversationId::from_uuid(uuid_of(0x3200)).expect("conversation id");
    let conversation = Conversation::from_parts(id, turns).expect("conversation");
    ClientRequest::new(
        None,
        Perspective::of(agent).project(&conversation),
        TurnId::from_uuid(uuid_of(0x1000)).expect("turn id"),
        entry_id(0x2000),
        tools,
        OutputMode::Plain,
    )
    .expect("request")
}

fn human_entry(entry: EntryId, value: &str, block: u64) -> IncomingEntry {
    let human = HumanId::from_uuid(uuid_of(0x3100)).expect("human id");
    IncomingEntry::from(HumanMessage::new(entry, human, vec![text(block, value)]).expect("message"))
}

pub(crate) fn hello(tools: Vec<ToolSpec>) -> ClientRequest {
    request_of(
        vec![input(
            0x10,
            vec![human_entry(entry_id(0x11), "hello", 0x12)],
        )],
        tools,
    )
}

pub(crate) fn with_compaction_entry(summary: &str) -> ClientRequest {
    let agent = AgentId::from_uuid(uuid_of(0x3000)).expect("agent");
    let old = entry_id(0x21);
    let replay = ReplayMaterial::new(
        ReplayFormat::new("test.compaction").expect("format"),
        ReplayPayload::text("opaque"),
    );
    let checkpoint = Compaction::new(entry_id(0x22), agent, summary, old)
        .expect("compaction")
        .with_replay(replay)
        .with_producer(CompactionProducer::new("anthropic", "model-x").expect("producer"));
    request_of(
        vec![
            input(0x20, vec![human_entry(old, "old question", 0x23)]),
            input(
                0x24,
                vec![
                    IncomingEntry::Compaction(checkpoint),
                    human_entry(entry_id(0x25), "new question", 0x26),
                ],
            ),
        ],
        vec![],
    )
}

pub(crate) fn native_request() -> ClientRequest {
    hello(vec![])
        .with_compaction(PlainText::new("summarize").expect("text"))
        .expect("request")
}

pub(crate) fn model(name: &str) -> ModelName {
    ModelName::new(name).expect("model")
}

/// The text that core gives for a Compaction entry whose summary is `summary`.
pub(crate) fn framed(summary: &str) -> String {
    let agent = AgentId::from_uuid(uuid_of(0x3000)).expect("agent");
    let compaction =
        Compaction::new(entry_id(0x22), agent, summary, entry_id(0x21)).expect("compaction");
    br_llm_clients_core::compaction_text(&compaction)
}
