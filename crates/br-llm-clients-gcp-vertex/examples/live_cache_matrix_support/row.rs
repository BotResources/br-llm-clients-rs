use br_llm_clients_common_call::{Map, RawUsageCell, Value};
use br_llm_clients_core::CallOutcome;

pub struct Row {
    group: String,
    variant: String,
    step: String,
    input: String,
    write: String,
    read: String,
    request_id: String,
    note: String,
}

#[derive(Default)]
pub struct Table {
    rows: Vec<Row>,
}

impl Table {
    /// Adds the row of one call and prints it at once (the table is printed again at the end).
    pub fn add(
        &mut self,
        group: &str,
        variant: &str,
        step: &str,
        outcome: &CallOutcome,
        cell: &RawUsageCell,
        note: &str,
    ) {
        let usage = cell.get().unwrap_or_default();
        let mut notes = Vec::new();
        if let Some(ttl) = ttl_of(&usage) {
            notes.push(ttl);
        }
        if let Some(iterations) = iterations_of(&usage) {
            notes.push(iterations);
        }
        if let Err(error) = outcome.result() {
            notes.push(format!("ERROR {error}"));
        }
        if !note.is_empty() {
            notes.push(note.to_owned());
        }
        let row = Row {
            group: group.to_owned(),
            variant: variant.to_owned(),
            step: step.to_owned(),
            input: count(&usage, "input_tokens"),
            write: count(&usage, "cache_creation_input_tokens"),
            read: count(&usage, "cache_read_input_tokens"),
            request_id: outcome.report().request_id().unwrap_or("-").to_owned(),
            note: notes.join("; "),
        };
        println!("{}", line(&row));
        self.rows.push(row);
    }

    /// Adds a row that is not a call (a stop or a remark).
    pub fn note(&mut self, group: &str, variant: &str, note: &str) {
        let row = Row {
            group: group.to_owned(),
            variant: variant.to_owned(),
            step: "-".to_owned(),
            input: "-".to_owned(),
            write: "-".to_owned(),
            read: "-".to_owned(),
            request_id: "-".to_owned(),
            note: note.to_owned(),
        };
        println!("{}", line(&row));
        self.rows.push(row);
    }

    pub fn print(&self) {
        println!();
        println!("{}", HEADER);
        for row in &self.rows {
            println!("{}", line(row));
        }
    }
}

const HEADER: &str = "group      | variant                       | step               |  input |  write |   read | request id                        | note";

fn line(row: &Row) -> String {
    format!(
        "{:<10} | {:<29} | {:<18} | {:>6} | {:>6} | {:>6} | {:<33} | {}",
        row.group, row.variant, row.step, row.input, row.write, row.read, row.request_id, row.note
    )
}

fn count(usage: &Map<String, Value>, name: &str) -> String {
    usage
        .get(name)
        .and_then(Value::as_u64)
        .map_or_else(|| "-".to_owned(), |value| value.to_string())
}

fn ttl_of(usage: &Map<String, Value>) -> Option<String> {
    let creation = usage.get("cache_creation")?.as_object()?;
    let five = creation
        .get("ephemeral_5m_input_tokens")
        .and_then(Value::as_u64);
    let hour = creation
        .get("ephemeral_1h_input_tokens")
        .and_then(Value::as_u64);
    Some(format!(
        "write 5m {} 1h {}",
        five.unwrap_or(0),
        hour.unwrap_or(0)
    ))
}

// A compaction reply puts its cost in `usage.iterations`; the top-level counts are 0.
fn iterations_of(usage: &Map<String, Value>) -> Option<String> {
    let iterations = usage.get("iterations")?.as_array()?;
    let parts: Vec<String> = iterations
        .iter()
        .map(|iteration| {
            let get = |name: &str| {
                iteration
                    .get(name)
                    .and_then(Value::as_u64)
                    .map_or_else(|| "-".to_owned(), |value| value.to_string())
            };
            format!(
                "{} in {} write {} read {} out {}",
                iteration.get("type").and_then(Value::as_str).unwrap_or("?"),
                get("input_tokens"),
                get("cache_creation_input_tokens"),
                get("cache_read_input_tokens"),
                get("output_tokens")
            )
        })
        .collect();
    Some(format!("iterations [{}]", parts.join(", ")))
}
