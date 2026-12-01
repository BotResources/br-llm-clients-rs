use br_llm_messages::Compaction;

use super::types::RenderedPart;

pub fn compaction_text(compaction: &Compaction) -> &str {
    compaction.summary()
}

pub(super) fn part(compaction: &Compaction) -> Vec<RenderedPart> {
    vec![RenderedPart::Compaction(compaction.clone())]
}
