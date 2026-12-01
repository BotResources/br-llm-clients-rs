use br_llm_clients_common_call::{PayloadError, ProviderEvent};

use crate::decode_fields::{Fields, malformed, optional_text};
use crate::replay_formats::{COMPACTION_FORMAT, replay_format};

#[derive(Debug, Default)]
pub(crate) struct CompactionParts {
    summary: String,
    signature: String,
}

impl CompactionParts {
    pub(crate) fn start(block: &Fields) -> Result<Self, PayloadError> {
        let mut parts = Self::default();
        parts.add(block, "content", "signature")?;
        Ok(parts)
    }

    pub(crate) fn delta(&mut self, kind: &str, delta: &Fields) -> Result<(), PayloadError> {
        match kind {
            "compaction_delta" => self.add(delta, "content", "signature"),
            "signature_delta" => self.add(delta, "", "signature"),
            _ => Err(malformed(
                "a delta of a type that is unknown or does not fit its block",
            )),
        }
    }

    fn add(&mut self, fields: &Fields, summary: &str, signature: &str) -> Result<(), PayloadError> {
        if !summary.is_empty()
            && let Some(text) = optional_text(fields, summary)?
        {
            self.summary.push_str(text);
        }
        if let Some(text) = optional_text(fields, signature)? {
            self.signature.push_str(text);
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<Option<ProviderEvent>, PayloadError> {
        if self.summary.trim().is_empty() {
            return Ok(None);
        }
        let replay = if self.signature.is_empty() {
            None
        } else {
            Some((replay_format(COMPACTION_FORMAT)?, self.signature))
        };
        Ok(Some(ProviderEvent::Compaction {
            summary: self.summary,
            replay,
        }))
    }
}
