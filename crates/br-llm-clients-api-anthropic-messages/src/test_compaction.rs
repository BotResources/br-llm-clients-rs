use br_llm_messages::{
    Compaction, CompactionProducer, HumanId, HumanMessage, IncomingEntry, InputTurn,
    ReplayMaterial, Turn, TurnId,
};

use crate::replay_formats::COMPACTION_FORMAT;
use crate::test_thread::{agent, entry_id, fresh, material, plain_text, uuid_of};

pub(crate) const SUMMARY: &str =
    "Summary: the user named Recipe, Ingredient and Step.\n  Remaining work: fields.";
pub(crate) const SIGNATURE: &str = "EuYBCkQYsig-of-the-block";

pub(crate) fn native_replay() -> ReplayMaterial {
    material(COMPACTION_FORMAT, SIGNATURE)
}

pub(crate) fn producer(platform: &str) -> CompactionProducer {
    CompactionProducer::new(platform, "claude-haiku-5-5").expect("a producer")
}

/// The text form of the entries of these tests, as core writes it.
pub(crate) fn summary_text() -> String {
    br_llm_clients_core::compaction_text(&entry(None, None))
}

pub(crate) fn native_entry(platform: &str) -> Compaction {
    entry(Some(native_replay()), Some(producer(platform)))
}

pub(crate) fn entry(
    replay: Option<ReplayMaterial>,
    producer: Option<CompactionProducer>,
) -> Compaction {
    let covered = entry_id();
    let compaction = Compaction::new(entry_id(), agent(), SUMMARY, covered).expect("a compaction");
    let compaction = match replay {
        Some(replay) => compaction.with_replay(replay),
        None => compaction,
    };
    match producer {
        Some(producer) => compaction.with_producer(producer),
        None => compaction,
    }
}

pub(crate) fn checkpoint(compaction: Compaction, after: Vec<Turn>) -> Vec<Turn> {
    let covered = compaction.covers_up_to();
    let human = HumanId::from_uuid(uuid_of(0x3100)).expect("a human id");
    let old =
        HumanMessage::new(covered, human, vec![plain_text("old question")]).expect("a message");
    let old = Turn::InputTurn(
        InputTurn::new(turn_id(), vec![IncomingEntry::from(old)]).expect("an input turn"),
    );
    let mark = Turn::InputTurn(
        InputTurn::new(turn_id(), vec![IncomingEntry::Compaction(compaction)])
            .expect("a checkpoint turn"),
    );
    let mut turns = vec![old, mark];
    turns.extend(after);
    turns
}

fn turn_id() -> TurnId {
    TurnId::from_uuid(fresh()).expect("a turn id")
}
