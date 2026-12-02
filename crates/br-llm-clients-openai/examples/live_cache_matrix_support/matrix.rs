use std::time::Duration;

use crate::cache_options;
use crate::lag;
use crate::provider::{CacheSetting, Provider, Route};
use crate::row::Table;
use crate::summary;
use crate::tool_loop;

const ALL: [&str; 4] = ["lag", "loop", "summary", "cache_options"];

fn wanted() -> Vec<String> {
    match std::env::var("MATRIX_GROUPS") {
        Ok(list) if !list.trim().is_empty() => {
            list.split(',').map(|name| name.trim().to_owned()).collect()
        }
        _ => ALL.iter().map(|name| (*name).to_owned()).collect(),
    }
}

// Groups 1 to 3 run on each route the provider serves (the group 5 of the brief is the same
// `loop` and `summary` on the Chat route). Group 4 is on the Responses route only.
pub async fn run(provider: &dyn Provider) -> Result<(), String> {
    println!("{}", provider.describe());
    let groups = wanted();
    let has = |name: &str| groups.iter().any(|group| group == name);
    let mut table = Table::default();
    let plain = CacheSetting {
        required: false,
        section: None,
    };
    for route in provider.routes() {
        let client = provider.client(route, &plain)?;
        let group = |name: &str| format!("{}/{name}", route.name());
        if has("lag") {
            lag::run(&group("lag"), &*client, &mut table).await?;
        }
        if has("loop") {
            for pause in [0, 10] {
                let name = group("loop");
                tool_loop::run(&name, &*client, Duration::from_secs(pause), &mut table).await?;
            }
        }
        if has("summary") {
            summary::run(&group("summary"), &*client, &mut table).await?;
        }
    }
    if has("cache_options") {
        if provider.routes().contains(&Route::Responses) {
            cache_options::run(provider, &mut table).await?;
        } else {
            table.note(
                "options",
                "-",
                "skipped: the provider serves no Responses route",
            );
        }
    }
    table.print();
    Ok(())
}
