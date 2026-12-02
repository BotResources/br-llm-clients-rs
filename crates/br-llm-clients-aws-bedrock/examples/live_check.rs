use std::fmt::Display;
use std::process::ExitCode;
use std::time::Duration;

use br_llm_clients_aws_bedrock::HttpClient;
use br_llm_clients_common_http::HttpConfig;
use br_llm_clients_core::CacheRequirement;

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

const MISSING_MODEL: &str = "eu.anthropic.claude-does-not-exist";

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
    let mut passed = true;
    for path in &setup.paths {
        passed &= run_path(&setup, path, &http).await?;
    }
    println!("{}", if passed { "ALL PASSED" } else { "SOME FAILED" });
    Ok(passed)
}

async fn run_path(setup: &env::Setup, path: &env::Path, http: &HttpClient) -> Result<bool, String> {
    let bedrock = setup.client(path, &setup.model, CacheRequirement::NotRequired, http)?;
    let cached = setup.client(path, &setup.model, CacheRequirement::Required, http)?;
    let cached_one_hour = setup.client_with_cache(
        path,
        &setup.model,
        CacheRequirement::Required,
        env::one_hour(),
        http,
    )?;
    let missing = setup.client(path, MISSING_MODEL, CacheRequirement::NotRequired, http)?;
    let label = path.label;
    println!("== {label}: {bedrock:?}");
    let verdicts = [
        verdict(label, "plain answer", checks::plain(&bedrock).await),
        verdict(label, "streaming", checks::streaming(&bedrock).await),
        verdict(label, "tool call", tools::tool_call(&bedrock).await),
        verdict(label, "usage", checks::usage(&bedrock).await),
        verdict(
            label,
            "cache read",
            cache::cache_read(&cached, env::caches(&setup.model)).await,
        ),
        verdict(
            label,
            "cache read of one hour",
            cache::cache_read(&cached_one_hour, env::caches(&setup.model)).await,
        ),
        verdict(
            label,
            "tool ban and cache read (g)",
            if env::caches(&setup.model) {
                tool_ban::tool_ban_cache_read(&cached).await
            } else {
                println!("  the model declares no cache: nothing to check");
                Ok(())
            },
        ),
        verdict(
            label,
            "native compaction round trip (h)",
            compaction::native_round_trip(&bedrock, br_llm_clients_aws_bedrock::PROVIDER_NAME)
                .await,
        ),
        verdict(label, "error case", checks::missing_model(&missing).await),
    ];
    Ok(verdicts.iter().all(|passed| *passed))
}

fn verdict(label: &str, name: &str, outcome: Result<(), String>) -> bool {
    match outcome {
        Ok(()) => {
            println!("PASS [{label}] {name}");
            true
        }
        Err(reason) => {
            println!("FAIL [{label}] {name}: {reason}");
            false
        }
    }
}
