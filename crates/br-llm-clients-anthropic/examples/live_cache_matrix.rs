//! Live cache matrix on the Anthropic first-party API: the same groups, requests and columns as
//! the example `live_cache_matrix` of `br-llm-clients-gcp-vertex` (see the head of that file for
//! the groups), sent through `AnthropicClient` and through a call spec of the same endpoint and
//! key for the reshaped bodies. It is the control of the Vertex matrix: the same bytes on the
//! first-party API. The group code is the one of the Vertex example, included by path; only
//! `live_cache_matrix_support/setup.rs` is of this crate. It makes real, billed calls.
//!
//! Run (one command; the key comes from the environment only, nothing is printed of it):
//!
//! ```text
//! ANTHROPIC_API_KEY=<key> \
//! cargo run -p br-llm-clients-anthropic --example live_cache_matrix
//! ```
//!
//! Optional: `ANTHROPIC_MODEL` (default `claude-opus-5-5`); `ANTHROPIC_BASE_URL` (default
//! `https://api.anthropic.com/`); `ANTHROPIC_AUTH` (`x-api-key`, the default, or `bearer`);
//! `ANTHROPIC_WORKSPACE_ID`; `MATRIX_GROUPS`, a comma list of the groups (default: all).

use std::fmt::Display;
use std::process::ExitCode;

#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/bytes.rs"]
mod bytes;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/client_call.rs"]
mod client_call;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/compaction_after_reply.rs"]
mod compaction_after_reply;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/filler.rs"]
mod filler;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/form.rs"]
mod form;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/lag.rs"]
mod lag;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/matrix.rs"]
mod matrix;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/provider.rs"]
mod provider;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/quiet.rs"]
mod quiet;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/row.rs"]
mod row;
#[path = "live_cache_matrix_support/setup.rs"]
mod setup;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/summary_pairs.rs"]
mod summary_pairs;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/system_only.rs"]
mod system_only;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/text_loop.rs"]
mod text_loop;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/thread.rs"]
mod thread;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/tool_loop.rs"]
mod tool_loop;
#[path = "../../br-llm-clients-gcp-vertex/examples/live_cache_matrix_support/weather.rs"]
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
    match runtime.block_on(matrix::run(&setup)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("live cache matrix stopped: {reason}");
            ExitCode::FAILURE
        }
    }
}
