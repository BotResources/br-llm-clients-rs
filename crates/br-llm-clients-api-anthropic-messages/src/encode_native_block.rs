use br_llm_clients_core::{RenderedHistory, RenderedPart};
use br_llm_messages::Compaction;
use serde_json::{Value, json};

use crate::replay_formats::{COMPACTION_FORMAT, text_in_format};

pub(crate) fn native_block(history: &RenderedHistory, platform: Option<&str>) -> Option<Value> {
    let platform = platform?;
    let first = history.messages().first()?.parts().first()?;
    let RenderedPart::Compaction(compaction) = first else {
        return None;
    };
    block_of(compaction, platform)
}

fn block_of(compaction: &Compaction, platform: &str) -> Option<Value> {
    let signature = text_in_format(compaction.replay()?, COMPACTION_FORMAT)?;
    let producer = compaction.producer()?;
    (producer.platform() == platform).then(|| {
        json!({
            "type": "compaction",
            "content": compaction.summary(),
            "signature": signature,
        })
    })
}
