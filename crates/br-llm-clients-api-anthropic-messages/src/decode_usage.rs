use br_llm_clients_common_call::PayloadError;
use br_llm_messages::Usage;
use serde_json::Value;

use crate::decode_fields::{Fields, malformed};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UsageRecord {
    input: Option<u64>,
    cache_read: Option<u64>,
    cache_creation: Option<u64>,
    output: Option<u64>,
    thinking: Option<u64>,
    compaction: Option<Counts>,
}

/// The counts of the `compaction` entries of `usage.iterations`, summed. The top-level fields
/// leave them out: they hold the other iterations (the reply), and are zero for a request whose
/// only work is a compaction.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Counts {
    input: u64,
    cache_read: u64,
    cache_creation: u64,
    output: u64,
}

impl UsageRecord {
    pub(crate) fn merge(&mut self, usage: Option<&Value>) -> Result<(), PayloadError> {
        let fields = match usage {
            None | Some(Value::Null) => return Ok(()),
            Some(Value::Object(fields)) => fields,
            Some(_) => return Err(malformed("the usage is neither an object nor null")),
        };
        replace(&mut self.input, fields, "input_tokens")?;
        replace(&mut self.cache_read, fields, "cache_read_input_tokens")?;
        replace(
            &mut self.cache_creation,
            fields,
            "cache_creation_input_tokens",
        )?;
        replace(&mut self.output, fields, "output_tokens")?;
        match fields.get("iterations") {
            None | Some(Value::Null) => {}
            Some(Value::Array(entries)) => self.compaction = compaction_counts(entries)?,
            Some(_) => return Err(malformed("the usage field iterations is not an array")),
        }
        match fields.get("output_tokens_details") {
            None | Some(Value::Null) => Ok(()),
            Some(Value::Object(details)) => replace(&mut self.thinking, details, "thinking_tokens"),
            Some(_) => Err(malformed(
                "the usage field output_tokens_details is neither an object nor null",
            )),
        }
    }

    fn input_count(&self) -> Result<Option<u64>, PayloadError> {
        let parts = [
            self.input,
            self.cache_read,
            self.cache_creation,
            self.compaction.map(|counts| counts.input),
            self.compaction.map(|counts| counts.cache_read),
            self.compaction.map(|counts| counts.cache_creation),
        ];
        if parts.iter().all(Option::is_none) {
            return Ok(None);
        }
        parts
            .iter()
            .try_fold(0u64, |sum, part| sum.checked_add(part.unwrap_or(0)))
            .map(Some)
            .ok_or_else(|| malformed("the input token count overflows"))
    }

    pub(crate) fn usage(&self) -> Result<Option<Usage>, PayloadError> {
        let input = self.input_count()?;
        let compaction = self.compaction;
        let cache_read = with_compaction(self.cache_read, compaction.map(|c| c.cache_read))?;
        let cache_creation =
            with_compaction(self.cache_creation, compaction.map(|c| c.cache_creation))?;
        let output = with_compaction(self.output, compaction.map(|c| c.output))?;
        let with_input = input.map(|count| {
            let usage = Usage::of_input_tokens(count);
            let usage = match cache_read {
                Some(count) => usage.with_cache_read_input_tokens(count),
                None => usage,
            };
            match cache_creation {
                Some(count) => usage.with_cache_creation_input_tokens(count),
                None => usage,
            }
        });
        let Some(output) = output else {
            return Ok(with_input);
        };
        let usage = match with_input {
            Some(usage) => usage.with_output_tokens(output),
            None => Usage::of_output_tokens(output),
        };
        Ok(Some(match self.thinking {
            Some(count) => usage.with_thinking_tokens(count),
            None => usage,
        }))
    }
}

/// A top-level count plus the same count of the compaction iterations, when there are any.
fn with_compaction(top: Option<u64>, compaction: Option<u64>) -> Result<Option<u64>, PayloadError> {
    match (top, compaction) {
        (top, None) => Ok(top),
        (top, Some(added)) => top
            .unwrap_or(0)
            .checked_add(added)
            .map(Some)
            .ok_or_else(|| malformed("a token count overflows")),
    }
}

/// The sum of the `compaction` entries of `iterations`; `None` when there is none. The other
/// entries are already in the top-level fields.
fn compaction_counts(entries: &[Value]) -> Result<Option<Counts>, PayloadError> {
    let mut total: Option<Counts> = None;
    for entry in entries {
        let Value::Object(fields) = entry else {
            return Err(malformed(
                "an entry of the usage iterations is not an object",
            ));
        };
        if fields.get("type").and_then(Value::as_str) != Some("compaction") {
            continue;
        }
        let mut entry = UsageRecord::default();
        replace(&mut entry.input, fields, "input_tokens")?;
        replace(&mut entry.cache_read, fields, "cache_read_input_tokens")?;
        replace(
            &mut entry.cache_creation,
            fields,
            "cache_creation_input_tokens",
        )?;
        replace(&mut entry.output, fields, "output_tokens")?;
        let sum = total.unwrap_or_default();
        let add = |left: u64, right: Option<u64>| {
            left.checked_add(right.unwrap_or(0))
                .ok_or_else(|| malformed("a token count of the iterations overflows"))
        };
        total = Some(Counts {
            input: add(sum.input, entry.input)?,
            cache_read: add(sum.cache_read, entry.cache_read)?,
            cache_creation: add(sum.cache_creation, entry.cache_creation)?,
            output: add(sum.output, entry.output)?,
        });
    }
    Ok(total)
}

fn replace(slot: &mut Option<u64>, fields: &Fields, name: &str) -> Result<(), PayloadError> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(()),
        Some(value) => {
            *slot = Some(value.as_u64().ok_or_else(|| {
                malformed(format!(
                    "the usage field {name} is not a non-negative integer"
                ))
            })?);
            Ok(())
        }
    }
}
