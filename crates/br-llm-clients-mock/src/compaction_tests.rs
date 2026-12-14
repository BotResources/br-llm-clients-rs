use br_llm_clients_core::{CacheRequirement, ClientError, ReasoningLevel};
use br_llm_messages::{CompactionBlock, ContentBlock, PlainText, ResponseEnding};

use crate::fixtures::block_id;
use crate::response_support::*;
use crate::strictness::check;
use crate::test_support::*;
use crate::{Accepted, Capabilities, CapabilitiesSpec, MockClient, Reply};

fn without_compaction() -> Capabilities {
    Capabilities::new(CapabilitiesSpec {
        compaction: false,
        ..CapabilitiesSpec::everything()
    })
    .unwrap()
}

fn native_request() -> br_llm_clients_core::ClientRequest {
    request()
        .with_compaction(PlainText::new("summarize").unwrap())
        .unwrap()
}

fn compaction_block(summary: &str) -> ContentBlock {
    ContentBlock::Compaction(CompactionBlock::new(block_id(), summary).unwrap())
}

#[test]
fn given_everything_when_built_then_it_makes_a_native_compaction() {
    assert!(everything_caps().compaction());
    assert!(everything_caps().spec().compaction);
}

#[test]
fn given_a_mock_when_asked_for_its_capabilities_then_it_gives_those_it_was_built_with() {
    let caps = without_compaction();
    let client = MockClient::new(settings(), caps.clone());
    assert_eq!(br_llm_clients_core::Client::capabilities(&client), caps);
}

#[test]
fn given_a_handle_with_other_settings_when_asked_for_its_capabilities_then_they_are_the_same() {
    let caps = without_compaction();
    let client = MockClient::new(settings(), caps.clone());
    let other = client.with_settings(settings_with(
        ReasoningLevel::Low,
        CacheRequirement::NotRequired,
        5,
    ));
    assert_eq!(br_llm_clients_core::Client::capabilities(&other), caps);
}

#[test]
fn given_no_compaction_when_a_native_compaction_is_asked_then_it_is_refused() {
    assert_eq!(
        check(&without_compaction(), &settings(), &native_request()),
        Err(ClientError::CompactionNotSupported)
    );
}

#[test]
fn given_compaction_when_a_native_compaction_is_asked_then_it_is_accepted() {
    assert_eq!(
        check(&everything_caps(), &settings(), &native_request()),
        Ok(())
    );
}

#[test]
fn given_no_compaction_when_a_plain_request_is_made_then_it_is_accepted() {
    assert_eq!(
        check(&without_compaction(), &settings(), &request()),
        Ok(())
    );
}

#[test]
fn given_two_broken_rules_when_checked_then_the_compaction_refusal_comes_last() {
    let spec = CapabilitiesSpec {
        compaction: false,
        reasoning_levels: Accepted::Only(vec![ReasoningLevel::Off]),
        ..CapabilitiesSpec::everything()
    };
    let caps = Capabilities::new(spec).unwrap();
    let result = check(&caps, &settings(), &native_request());
    assert!(matches!(
        result,
        Err(ClientError::ReasoningNotSupported { .. })
    ));
}

#[test]
fn given_a_refused_native_compaction_when_called_then_the_log_shows_the_refusal() {
    let client = MockClient::new(settings(), without_compaction());
    let (outcome, sink) = run(&client, &native_request());
    assert_eq!(error_of(&outcome), ClientError::CompactionNotSupported);
    assert!(sink.deltas().is_empty());
    assert_eq!(client.unused_entries(), 0);
}

#[test]
fn given_a_reply_with_a_compaction_block_when_served_to_a_native_request_then_it_is_given_whole() {
    let response = response_ending(
        vec![compaction_block("the summary")],
        ResponseEnding::finished(),
    );
    let served = serve(&native_request(), response).unwrap();
    match &served.blocks()[0] {
        ContentBlock::Compaction(block) => assert_eq!(block.summary(), "the summary"),
        other => panic!("expected a compaction block, got {other:?}"),
    }
}

#[test]
fn given_a_reply_that_is_a_compaction_block_alone_when_served_then_it_counts_as_text() {
    for ending in [ResponseEnding::finished(), ResponseEnding::filtering()] {
        let response = response_ending(vec![compaction_block("s")], ending);
        assert!(serve(&plain_request(), response).is_ok());
    }
}

#[test]
fn given_a_text_reply_to_a_native_request_when_served_then_the_mock_does_not_refuse_it() {
    let response = response_ending(vec![text_content("text")], ResponseEnding::finished());
    assert!(serve(&native_request(), response).is_ok());
}

#[test]
fn given_a_tool_call_reply_to_a_request_that_forbids_tool_calls_when_served_then_it_is_given() {
    let request = tools_request().with_tool_calls_forbidden();
    let response = response_ending(
        vec![call_content("search", "{}")],
        ResponseEnding::tool_use(),
    );
    assert!(serve(&request, response).is_ok());
}

#[test]
fn given_a_call_when_reported_then_the_report_holds_no_provider_name() {
    let client = mock();
    client.push_reply(
        Reply::success(response_ending(
            vec![compaction_block("s")],
            ResponseEnding::finished(),
        ))
        .build()
        .unwrap(),
    );
    let (outcome, _) = run(&client, &native_request());
    assert_eq!(outcome.report().provider(), None);
}

#[test]
fn given_a_reply_with_a_compaction_block_when_the_source_renews_ids_then_the_block_gets_a_new_id() {
    let old = compaction_block("s");
    let client = mock();
    client.push_reply(
        Reply::success(response_ending(
            vec![old.clone()],
            ResponseEnding::finished(),
        ))
        .build()
        .unwrap(),
    );
    let (outcome, _) = run(&client, &native_request());
    let response = outcome.result().unwrap();
    match &response.blocks()[0] {
        ContentBlock::Compaction(block) => {
            assert_ne!(block.id(), old.id());
            assert_eq!(block.summary(), "s");
        }
        other => panic!("expected a compaction block, got {other:?}"),
    }
}
