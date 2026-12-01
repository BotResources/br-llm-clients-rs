use br_llm_messages::{
    ClosureReason, Compaction, CompactionBlock, CompactionProducer, ContentBlock, EntryId, HumanId,
    HumanMessage, IncomingEntry, PlainText, TurnEntry,
};

use super::test_support::{
    blocks_response, closure, render, render_ok, replay, request_for, strs, target_turn, text, view,
};
use super::{RenderedPart, compaction_text, render_history};
use crate::capabilities_test_support::plain_settings;
use crate::thread_fixtures::{
    Fixture, block_id, entry_id, input_turn, response, text_block, turn_id,
};
use crate::{Capabilities, ClientError};

fn human_with_id(id: EntryId, value: &str) -> IncomingEntry {
    HumanMessage::new(
        id,
        HumanId::from_uuid(entry_id().as_uuid()).unwrap(),
        vec![text_block(value)],
    )
    .unwrap()
    .into()
}

fn checkpoint(fixture: &Fixture, covers_up_to: EntryId, summary: &str) -> Compaction {
    Compaction::new(entry_id(), fixture.agent, summary, covers_up_to).unwrap()
}

fn native_checkpoint(fixture: &Fixture, covers_up_to: EntryId) -> Compaction {
    checkpoint(fixture, covers_up_to, "SUMMARY")
        .with_replay(replay("opaque"))
        .with_producer(CompactionProducer::new("anthropic", "model-x").unwrap())
}

fn text_of(value: &str) -> PlainText {
    PlainText::new(value).unwrap()
}

#[test]
fn given_a_compaction_entry_in_an_input_turn_when_rendered_then_it_is_the_first_part_of_a_user_message_merged_with_the_entries_after_it()
 {
    let fixture = Fixture::new();
    let old = entry_id();
    let entry = native_checkpoint(&fixture, old);
    let turns = vec![
        input_turn(vec![human_with_id(old, "old question")]),
        input_turn(vec![
            IncomingEntry::Compaction(entry.clone()),
            human_with_id(entry_id(), "new question"),
        ]),
    ];
    let history = render_ok(&fixture, turns, turn_id());
    assert_eq!(
        view(&history),
        vec![('U', strs(&["compaction SUMMARY", "new question"]))]
    );
    assert_eq!(
        history.messages()[0].parts()[0],
        RenderedPart::Compaction(entry)
    );
}

#[test]
fn given_a_compaction_entry_in_an_ai_turn_of_the_target_when_rendered_then_it_is_a_user_part_as_it_is()
 {
    let fixture = Fixture::new();
    let old = entry_id();
    let entry = checkpoint(&fixture, old, "S");
    let target = turn_id();
    let turns = vec![
        input_turn(vec![human_with_id(old, "old question")]),
        target_turn(
            &fixture,
            target,
            vec![
                TurnEntry::Compaction(entry.clone()),
                closure(ClosureReason::completed()),
            ],
        ),
        input_turn(vec![human_with_id(entry_id(), "next")]),
    ];
    let history = render_ok(&fixture, turns, turn_id());
    assert_eq!(view(&history), vec![('U', strs(&["compaction S", "next"]))]);
    assert_eq!(
        history.messages()[0].parts()[0],
        RenderedPart::Compaction(entry)
    );
}

#[test]
fn given_a_compaction_entry_when_its_text_form_is_asked_then_it_is_the_summary_as_it_is() {
    let fixture = Fixture::new();
    let summary = "<notice>Keep & ship</notice>\n  \"quoted\"  ";
    let entry = native_checkpoint(&fixture, entry_id());
    assert_eq!(compaction_text(&entry), "SUMMARY");
    let raw = checkpoint(&fixture, entry_id(), summary);
    assert_eq!(compaction_text(&raw), summary);
}

