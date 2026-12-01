//! Live cache matrix on Vertex AI: prints, for each call, the input tokens, the cache write
//! and read tokens and the request id. It makes real, billed calls (about 45 for the whole
//! matrix, each near 6 000 input tokens) and takes about 10 minutes.
//!
//! Run (one command; credentials come from the environment only, nothing is printed of them):
//!
//! ```text
//! VERTEX_AI_PROJECT_ID=<project> VERTEX_AI_LOCATION=global \
//! VERTEX_AI_CREDENTIALS_FILE=<path to the service account key JSON> \
//! cargo run -p br-llm-clients-gcp-vertex --example live_cache_matrix
//! ```
//!
//! Optional: `VERTEX_AI_MODEL` (default `claude-opus-5-5`); `MATRIX_GROUPS`, a comma list of
//! `summary`, `compaction`, `loop` (default: all three).
//!
//! Groups:
//! 1. `summary` — the text summary pair. Call A is the first step of a tool loop; call B is
//!    the text summary request on the same thread (the step history, its tool result, then a
//!    closing user text). Each pair has its own nonce at the head of the system prompt, so no
//!    pair reads another pair's cache. The forms: block markers `auto` (top-level automatic
//!    `cache_control` only), `explicit` (block markers only, with one on the last block),
//!    `both` (what the dialect sends since 6b7e8b8); the closing text `merged` into the last
//!    user message or `separate` (its own user message); a 5 s or 30 s delay between A and B;
//!    the tool ban (`tool_choice` none, as the client sends a summary) or not. A `control`
//!    pair sends call A twice.
//! 2. `compaction` — a native compaction of a history that ends with an assistant reply,
//!    sent by `VertexClient` as is, then two calls after it.
//! 3. `loop` — a tool loop of 3 steps sent by `VertexClient` as is, with a long system prompt
//!    (the breakpoint after the system and the tools).

use std::fmt::Display;
use std::process::ExitCode;
use std::time::Duration;

use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_gcp_vertex::HttpClient;

#[path = "live_cache_matrix_support/client_call.rs"]
mod client_call;
#[path = "live_cache_matrix_support/compaction_after_reply.rs"]
mod compaction_after_reply;
#[path = "live_cache_matrix_support/filler.rs"]
mod filler;
#[path = "live_cache_matrix_support/form.rs"]
mod form;
#[path = "live_cache_matrix_support/google_token.rs"]
mod google_token;
#[path = "live_cache_matrix_support/quiet.rs"]
mod quiet;
#[path = "live_cache_matrix_support/row.rs"]
mod row;
#[path = "live_cache_matrix_support/setup.rs"]
mod setup;
#[path = "live_cache_matrix_support/summary_pairs.rs"]
mod summary_pairs;
#[path = "live_cache_matrix_support/thread.rs"]
mod thread;
#[path = "live_cache_matrix_support/tool_loop.rs"]
mod tool_loop;
#[path = "live_cache_matrix_support/weather.rs"]
mod weather;

pub(crate) fn fail(error: impl Display) -> String {
    error.to_string()
}

fn main() -> ExitCode {
    let setup = match setup::setup() {
        Ok(setup) => setup,
        Err(reason) => {
            eprintln!("live cache matrix not started: {reason}");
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
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("live cache matrix stopped: {reason}");
            ExitCode::FAILURE
        }
    }
}

async fn run(setup: setup::Setup) -> Result<(), String> {
    let http = HttpClient::new(
        HttpConfig::new(
            Duration::from_secs(10),
            Duration::from_secs(180),
            Duration::from_secs(180),
        )
        .with_total_timeout(Duration::from_secs(600)),
    )
    .map_err(fail)?;
    println!("model {}, location {}", setup.model(), setup.location());
    let mut table = row::Table::default();
    if setup.runs("summary") {
        summary_pairs::run(&setup, &http, &mut table).await?;
    }
    if setup.runs("compaction") {
        compaction_after_reply::run(&setup.client(&http)?, &mut table).await?;
    }
    if setup.runs("loop") {
        tool_loop::run(&setup.client(&http)?, &mut table).await?;
    }
    table.print();
    Ok(())
}
