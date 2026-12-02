use std::time::Duration;

use br_llm_clients_common_call::{CallSpec, RawUsageCell, run_observed};
use br_llm_clients_common_http::HttpClient;
use br_llm_clients_core::{CallOutcome, ClientRequest, OutputMode};
use br_llm_messages::{PlainText, Uuid};

use crate::fail;
use crate::filler::long_context;
use crate::form::{Closing, Form, Marks, Order};
use crate::provider::Provider;
use crate::quiet::Quiet;
use crate::row::Table;
use crate::thread::Thread;
use crate::weather::{results_of, weather_tool};

const GROUP: &str = "summary";
const SHORT: Duration = Duration::from_secs(5);
const LONG: Duration = Duration::from_secs(30);
const QUESTION: &str =
    "What is the weather in Paris? Call get_weather once, then answer in one sentence.";
const SUMMARY: &str = "Summarize the conversation so far in three sentences. Keep the city \
names and the weather reports. Do not call any tool.";

struct Pair {
    form: Form,
    delay: Duration,
    ban: bool,
    control: bool,
}

impl Pair {
    fn label(&self) -> String {
        let marks = match self.form.marks {
            Marks::Automatic => "auto",
            Marks::Explicit => "explicit",
            Marks::Both => "both",
            Marks::Tail => "tail",
            Marks::PrevTail => "prevtail",
        };
        let closing = match self.form.closing {
            Closing::Merged => "merged",
            Closing::Separate => "separate",
        };
        let kind = if self.control {
            "control"
        } else if self.ban {
            "ban"
        } else {
            "noban"
        };
        format!("{marks}/{closing}/{}s/{kind}", self.delay.as_secs())
    }
}

fn pairs() -> Vec<Pair> {
    let mut pairs = Vec::new();
    for marks in [Marks::Automatic, Marks::Explicit, Marks::Both] {
        for closing in [Closing::Merged, Closing::Separate] {
            for delay in [SHORT, LONG] {
                pairs.push(Pair {
                    form: Form {
                        marks,
                        closing,
                        order: Order::PromptFirst,
                    },
                    delay,
                    ban: true,
                    control: false,
                });
            }
        }
    }
    for closing in [Closing::Merged, Closing::Separate] {
        for delay in [SHORT, LONG] {
            pairs.push(Pair {
                form: Form {
                    marks: Marks::Both,
                    closing,
                    order: Order::PromptFirst,
                },
                delay,
                ban: false,
                control: false,
            });
        }
    }
    pairs.push(Pair {
        form: Form {
            marks: Marks::Both,
            closing: Closing::Merged,
            order: Order::PromptFirst,
        },
        delay: SHORT,
        ban: false,
        control: true,
    });
    pairs
}

pub async fn run(
    provider: &dyn Provider,
    http: &HttpClient,
    table: &mut Table,
) -> Result<(), String> {
    for pair in pairs() {
        one_pair(provider, http, &pair, table).await?;
    }
    Ok(())
}

async fn one_pair(
    provider: &dyn Provider,
    http: &HttpClient,
    pair: &Pair,
    table: &mut Table,
) -> Result<(), String> {
    let label = pair.label();
    let spec = provider.form_spec(pair.form, http)?;
    let system = format!(
        "Run {label} {}. Use the tool get_weather to know the weather. Never guess it.",
        Uuid::now_v7()
    );
    let tool = weather_tool()?;
    let mut thread = Thread::new()?;
    thread.say(&format!("{}\n{QUESTION}", long_context("Recipe book")))?;
    let step = thread.request(Some(&system), vec![tool.clone()], OutputMode::Plain)?;
    let outcome = call(&spec, &step, table, &label, "A step", "").await;
    if pair.control {
        std::thread::sleep(pair.delay);
        call(&spec, &step, table, &label, "B same request", "").await;
        return Ok(());
    }
    let (_, result) = outcome.into_parts();
    let Ok(response) = result else {
        return Ok(());
    };
    let results = results_of(&response)?;
    let note = if results.is_empty() {
        "A made no tool call: B ends on its reply"
    } else {
        ""
    };
    thread.record(response)?;
    if !results.is_empty() {
        thread.deliver(results)?;
    }
    std::thread::sleep(pair.delay);
    let summary = thread
        .request(Some(&system), vec![tool], OutputMode::Plain)?
        .with_last_user_text(PlainText::new(SUMMARY).map_err(fail)?)
        .map_err(fail)?;
    let summary = if pair.ban {
        summary.with_tool_calls_forbidden()
    } else {
        summary
    };
    call(&spec, &summary, table, &label, "B text summary", note).await;
    Ok(())
}

async fn call(
    spec: &CallSpec,
    request: &ClientRequest,
    table: &mut Table,
    label: &str,
    step: &str,
    note: &str,
) -> CallOutcome {
    let cell = RawUsageCell::new();
    let outcome = run_observed(spec, request, &mut Quiet, &cell).await;
    table.add(GROUP, label, step, &outcome, &cell, note);
    outcome
}