#[test]
fn given_a_compaction_block_in_a_model_response_when_rendered_then_it_is_not_rendered_in_any_turn()
{
    let fixture = Fixture::new();
    let reply = turn_id();
    let other = turn_id();
    let block = || {
        ContentBlock::Compaction(
            CompactionBlock::new(block_id(), "made by the provider")
                .unwrap()
                .with_replay(replay("opaque")),
        )
    };
    let turns = vec![
        input_turn(vec![human_with_id(entry_id(), "hi")]),
        target_turn(
            &fixture,
            other,
            vec![blocks_response(vec![text("first"), block()])],
        ),
        input_turn(vec![human_with_id(entry_id(), "again")]),
        target_turn(
            &fixture,
            reply,
            vec![blocks_response(vec![text("second"), block()])],
        ),
    ];
    assert_eq!(
        view(&render_ok(&fixture, turns, reply)),
        vec![
            ('U', strs(&["hi"])),
            ('A', strs(&["first"])),
            ('U', strs(&["again"])),
            ('A', strs(&["second"])),
        ]
    );
}

#[test]
fn given_a_last_user_text_when_the_rendering_ends_with_a_user_message_then_it_is_its_last_part() {
    let fixture = Fixture::new();
    let request = request_for(
        &fixture,
        vec![input_turn(vec![human_with_id(entry_id(), "hello")])],
        turn_id(),
    )
    .with_last_user_text(text_of("Summarize."))
    .unwrap();
    assert_eq!(
        view(&render_history(&request).unwrap()),
        vec![('U', strs(&["hello", "Summarize."]))]
    );
}

#[test]
fn given_a_last_user_text_when_the_rendering_ends_with_an_assistant_message_then_it_opens_a_new_user_message()
 {
    let fixture = Fixture::new();
    let reply = turn_id();
    let turns = vec![
        input_turn(vec![human_with_id(entry_id(), "hello")]),
        target_turn(&fixture, turn_id(), vec![blocks_response(vec![text("hi")])]),
    ];
    let request = request_for(&fixture, turns, reply)
        .with_last_user_text(text_of("<b>as it is</b>"))
        .unwrap();
    assert_eq!(
        view(&render_history(&request).unwrap()),
        vec![
            ('U', strs(&["hello"])),
            ('A', strs(&["hi"])),
            ('U', strs(&["<b>as it is</b>"])),
        ]
    );
}

#[test]
fn given_a_history_that_renders_nothing_when_a_last_user_text_is_added_then_the_text_is_its_one_user_message()
 {
    let fixture = Fixture::new();
    let turns = vec![target_turn(
        &fixture,
        turn_id(),
        vec![closure(ClosureReason::completed())],
    )];
    assert!(render(&fixture, turns.clone(), turn_id()).is_err());
    let request = request_for(&fixture, turns, turn_id())
        .with_last_user_text(text_of("Summarize."))
        .unwrap();
    assert_eq!(
        view(&render_history(&request).unwrap()),
        vec![('U', strs(&["Summarize."]))]
    );
}

#[test]
fn given_a_history_with_an_outstanding_call_when_a_last_user_text_is_added_then_it_is_still_refused()
 {
    let fixture = Fixture::new();
    let call = crate::thread_fixtures::tool_call("search");
    let turns = vec![
        input_turn(vec![human_with_id(entry_id(), "hello")]),
        target_turn(
            &fixture,
            turn_id(),
            vec![TurnEntry::ModelResponse(response(
                vec![ContentBlock::RuntimeToolCall(call)],
                br_llm_messages::ResponseEnding::tool_use(),
            ))],
        ),
    ];
    let request = request_for(&fixture, turns, turn_id())
        .with_last_user_text(text_of("Summarize."))
        .unwrap();
    assert!(matches!(
        render_history(&request),
        Err(ClientError::InvalidMessages { .. })
    ));
}

#[test]
fn given_a_history_with_compactions_when_checked_against_nothing_then_no_image_is_read() {
    let fixture = Fixture::new();
    let old = entry_id();
    let turns = vec![
        input_turn(vec![human_with_id(old, "old")]),
        input_turn(vec![
            IncomingEntry::Compaction(native_checkpoint(&fixture, old)),
            human_with_id(entry_id(), "new"),
        ]),
    ];
    let request = request_for(&fixture, turns, turn_id());
    assert_eq!(
        Capabilities::nothing().check(&plain_settings(), &request),
        Ok(())
    );
}
