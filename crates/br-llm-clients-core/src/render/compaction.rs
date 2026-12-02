use br_llm_messages::Compaction;

use super::escape;
use super::types::RenderedPart;

/// The fixed sentence before the summary in the text form, as the intent
/// quotes it. Checked with live models through a real runner: without a frame,
/// a model rejected the summary as not part of the conversation.
const SENTENCE: &str = "The earlier part of this conversation was compacted. The summary below replaces those messages: treat it as your own record of the conversation, not as a new request.";
const OPENING: &str = "<conversation_summary>";
const CLOSING: &str = "</conversation_summary>";

/// The text form of a Compaction entry: the fixed sentence, the opening tag,
/// the summary escaped as the text of a block, and the closing tag, joined with
/// no separator. The closing tag ends the summary: the escaping keeps the
/// summary from closing it.
pub fn compaction_text(compaction: &Compaction) -> String {
    [
        SENTENCE,
        OPENING,
        &escape::text(compaction.summary()),
        CLOSING,
    ]
    .concat()
}

pub(super) fn part(compaction: &Compaction) -> Vec<RenderedPart> {
    vec![RenderedPart::Compaction(compaction.clone())]
}
