//! Live cache matrix on Amazon Bedrock (the Messages API of the runtime host of a region): the
//! same groups, requests and columns as the example `live_cache_matrix` of
//! `br-llm-clients-gcp-vertex` (see the head of that file for the groups), sent through
//! `BedrockClient`, and through a call spec of the same endpoint and API key for the reshaped
//! bodies. The group code is the one of the Vertex example, included by path; only
//! `live_cache_matrix_support/setup.rs` is of this crate. It makes real, billed calls.
//!
//! Run (one command; the credential comes from the environment only, nothing is printed of it):
//!
//! ```text
//! AWS_REGION=<region> BEDROCK_MODEL=<inference profile id> \
//! AWS_BEARER_TOKEN_BEDROCK=<Bedrock API key> \
//! cargo run -p br-llm-clients-aws-bedrock --example live_cache_matrix
//! ```
//!
//! `BEDROCK_MODEL` is an inference profile id: a geography prefix, `anthropic.`, then the model,
//! for example `eu.anthropic.claude-haiku-5-5` or `global.anthropic.claude-sonnet-5-5`. Thinking is
//! on (`Low`) for every model that takes it. Instead of the API key, `AWS_ACCESS_KEY_ID` and
//! `AWS_SECRET_ACCESS_KEY` (and `AWS_SESSION_TOKEN`) sign the calls of the client with SigV4; the
//! groups with a reshaped body (`summary`, `loop_tail`, `loop_prevtail`, `loop_tail_only`, the
//! `*_ordered` groups) then stop the run, as the signer of the crate is not public. Optional:
//! `AWS_BEDROCK_CACHE` (the cache lifetime of the crate, for example `{"messages":{"ttl":"1h"}}`;
//! default 5 minutes), `BEDROCK_ENDPOINT` (another base), `MATRIX_GROUPS` (a comma list of the
//! groups; default: all).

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
