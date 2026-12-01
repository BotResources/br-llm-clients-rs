//! Live cache matrix on Vertex AI: prints, for each call, the input tokens, the cache write
//! and read tokens and the request id. It makes real, billed calls (about 60 for the whole
//! matrix, each near 6 000 to 12 000 input tokens) and takes about 15 minutes.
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
//! the groups below (default: all). `VERTEX_AI_LOCATION` picks the endpoint: `global`, or a
//! region such as `us-east5` for the regional endpoint.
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
//! 3. `lag` — the control for the age of a cache entry: the same request sent twice with a
//!    pause of 0, 2, 5, 10 or 20 s between the two, each pause with its own nonce.
//! 4. `loop` — a tool loop of 3 steps sent by `VertexClient` as is, with a long system prompt
//!    (the breakpoint after the system and the tools); once with no pause between the steps,
//!    once with a pause of 10 s. The note of each step gives a digest of the bytes before the
//!    messages, the place of each `cache_control` marker and the beta header list, as the
//!    dialect encodes them.
//! 5. `loop_replay` — the tool loop with no pause, each step sent twice in a row with the same
//!    bytes: whether the entry of a grown request exists at all.
//! 6. `loop_text` — 4 rounds of a user text and an assistant text, no tools, thinking on:
//!    whether any assistant growth loses the cache, or only a tool round.
//! 7. `loop_sysonly` — three requests with the same system and tools and another first user
//!    message each (the second at once, the third after 10 s): whether the system + tools entry
//!    alone is readable. The bulk of the prompt is in the system prompt.
//! 8. `loop_tail`, `loop_prevtail`, `loop_tail_only` — the tool loop with the body reshaped:
//!    a block marker on the last block (top-level member kept); a block marker on the block that
//!    ended the request of the step before (top-level member kept); a block marker on the last
//!    block and no top-level member. With the marker after the system prompt, they use 3, 3 and
//!    2 of the 4 breakpoints.
//! 9. `loop_ordered`, `text_ordered`, `sysonly_ordered` — groups 4, 6 and 7 with the members of
//!    the body written in the order of the prompt (`tools`, `system`, the others, `messages`
//!    last) instead of the sorted order of `serde_json` (`messages` before `system` and `tools`).
//!    The cache markers are those of the dialect. They tell whether the host routes a request by
//!    the first bytes of its body.
//!
//! The note of a loop row gives the first member of the body as sent.

use std::fmt::Display;
use std::process::ExitCode;
use std::time::Duration;

use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_gcp_vertex::HttpClient;
use client_call::Sender;
use form::{Form, Marks, Order};
use tool_loop::LoopRun;

#[path = "live_cache_matrix_support/bytes.rs"]
mod bytes;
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
#[path = "live_cache_matrix_support/lag.rs"]
mod lag;
#[path = "live_cache_matrix_support/quiet.rs"]
mod quiet;
#[path = "live_cache_matrix_support/row.rs"]
mod row;
#[path = "live_cache_matrix_support/setup.rs"]
mod setup;
#[path = "live_cache_matrix_support/summary_pairs.rs"]
mod summary_pairs;
#[path = "live_cache_matrix_support/system_only.rs"]
mod system_only;
#[path = "live_cache_matrix_support/text_loop.rs"]
mod text_loop;
#[path = "live_cache_matrix_support/thread.rs"]
mod thread;
#[path = "live_cache_matrix_support/tool_loop.rs"]
mod tool_loop;
#[path = "live_cache_matrix_support/weather.rs"]
mod weather;

const LOOP_PAUSE: Duration = Duration::from_secs(10);

// The tool loop sent with a reshaped body, one group each (see the head of the file).
const FORM_LOOPS: [(&str, Form); 4] = [
    (
        "loop_tail",
        Form {
            marks: Marks::Tail,
            closing: form::Closing::Merged,
            order: Order::Sorted,
        },
    ),
    (
        "loop_prevtail",
        Form {
            marks: Marks::PrevTail,
            closing: form::Closing::Merged,
            order: Order::Sorted,
        },
    ),
    (
        "loop_tail_only",
        Form {
            marks: Marks::Explicit,
            closing: form::Closing::Merged,
            order: Order::Sorted,
        },
    ),
    (
        "loop_ordered",
        Form {
            marks: Marks::Both,
            closing: form::Closing::Merged,
            order: Order::PromptFirst,
        },
    ),
];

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
    if setup.runs("lag") {
        lag::run(&setup.client(&http)?, &mut table).await?;
    }
    if setup.runs("loop") {
        let client = setup.client(&http)?;
        let dialect = setup.dialect()?;
        for pause in [Duration::ZERO, LOOP_PAUSE] {
            let how = LoopRun {
                group: "loop",
                pause,
                repeat: false,
            };
            tool_loop::run(Sender::Client(&client), &dialect, how, &mut table).await?;
        }
    }
    if setup.runs("loop_replay") {
        let how = LoopRun {
            group: "loop_replay",
            pause: Duration::ZERO,
            repeat: true,
        };
        let client = setup.client(&http)?;
        tool_loop::run(Sender::Client(&client), &setup.dialect()?, how, &mut table).await?;
    }
    if setup.runs("loop_text") {
        let client = setup.client(&http)?;
        let sender = Sender::Client(&client);
        text_loop::run(sender, "loop_text", &setup.dialect()?, &mut table).await?;
    }
    if setup.runs("loop_sysonly") {
        let client = setup.client(&http)?;
        let sender = Sender::Client(&client);
        system_only::run(sender, "loop_sysonly", &setup.dialect()?, &mut table).await?;
    }
    for (group, form) in FORM_LOOPS {
        if setup.runs(group) {
            let spec = setup.form_spec(form, &http)?;
            let how = LoopRun {
                group,
                pause: Duration::ZERO,
                repeat: false,
            };
            let dialect = setup.form_dialect(form)?;
            tool_loop::run(Sender::Spec(&spec), &dialect, how, &mut table).await?;
        }
    }
    let prompt_first = Form::new(Marks::Both, Order::PromptFirst);
    if setup.runs("text_ordered") {
        let spec = setup.form_spec(prompt_first, &http)?;
        let dialect = setup.form_dialect(prompt_first)?;
        text_loop::run(Sender::Spec(&spec), "text_ordered", &dialect, &mut table).await?;
    }
    if setup.runs("sysonly_ordered") {
        let spec = setup.form_spec(prompt_first, &http)?;
        let dialect = setup.form_dialect(prompt_first)?;
        system_only::run(Sender::Spec(&spec), "sysonly_ordered", &dialect, &mut table).await?;
    }
    table.print();
    Ok(())
}
