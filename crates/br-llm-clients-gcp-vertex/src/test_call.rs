// A call through the dialect of `VertexClient`, against a local server. The client needs
// a real service account key and an HTTPS host, so the test builds the `CallSpec` of the
// client with `vertex_dialect` and a plain key header in place of the Google token.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use br_llm_clients_api_anthropic_messages::{CacheTtl, MessagesCacheOptions};
use br_llm_clients_common_call::{CallSpec, Endpoint, HttpClient, Secret, run};
use br_llm_clients_common_http::{ApiKeyAuthorizer, HttpConfig};
use br_llm_clients_core::{
    BoxFuture, CacheRequirement, ClientError, ClientRequest, ClientSettings, MaxOutputTokens,
    OutputMode, Parameters, ReasoningLevel, StreamSink, ToolSpec,
};
use br_llm_messages::{
    AgentId, BlockId, Conversation, ConversationId, EntryId, HumanId, HumanMessage, IncomingEntry,
    InputTurn, ModelName, Perspective, PlainBlock, ResponseDelta, TextBlock, ToolName, Turn,
    TurnId, Uuid,
};

use crate::PROVIDER_NAME;
use crate::cache::VertexCache;
use crate::capabilities;
use crate::client::vertex_dialect;

const MODEL: &str = "claude-haiku-5-5";

/// Serves one answer, written as given, to the first request, then stops.
fn serve_once(answer: String) -> Endpoint {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut received = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let Ok(read) = stream.read(&mut chunk) else {
                return;
            };
            if read == 0 {
                return;
            }
            received.extend_from_slice(&chunk[..read]);
            if complete(&received) {
                break;
            }
        }
        let _ = stream.write_all(answer.as_bytes());
        let _ = stream.flush();
    });
    Endpoint::plain_http(&format!("http://{addr}/v1/predict")).expect("endpoint")
}

fn complete(received: &[u8]) -> bool {
    let Some(end) = received.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let head = String::from_utf8_lossy(&received[..end]).to_ascii_lowercase();
    let length = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    received.len() >= end + 4 + length
}

pub(crate) fn answer(status: &str, content_type: &str, body: &str) -> String {
    answer_with(status, content_type, &[], body)
}

/// An answer with extra headers after `content-type`.
pub(crate) fn answer_with(
    status: &str,
    content_type: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> String {
    let extra: String = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect();
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\n{extra}content-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// The failure of one call of `request` answered with `answer`.
pub(crate) async fn failure_of(request: &ClientRequest, answer: String) -> ClientError {
    let settings = ClientSettings::new(
        ModelName::new(MODEL).expect("model"),
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        MaxOutputTokens::new(64).expect("max"),
    );
    let cache = VertexCache::new(MessagesCacheOptions::new(CacheTtl::FiveMinutes));
    let dialect = vertex_dialect(&settings, cache, &capabilities::of_model(MODEL));
    let authorizer =
        ApiKeyAuthorizer::new("x-test-key", Secret::new("test-key").expect("key")).expect("auth");
    let long = Duration::from_secs(30);
    let http = HttpClient::new(HttpConfig::new(long, long, long)).expect("http");
    let spec = CallSpec::new(
        Arc::new(dialect),
        serve_once(answer),
        Arc::new(authorizer),
        http,
    )
    .with_provider(PROVIDER_NAME);
    let outcome = run(&spec, request, &mut Deltas).await;
    outcome.result().expect_err("a failure").clone()
}

fn uuid_of(n: u128) -> Uuid {
    Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0000 | n)
}

/// One user turn, and the tool `get_weather` when `with_tool` holds.
pub(crate) fn hello(with_tool: bool) -> ClientRequest {
    let block = PlainBlock::Text(
        TextBlock::new(BlockId::from_uuid(uuid_of(1)).expect("block"), "hello").expect("text"),
    );
    let human = HumanId::from_uuid(uuid_of(2)).expect("human");
    let entry = EntryId::from_uuid(uuid_of(3)).expect("entry");
    let message = HumanMessage::new(entry, human, vec![block]).expect("message");
    let turn = InputTurn::new(
        TurnId::from_uuid(uuid_of(4)).expect("turn"),
        vec![IncomingEntry::from(message)],
    )
    .expect("turn");
    let id = ConversationId::from_uuid(uuid_of(5)).expect("conversation");
    let conversation =
        Conversation::from_parts(id, vec![Turn::InputTurn(turn)]).expect("conversation");
    let agent = AgentId::from_uuid(uuid_of(6)).expect("agent");
    let tools = if with_tool {
        let name = ToolName::new("get_weather").expect("tool name");
        let parameters = Parameters::new(Vec::new()).expect("parameters");
        vec![ToolSpec::new(name, "Gives the weather", parameters).expect("tool")]
    } else {
        Vec::new()
    };
    ClientRequest::new(
        None,
        Perspective::of(agent).project(&conversation),
        TurnId::from_uuid(uuid_of(7)).expect("reply turn"),
        EntryId::from_uuid(uuid_of(8)).expect("reply entry"),
        tools,
        OutputMode::Plain,
    )
    .expect("request")
}

struct Deltas;

impl StreamSink for Deltas {
    fn send<'a>(&'a mut self, _delta: ResponseDelta) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}
