use br_llm_clients_common_call::{Map, RawUsageCell, Value};
use br_llm_clients_core::CallOutcome;

pub struct Row {
    group: String,
    variant: String,
    step: String,
    input: String,
    cached: String,
    output: String,
    request_id: String,
    note: String,
}

#[derive(Default)]
pub struct Table {
    rows: Vec<Row>,
}

const HEADER: &str = "group              | variant                       | step               |  input | cached | output | request id                        | note";

impl Table {
    /// Adds the row of one call and prints it at once (the table is printed again at the end).
    pub fn add(
        &mut self,
        row: (&str, &str, &str),
        outcome: &CallOutcome,
        cell: &RawUsageCell,
        note: &str,
    ) {
        let usage = cell.get().unwrap_or_default();
        let mut notes = Vec::new();
        if let Err(error) = outcome.result() {
            notes.push(format!("ERROR {error}"));
        }
        if !note.is_empty() {
            notes.push(note.to_owned());
        }
        let (group, variant, step) = row;
        let row = Row {
            group: group.to_owned(),
            variant: variant.to_owned(),
            step: step.to_owned(),
            input: first(&usage, &[&["input_tokens"], &["prompt_tokens"]]),
            cached: first(
                &usage,
                &[
                    &["input_tokens_details", "cached_tokens"],
                    &["prompt_tokens_details", "cached_tokens"],
                ],
            ),
            output: first(&usage, &[&["output_tokens"], &["completion_tokens"]]),
            request_id: outcome.report().request_id().unwrap_or("-").to_owned(),
            note: notes.join("; "),
        };
        println!("{}", line(&row));
        self.rows.push(row);
    }

    /// Adds a row that is not a call (a stop or a remark).
    pub fn note(&mut self, group: &str, variant: &str, note: &str) {
        let dash = || "-".to_owned();
        let row = Row {
            group: group.to_owned(),
            variant: variant.to_owned(),
            step: dash(),
            input: dash(),
            cached: dash(),
            output: dash(),
            request_id: dash(),
            note: note.to_owned(),
        };
        println!("{}", line(&row));
        self.rows.push(row);
    }

    pub fn print(&self) {
        println!();
        println!("{HEADER}");
        for row in &self.rows {
            println!("{}", line(row));
        }
    }
}

fn line(row: &Row) -> String {
    format!(
        "{:<18} | {:<29} | {:<18} | {:>6} | {:>6} | {:>6} | {:<33} | {}",
        row.group,
        row.variant,
        row.step,
        row.input,
        row.cached,
        row.output,
        row.request_id,
        row.note
    )
}

// The Responses route names its counts `input_tokens` and `output_tokens`; the Chat Completions
// route names them `prompt_tokens` and `completion_tokens`. The first path that holds a number wins.
fn first(usage: &Map<String, Value>, paths: &[&[&str]]) -> String {
    paths
        .iter()
        .find_map(|path| {
            let mut at = usage.get(*path.first()?)?;
            for name in path.iter().skip(1) {
                at = at.get(*name)?;
            }
            at.as_u64()
        })
        .map_or_else(|| "-".to_owned(), |value| value.to_string())
}
