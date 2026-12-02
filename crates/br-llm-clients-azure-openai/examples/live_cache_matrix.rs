//! Live cache matrix on Azure OpenAI: prints, for each call, the input tokens, the cached input
//! tokens, the output tokens and the request id. It makes real, billed calls (a few dozen, each
//! near 6 000 input tokens) and takes a few minutes.
//!
//! Run (credentials come from the environment only, nothing is printed of them):
//!
//! ```text
//! AZURE_OPENAI_ENDPOINT=<https endpoint> AZURE_OPENAI_API_KEY=<key> \
//! AZURE_OPENAI_API_VERSION=v1 \
//! AZURE_OPENAI_CHAT_DEPLOYMENT=<deployment> \
//! AZURE_OPENAI_RESPONSES_DEPLOYMENT=<deployment> \
//! cargo run -p br-llm-clients-azure-openai --example live_cache_matrix
//! ```
//!
//! The Responses route runs when `AZURE_OPENAI_RESPONSES_DEPLOYMENT` is set; the Chat Completions
//! route always runs. Optional: `MATRIX_GROUPS`, a comma list of `lag`, `loop`, `summary`,
//! `cache_options` (default: all). The groups are those of the example of `br-llm-clients-openai`
//! (see its header); here they run on each route that is set, and `cache_options` runs on the
//! Responses route only. `noban` stands for `ToolBanParameter::Omitted`: no `tool_choice` on the
//! wire.

// The modules of `live_check` and of the shared support hold items that this example does not use.
#![allow(dead_code)]

use std::fmt::Display;
use std::process::ExitCode;

use br_llm_clients_common_call::ObservedClient;

#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/cache_options.rs"]
mod cache_options;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/client_call.rs"]
mod client_call;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/filler.rs"]
mod filler;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/lag.rs"]
mod lag;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/matrix.rs"]
mod matrix;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/provider.rs"]
mod provider;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/quiet.rs"]
mod quiet;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/row.rs"]
mod row;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/summary.rs"]
mod summary;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/thread.rs"]
mod thread;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/tool_loop.rs"]
mod tool_loop;
#[path = "../../br-llm-clients-openai/examples/live_cache_matrix_support/weather.rs"]
mod weather;

#[path = "live_check/setup.rs"]
mod setup;

use provider::{CacheSetting, Provider, Route};
use setup::{Route as AzureRoute, Setup};

pub type Failure = Box<dyn std::error::Error>;

pub(crate) fn fail(error: impl Display) -> String {
    error.to_string()
}

struct Azure(Setup);

impl Azure {
    fn deployment(&self, route: Route) -> Option<&str> {
        match route {
            Route::Chat => Some(self.0.chat_deployment()),
            Route::Responses => self.0.responses_deployment(),
        }
    }
}

impl Provider for Azure {
    fn describe(&self) -> String {
        format!(
            "Azure OpenAI, chat deployment {}, responses deployment {}",
            self.0.chat_deployment(),
            self.0.responses_deployment().unwrap_or("(not set)")
        )
    }

    fn routes(&self) -> Vec<Route> {
        [Route::Responses, Route::Chat]
            .into_iter()
            .filter(|route| self.deployment(*route).is_some())
            .collect()
    }

    fn client(
        &self,
        route: Route,
        cache: &CacheSetting,
    ) -> Result<Box<dyn ObservedClient>, String> {
        let deployment = self
            .deployment(route)
            .ok_or_else(|| format!("no deployment for the {} route", route.name()))?;
        let azure = match route {
            Route::Chat => AzureRoute::ChatCompletions,
            Route::Responses => AzureRoute::Responses,
        };
        let client = self
            .0
            .cached_client(azure, deployment, cache.required, cache.section.clone())
            .map_err(fail)?;
        Ok(Box::new(client))
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let setup = match Setup::from_environment() {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("live cache matrix not started: {error}");
            return ExitCode::FAILURE;
        }
    };
    match matrix::run(&Azure(setup)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("live cache matrix stopped: {reason}");
            ExitCode::FAILURE
        }
    }
}
