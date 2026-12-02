use std::time::Duration;

use br_llm_clients_common_http::{HttpClient, HttpConfig};

use crate::client_call::Sender;
use crate::form::{Form, Marks, Order};
use crate::provider::{Provider, form_dialect};
use crate::tool_loop;
use crate::tool_loop::LoopRun;
use crate::{compaction_after_reply, fail, lag, row, summary_pairs, system_only, text_loop};

const GROUPS: &str = "MATRIX_GROUPS";
const LOOP_PAUSE: Duration = Duration::from_secs(10);

// The tool loop sent with a reshaped body, one group each.
const FORM_LOOPS: [(&str, Form); 4] = [
    ("loop_tail", Form::new(Marks::Tail, Order::Sorted)),
    ("loop_prevtail", Form::new(Marks::PrevTail, Order::Sorted)),
    ("loop_tail_only", Form::new(Marks::Explicit, Order::Sorted)),
    ("loop_ordered", Form::new(Marks::Both, Order::PromptFirst)),
];

/// The groups named by `MATRIX_GROUPS` (a comma list), or all of them.
struct Selection(Option<Vec<String>>);

impl Selection {
    fn from_env() -> Self {
        Self(std::env::var(GROUPS).ok().and_then(|list| {
            let names: Vec<String> = list
                .split(',')
                .map(|name| name.trim().to_owned())
                .filter(|name| !name.is_empty())
                .collect();
            (!names.is_empty()).then_some(names)
        }))
    }

    fn runs(&self, group: &str) -> bool {
        self.0
            .as_ref()
            .is_none_or(|names| names.iter().any(|name| name == group))
    }
}

/// Runs the selected groups against `provider` and prints the table.
pub async fn run(provider: &dyn Provider) -> Result<(), String> {
    let http = HttpClient::new(
        HttpConfig::new(
            Duration::from_secs(10),
            Duration::from_secs(180),
            Duration::from_secs(180),
        )
        .with_total_timeout(Duration::from_secs(600)),
    )
    .map_err(fail)?;
    let selection = Selection::from_env();
    println!("{}", provider.describe());
    let mut table = row::Table::default();
    if selection.runs("summary") {
        summary_pairs::run(provider, &http, &mut table).await?;
    }
    if selection.runs("compaction") {
        let client = provider.client(&http)?;
        compaction_after_reply::run(client.as_ref(), provider.name(), &mut table).await?;
    }
    if selection.runs("lag") {
        lag::run(provider.client(&http)?.as_ref(), &mut table).await?;
    }
    if selection.runs("loop") {
        let client = provider.client(&http)?;
        let dialect = provider.dialect()?;
        for pause in [Duration::ZERO, LOOP_PAUSE] {
            let how = LoopRun {
                group: "loop",
                pause,
                repeat: false,
            };
            tool_loop::run(Sender::Client(client.as_ref()), &dialect, how, &mut table).await?;
        }
    }
    if selection.runs("loop_replay") {
        let how = LoopRun {
            group: "loop_replay",
            pause: Duration::ZERO,
            repeat: true,
        };
        let client = provider.client(&http)?;
        let sender = Sender::Client(client.as_ref());
        tool_loop::run(sender, &provider.dialect()?, how, &mut table).await?;
    }
    if selection.runs("loop_text") {
        let client = provider.client(&http)?;
        let sender = Sender::Client(client.as_ref());
        text_loop::run(sender, "loop_text", &provider.dialect()?, &mut table).await?;
    }
    if selection.runs("loop_sysonly") {
        let client = provider.client(&http)?;
        let sender = Sender::Client(client.as_ref());
        system_only::run(sender, "loop_sysonly", &provider.dialect()?, &mut table).await?;
    }
    for (group, form) in FORM_LOOPS {
        if selection.runs(group) {
            let spec = provider.form_spec(form, &http)?;
            let how = LoopRun {
                group,
                pause: Duration::ZERO,
                repeat: false,
            };
            let dialect = form_dialect(provider, form)?;
            tool_loop::run(Sender::Spec(&spec), &dialect, how, &mut table).await?;
        }
    }
    let prompt_first = Form::new(Marks::Both, Order::PromptFirst);
    if selection.runs("text_ordered") {
        let spec = provider.form_spec(prompt_first, &http)?;
        let dialect = form_dialect(provider, prompt_first)?;
        text_loop::run(Sender::Spec(&spec), "text_ordered", &dialect, &mut table).await?;
    }
    if selection.runs("sysonly_ordered") {
        let spec = provider.form_spec(prompt_first, &http)?;
        let dialect = form_dialect(provider, prompt_first)?;
        system_only::run(Sender::Spec(&spec), "sysonly_ordered", &dialect, &mut table).await?;
    }
    table.print();
    Ok(())
}
