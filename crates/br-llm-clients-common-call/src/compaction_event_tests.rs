use br_llm_clients_core::ClientError;
use br_llm_messages::{ContentBlock, ResponseEnding};

use crate::test_decoder::EndScript;
use crate::test_fixtures::user_request;
use crate::test_requests::structured_request;
use crate::test_stream::{body, call_with, dialect_ending, kinds};

fn dialect() -> std::sync::Arc<crate::test_dialect::ScriptedDialect> {
    dialect_ending(EndScript::Events(Vec::new()))
}

#[tokio::test]
async fn given_a_compaction_event_alone_with_a_stop_when_run_then_the_reply_holds_one_whole_compaction_block_sent_as_one_insert()
 {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[&["compaction fmt/1 The summary.", "stop finished"]]),
    )
    .await;
    let response = called.outcome.result().expect("a reply");
    match response.blocks() {
        [ContentBlock::Compaction(block)] => {
            assert_eq!(block.summary(), "The summary.");
            let replay = block.replay().expect("replay material");
            assert_eq!(replay.format().as_str(), "fmt/1");
        }
        other => panic!("expected one compaction block, got {other:?}"),
    }
    assert_eq!(
        kinds(&called.sink.deltas),
        vec![
            "started".to_owned(),
            "insert 1 compaction \"The summary.\" replay=fmt/1".to_owned(),
            format!("done {:?}", ResponseEnding::finished()),
        ]
    );
}

#[tokio::test]
async fn given_a_compaction_with_no_replay_material_when_run_then_the_block_holds_the_summary_alone()
 {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[&["compaction - Just text.", "stop finished"]]),
    )
    .await;
    match called.outcome.result().expect("a reply").blocks() {
        [ContentBlock::Compaction(block)] => {
            assert_eq!(block.summary(), "Just text.");
            assert!(block.replay().is_none());
        }
        other => panic!("expected one compaction block, got {other:?}"),
    }
}

#[tokio::test]
async fn given_a_compaction_after_an_open_text_block_when_run_then_it_is_sent_after_that_block_closes()
 {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[
            &["start a text", "text a Hello"],
            &["compaction - S"],
            &["end a", "stop finished"],
        ]),
    )
    .await;
    assert!(called.outcome.result().is_ok());
    assert_eq!(
        kinds(&called.sink.deltas),
        vec![
            "started".to_owned(),
            "start 1 text".to_owned(),
            "text 1 \"Hello\"".to_owned(),
            "final 1".to_owned(),
            "insert 2 compaction \"S\" replay=-".to_owned(),
            format!("done {:?}", ResponseEnding::finished()),
        ]
    );
}

#[tokio::test]
async fn given_a_blank_summary_when_run_then_the_reply_is_malformed() {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[&["compaction -    ", "stop finished"]]),
    )
    .await;
    assert!(matches!(
        called.outcome.result(),
        Err(ClientError::MalformedResponse { .. })
    ));
}

#[tokio::test]
async fn given_a_compaction_after_the_stop_when_run_then_the_reply_is_malformed() {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[&[
            "start a text",
            "text a hi",
            "end a",
            "stop finished",
            "compaction - S",
        ]]),
    )
    .await;
    assert!(matches!(
        called.outcome.result(),
        Err(ClientError::MalformedResponse { .. })
    ));
}

#[tokio::test]
async fn given_a_reply_that_holds_only_a_compaction_when_it_ends_on_filtering_then_it_is_not_content_blocked()
 {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[&["compaction - S", "stop filter"]]),
    )
    .await;
    assert!(
        called.outcome.result().is_ok(),
        "{:?}",
        called.outcome.result()
    );
}

#[tokio::test]
async fn given_a_reply_that_holds_only_a_compaction_and_blank_text_when_it_ends_then_it_is_not_reply_unusable()
 {
    let called = call_with(
        &dialect(),
        &user_request(),
        body(&[&[
            "start a text",
            "text a   ",
            "end a",
            "compaction - S",
            "stop exhaust",
        ]]),
    )
    .await;
    assert!(
        called.outcome.result().is_ok(),
        "{:?}",
        called.outcome.result()
    );
}

#[tokio::test]
async fn given_a_structured_request_whose_reply_holds_only_a_compaction_when_it_ends_on_filtering_then_it_is_content_blocked()
 {
    let request = structured_request(false);
    let called = call_with(
        &dialect(),
        &request,
        body(&[&["compaction - S", "stop filter"]]),
    )
    .await;
    assert_eq!(
        called.outcome.result().err(),
        Some(&ClientError::ContentBlocked { detail: None })
    );
}
