use std::time::Duration;

use br_llm_clients_common_http::{Endpoint, HttpClient, HttpConfig, Secret};
use br_llm_clients_core::{
    CacheRequirement, Capabilities, Client, ClientRequest, ClientSettings, MaxOutputTokens,
    OutputMode, Parameters, ReasoningLevel, ToolSpec,
};
use br_llm_messages::{
    AgentId, BlockId, Conversation, ConversationId, EntryId, HumanId, HumanMessage, IncomingEntry,
    InputTurn, ModelName, Perspective, PlainBlock, PlainText, TextBlock, ToolName, Turn, TurnId,
    Uuid,
};

use crate::MessagesOptions;
use crate::api_family::ApiFamily;
use crate::client::LiteLlmClient;
use crate::config::LiteLlmConfig;
use crate::test_server::{Reply, TestServer};
use crate::test_support::{KEY, NullSink};

pub(crate) fn messages_client(base: Endpoint) -> LiteLlmClient {
    let settings = ClientSettings::new(
        ModelName::new("claude-group").unwrap(),
        ReasoningLevel::Off,
        CacheRequirement::Required,
        MaxOutputTokens::new(64).unwrap(),
    );
    let config = LiteLlmConfig::new(
        base,
        Secret::new(KEY).unwrap(),
        ApiFamily::Messages(MessagesOptions::new()),
        Capabilities::everything(),
    );
    let http = HttpClient::new(HttpConfig::new(
        Duration::from_secs(5),
        Duration::from_secs(5),
        Duration::from_secs(5),
    ))
    .unwrap();
    LiteLlmClient::new(settings, config, http).unwrap()
}

fn hello_with_rules() -> ClientRequest {
    let human = HumanId::from_uuid(Uuid::now_v7()).unwrap();
    let text = PlainBlock::Text(TextBlock::new(BlockId::mint(), "Hello").unwrap());
    let message = HumanMessage::new(EntryId::mint(), human, vec![text]).unwrap();
    let input = InputTurn::new(TurnId::mint(), vec![IncomingEntry::from(message)]).unwrap();
    let conversation =
        Conversation::from_parts(ConversationId::mint(), vec![Turn::InputTurn(input)]).unwrap();
    let agent = AgentId::from_uuid(Uuid::now_v7()).unwrap();
    let history = Perspective::of(agent).project(&conversation);
    let tool = ToolSpec::new(
        ToolName::new("get_weather").unwrap(),
        "Gives the weather",
        Parameters::new(Vec::new()).unwrap(),
    )
    .unwrap();
    ClientRequest::new(
        Some(PlainText::new("rules").unwrap()),
        history,
        TurnId::mint(),
        EntryId::mint(),
        vec![tool],
        OutputMode::Plain,
    )
    .unwrap()
}

// The library sends the bytes of the dialect as they are: on the Messages route the body
// opens on the tools and the system prompt and closes on the messages.
#[tokio::test]
async fn given_the_messages_route_with_tools_and_a_system_prompt_when_called_then_the_sent_body_opens_on_them_and_closes_on_the_messages()
 {
    let server = TestServer::start(Reply {
        status: "400 Bad Request",
        headers: vec![("content-type", "application/json")],
        body: br#"{"error":{"message":"refused","type":"None","code":"400"}}"#.to_vec(),
    })
    .await;
    let client = messages_client(server.base());
    let _ = client.call(&hello_with_rules(), &mut NullSink).await;
    let bodies = server.bodies();
    let [sent] = bodies.as_slice() else {
        panic!("expected one request, got {}", bodies.len());
    };
    let text = std::str::from_utf8(sent).expect("a UTF-8 body");
    assert!(text.starts_with("{\"tools\":[{"), "{text}");
    let system = text
        .find("}],\"system\":[{\"cache_control\":{\"type\":\"ephemeral\"},\"text\":\"rules\",")
        .expect("the system after the tools");
    let messages = text.find(",\"messages\":[{").expect("the messages");
    assert!(system < messages, "{text}");
    assert!(text.ends_with("\"role\":\"user\"}]}"), "{text}");
}
