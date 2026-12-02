//! Live tool loop on Vertex AI with the cache required: the check of the order of the body
//! members of `br-llm-clients-api-anthropic-messages` 0.4.1 (`tools`, `system`, the others,
//! `messages` last). It sends one tool loop of up to 4 steps through `VertexClient` as is, with
//! a long system prompt, and prints the input, cache write and cache read tokens of each step.
//! It passes when every step after the first reads from the cache. It makes up to 4 real,
//! billed calls of about 7 000 input tokens each.
//!
//! Run (credentials come from the environment only, nothing is printed of them):
//!
//! ```text
//! VERTEX_AI_PROJECT_ID=<project> VERTEX_AI_LOCATION=global VERTEX_AI_MODEL=<model> \
//! VERTEX_AI_CREDENTIALS_FILE=<path to the service account key JSON> \
//! cargo run -p br-llm-clients-gcp-vertex --example live_tool_loop
//! ```
//!
//! The cache lifetime is one hour (the client of the live check that requires the cache); the
//! order of the members does not depend on it.

use std::fmt::Display;
use std::process::ExitCode;
use std::time::Duration;

use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::{OutputMode, Parameter, ParameterKind, Parameters, ToolSpec};
use br_llm_clients_gcp_vertex::HttpClient;
use br_llm_messages::{BlockId, RuntimeToolCall, RuntimeToolResult, ToolName, Uuid};
use serde_json::Value;

#[allow(dead_code)]
#[path = "live_check_support/checks.rs"]
mod checks;
#[allow(dead_code)]
#[path = "live_check_support/env.rs"]
mod env;
#[allow(dead_code)]
#[path = "live_check_support/observed.rs"]
mod observed;
#[allow(dead_code)]
#[path = "live_check_support/report.rs"]
mod report;
#[allow(dead_code)]
#[path = "live_check_support/sink.rs"]
mod sink;
#[allow(dead_code)]
#[path = "live_check_support/thread.rs"]
mod thread;

use crate::report::variant;
use crate::sink::CountingSink;
use crate::thread::{Thread, plain_text};

const MAX_STEPS: usize = 4;
const RULES: u32 = 320;
const TASK: &str = "Give me the weather in Paris, then in Lyon, then in Nice. Call get_weather \
for one city per reply, never two calls in one reply, then answer in one sentence.";

pub(crate) fn fail(error: impl Display) -> String {
    error.to_string()
}

fn main() -> ExitCode {
    let setup = match env::setup() {
        Ok(setup) => setup,
        Err(reason) => {
            eprintln!("live tool loop not started: {reason}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("cannot start the runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(setup)) {
        Ok(()) => {
            println!("PASS every step after the first read from the cache");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("FAIL {reason}");
            ExitCode::FAILURE
        }
    }
}

async fn run(setup: env::Setup) -> Result<(), String> {
    let http = HttpClient::new(
        HttpConfig::new(
            Duration::from_secs(10),
            Duration::from_secs(120),
            Duration::from_secs(120),
        )
        .with_total_timeout(Duration::from_secs(600)),
    )
    .map_err(fail)?;
    let client = setup.one_hour_cache_client(&http)?;
    let system = long_system();
    let tools = vec![weather_tool()?];
    let mut thread = Thread::new()?;
    thread.say(TASK)?;
    let mut misses = Vec::new();
    for step in 1..=MAX_STEPS {
        let request = thread.request(Some(&system), tools.clone(), OutputMode::Plain)?;
        let outcome = checks::call(&client, &request, &mut CountingSink::default()).await;
        let usage = outcome.report().usage().cloned();
        let (_, result) = outcome.into_parts();
        let response =
            result.map_err(|error| format!("step {step} failed with {}", variant(&error)))?;
        let read = usage
            .as_ref()
            .and_then(|usage| usage.cache_read_input_tokens());
        let count = |value: Option<u64>| value.map_or_else(|| "-".to_owned(), |n| n.to_string());
        println!(
            "step {step}: input tokens {}, cache write {}, cache read {}",
            count(usage.as_ref().and_then(|usage| usage.input_tokens())),
            count(
                usage
                    .as_ref()
                    .and_then(|usage| usage.cache_creation_input_tokens())
            ),
            count(read)
        );
        if step > 1 && read.unwrap_or(0) == 0 {
            misses.push(step);
        }
        let results = response
            .runtime_calls()
            .map(fake_weather)
            .collect::<Result<Vec<_>, _>>()?;
        thread.record(response)?;
        if results.is_empty() {
            break;
        }
        thread.deliver(results)?;
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(format!("no cache read at step(s) {misses:?}"))
    }
}

// A system prompt of about 7 000 tokens, with its own nonce, so the run reads no earlier run.
fn long_system() -> String {
    let mut text = format!(
        "Run {}. Use get_weather to know the weather. Never guess it. The archive below is \
         not needed for the task.\n",
        Uuid::now_v7()
    );
    for number in 1..=RULES {
        text.push_str(&format!(
            "Folder {number:04} is on shelf {} of aisle {}, and its label is {}.\n",
            number % 17,
            number % 29,
            number % 13
        ));
    }
    text
}

fn weather_tool() -> Result<ToolSpec, String> {
    let name = ToolName::new("get_weather").map_err(fail)?;
    let city = Parameter::new("city", "The name of the city", true, ParameterKind::String)
        .map_err(fail)?;
    let parameters = Parameters::new(vec![city]).map_err(fail)?;
    ToolSpec::new(name, "Gives the current weather of a city", parameters).map_err(fail)
}

fn fake_weather(call: &RuntimeToolCall) -> Result<RuntimeToolResult, String> {
    let arguments = call.arguments().deserialize_into::<Value>().map_err(fail)?;
    let city = arguments
        .get("city")
        .and_then(Value::as_str)
        .unwrap_or("an unknown city");
    let report = format!("{city}: 18 degrees Celsius, partly cloudy");
    RuntimeToolResult::new(
        BlockId::mint(),
        call.id(),
        call.name().clone(),
        false,
        vec![plain_text(&report)?],
    )
    .map_err(fail)
}
