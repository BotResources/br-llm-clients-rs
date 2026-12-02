use std::time::Duration;

use br_llm_clients_common_call::Value;
use br_llm_clients_core::OutputMode;
use br_llm_messages::Uuid;
use serde_json::json;

use crate::client_call::client_call;
use crate::filler::long_context;
use crate::provider::{CacheSetting, Provider, Route};
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::weather_tool;

const GROUP: &str = "options";
const QUESTION: &str = "Which recipe has the most steps? Answer in one sentence.";

fn cases() -> Vec<(&'static str, CacheSetting)> {
    let required = |section: Option<Value>| CacheSetting {
        required: true,
        section,
    };
    vec![
        (
            "not required, key + explicit",
            CacheSetting {
                required: false,
                section: Some(json!({"responses": {"key": "matrix-key", "mode": "explicit"}})),
            },
        ),
        ("required, no section", required(None)),
        (
            "required, key only",
            required(Some(json!({"responses": {"key": "matrix-key"}}))),
        ),
        (
            "required, mode implicit",
            required(Some(json!({"responses": {"mode": "implicit"}}))),
        ),
        (
            "required, mode explicit",
            required(Some(json!({"responses": {"mode": "explicit"}}))),
        ),
        (
            "required, key + explicit",
            required(Some(
                json!({"responses": {"key": "matrix-key", "mode": "explicit"}}),
            )),
        ),
    ]
}

// The `responses` cache options set through the client settings: the same request twice for
// each case, with its own nonce. A refusal of a mode by the model shows as an ERROR in the note.
pub async fn run(provider: &dyn Provider, table: &mut Table) -> Result<(), String> {
    for (label, setting) in cases() {
        let client = provider.client(Route::Responses, &setting)?;
        let system = format!(
            "Run options {}. Answer from the notes.\n{}",
            Uuid::now_v7(),
            long_context("Recipe book")
        );
        let mut thread = Thread::new()?;
        thread.say(QUESTION)?;
        let request = thread.request(Some(&system), vec![weather_tool()?], OutputMode::Plain)?;
        client_call(&*client, &request, table, (GROUP, label, "1 first"), "").await;
        std::thread::sleep(Duration::from_secs(3));
        client_call(
            &*client,
            &request,
            table,
            (GROUP, label, "2 same again"),
            "",
        )
        .await;
    }
    Ok(())
}
