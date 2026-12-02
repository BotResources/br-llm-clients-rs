//! Live cache matrix on OpenAI (Responses route): prints, for each call, the input tokens,
//! the cached input tokens, the output tokens and the request id. It makes real, billed calls
//! (a few dozen, each near 6 000 input tokens) and takes a few minutes.
//!
//! Run (credentials come from the environment only, nothing is printed of them):
//!
//! ```text
//! OPENAI_API_KEY=<key> OPENAI_MODEL=gpt-5.4-mini \
//! cargo run -p br-llm-clients-openai --example live_cache_matrix
//! ```
//!
//! Optional: `OPENAI_BASE_URL`; `MATRIX_GROUPS`, a comma list of `lag`, `loop`, `summary`,
//! `cache_options` (default: all).
//!
//! Groups:
//! 1. `lag` — the same request twice, with a pause of 0, 5 or 20 s between the two.
//! 2. `loop` — a tool loop of 3 steps (no pause, then a pause of 10 s): cached tokens at each step.
//! 3. `summary` — call 1 is the first step of a tool loop, call 2 the step after the tool result,
//!    call 3 the closing request: call 2 plus one last user text with tool calls forbidden
//!    (`ban`, `tool_choice` none), the same without the ban (`noban`), or call 2 again
//!    (`control`). The question: does forbidding tools lose the cache?
//! 4. `cache_options` — the `responses` cache options (`key`, `mode`) in the client settings,
//!    the same request twice for each case.
//!
//! The groups are shared with the example `live_cache_matrix` of `br-llm-clients-azure-openai`
//! (`live_cache_matrix_support/` is read from this crate). This crate has no setting for the
//! ban parameter (`ToolBanParameter`), so `noban` stands for `Omitted`: no `tool_choice` on the
//! wire.

// The modules of `live_check` and of the shared support hold items that this example does not use.
#![allow(dead_code)]

use std::fmt::Display;
use std::process::ExitCode;

use br_llm_clients_common_call::ObservedClient;

#[path = "live_cache_matrix_support/cache_options.rs"]
mod cache_options;
#[path = "live_cache_matrix_support/client_call.rs"]
mod client_call;
#[path = "live_cache_matrix_support/filler.rs"]
mod filler;
#[path = "live_cache_matrix_support/lag.rs"]
mod lag;
#[path = "live_cache_matrix_support/matrix.rs"]
mod matrix;
#[path = "live_cache_matrix_support/provider.rs"]
mod provider;
#[path = "live_cache_matrix_support/quiet.rs"]
mod quiet;
#[path = "live_cache_matrix_support/row.rs"]
mod row;
#[path = "live_cache_matrix_support/summary.rs"]
mod summary;
#[path = "live_cache_matrix_support/thread.rs"]
mod thread;
#[path = "live_cache_matrix_support/tool_loop.rs"]
mod tool_loop;
#[path = "live_cache_matrix_support/weather.rs"]
mod weather;

#[path = "live_check/base.rs"]
mod base;
#[path = "live_check/setup.rs"]
mod setup;

use provider::{CacheSetting, Provider, Route};

pub type Failure = Box<dyn std::error::Error>;

pub(crate) fn fail(error: impl Display) -> String {
    error.to_string()
}

struct OpenAi(setup::Setup);

impl Provider for OpenAi {
    fn describe(&self) -> String {
        format!("OpenAI, model {}", self.0.model())
    }

    fn routes(&self) -> Vec<Route> {
        vec![Route::Responses]
    }

    fn client(
        &self,
        _route: Route,
        cache: &CacheSetting,
    ) -> Result<Box<dyn ObservedClient>, String> {
        let client = self
            .0
            .cached_client(cache.required, cache.section.clone())
            .map_err(fail)?;
        Ok(Box::new(client))
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let setup = match setup::Setup::from_environment() {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("live cache matrix not started: {error}");
            return ExitCode::FAILURE;
        }
    };
    match matrix::run(&OpenAi(setup)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("live cache matrix stopped: {reason}");
            ExitCode::FAILURE
        }
    }
}
