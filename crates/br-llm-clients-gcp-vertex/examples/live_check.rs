use std::fmt::Display;
use std::process::ExitCode;
use std::time::Duration;

use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_gcp_vertex::HttpClient;

#[path = "live_check_support/cache.rs"]
mod cache;
#[path = "live_check_support/checks.rs"]
mod checks;
#[path = "live_check_support/compaction.rs"]
mod compaction;
#[path = "live_check_support/env.rs"]
mod env;
#[path = "live_check_support/observed.rs"]
mod observed;
#[path = "live_check_support/report.rs"]
mod report;
#[path = "live_check_support/sink.rs"]
mod sink;
#[path = "live_check_support/thread.rs"]
mod thread;
#[path = "live_check_support/tool_ban.rs"]
mod tool_ban;
#[path = "live_check_support/tools.rs"]
mod tools;

const MISSING_MODEL: &str = "claude-does-not-exist";

pub(crate) fn fail(error: impl Display) -> String {
    error.to_string()
}

fn main() -> ExitCode {
    let setup = match env::setup() {
        Ok(setup) => setup,
        Err(reason) => {
            eprintln!("live check not started: {reason}");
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
    match runtime.block_on(run_checks(setup)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(reason) => {
            eprintln!("live check stopped: {reason}");
            ExitCode::FAILURE
        }
    }
}

async fn run_checks(setup: env::Setup) -> Result<bool, String> {
    let http = HttpClient::new(
        HttpConfig::new(
            Duration::from_secs(10),
            Duration::from_secs(120),
            Duration::from_secs(120),
        )
        .with_total_timeout(Duration::from_secs(600)),
    )
    .map_err(fail)?;
    let vertex = setup.client(&setup.model, &http)?;
    let one_hour = setup.one_hour_cache_client(&http)?;
    let missing = setup.client(MISSING_MODEL, &http)?;
    println!("== {vertex:?}");
    let verdicts = [
        verdict("plain answer", checks::plain(&vertex).await),
        verdict("streaming", checks::streaming(&vertex).await),
        verdict("tool call", tools::tool_call(&vertex).await),
        verdict("usage", checks::usage(&vertex).await),
        verdict(
            "cache of one hour, sent twice",
            cache::one_hour_twice(&one_hour).await,
        ),
        verdict(
            "tool ban and cache read (g)",
            tool_ban::tool_ban_cache_read(&one_hour).await,
        ),
        verdict(
            "native compaction round trip (h)",
            compaction::native_round_trip(&vertex, br_llm_clients_gcp_vertex::PROVIDER_NAME).await,
        ),
        verdict("error case", checks::missing_model(&missing).await),
    ];
    let passed = verdicts.iter().all(|passed| *passed);
    println!("{}", if passed { "ALL PASSED" } else { "SOME FAILED" });
    Ok(passed)
}

fn verdict(name: &str, outcome: Result<(), String>) -> bool {
    match outcome {
        Ok(()) => {
            println!("PASS {name}");
            true
        }
        Err(reason) => {
            println!("FAIL {name}: {reason}");
            false
        }
    }
}
