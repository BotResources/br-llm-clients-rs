use crate::build_error::BuildError;
use crate::capabilities_test_support::{one_tool, plain_request, plain_settings};
use crate::output_mode::OutputMode;
use crate::test_support::plain_text;
use crate::thread_fixtures::{entry_id, human_thread, text_block, turn_id};
use crate::{Capabilities, CapabilitiesSpec, ClientError, ClientRequest};

fn with_tools() -> ClientRequest {
    ClientRequest::new(
        Some(plain_text("be brief")),
        human_thread(vec![text_block("hello")]),
        turn_id(),
        entry_id(),
        one_tool(),
        OutputMode::Plain,
    )
    .unwrap()
}

fn same_base(left: &ClientRequest, right: &ClientRequest) {
    assert_eq!(left.system(), right.system());
    assert_eq!(left.history(), right.history());
    assert_eq!(left.reply_turn(), right.reply_turn());
    assert_eq!(left.reply_entry(), right.reply_entry());
    assert_eq!(left.tools(), right.tools());
    assert_eq!(left.output(), right.output());
}

#[test]
fn given_a_request_built_with_new_when_asked_then_it_has_no_last_user_text_no_ban_and_no_compaction()
 {
    let request = with_tools();
    assert_eq!(request.last_user_text(), None);
    assert!(!request.tool_calls_forbidden());
    assert_eq!(request.compaction_instructions(), None);
}

#[test]
fn given_a_last_user_text_when_added_then_the_request_gives_it_and_nothing_else_changes() {
    let base = with_tools();
    let request = base
        .clone()
        .with_last_user_text(plain_text("Summarize the conversation."))
        .unwrap();
    assert_eq!(
        request.last_user_text(),
        Some(&plain_text("Summarize the conversation."))
    );
    same_base(&request, &base);
    assert!(!request.tool_calls_forbidden());
    assert_eq!(request.compaction_instructions(), None);
}

#[test]
fn given_the_ban_on_tool_calls_when_added_then_the_tools_stay_declared_and_the_ban_is_given() {
    let base = with_tools();
    let request = base.clone().with_tool_calls_forbidden();
    assert!(request.tool_calls_forbidden());
    assert_eq!(request.tools(), base.tools());
    same_base(&request, &base);
    assert_ne!(request, base);
}

#[test]
fn given_a_text_request_with_a_last_user_text_when_the_ban_is_added_then_both_hold() {
    let request = with_tools()
        .with_last_user_text(plain_text("Summarize."))
        .unwrap()
        .with_tool_calls_forbidden();
    assert!(request.tool_calls_forbidden());
    assert_eq!(request.last_user_text(), Some(&plain_text("Summarize.")));
}

#[test]
fn given_instructions_when_a_native_compaction_is_asked_then_the_request_gives_them_and_nothing_else_changes()
 {
    let base = with_tools();
    let request = base
        .clone()
        .with_compaction(plain_text("Keep the open tasks."))
        .unwrap();
    assert_eq!(
        request.compaction_instructions(),
        Some(&plain_text("Keep the open tasks."))
    );
    same_base(&request, &base);
    assert_eq!(request.last_user_text(), None);
}

#[test]
fn given_a_request_for_a_native_compaction_when_a_last_user_text_is_added_then_refused() {
    let request = with_tools().with_compaction(plain_text("x")).unwrap();
    assert_eq!(
        request.with_last_user_text(plain_text("y")),
        Err(BuildError::CompactionWithLastUserText)
    );
}

#[test]
fn given_a_request_with_a_last_user_text_when_a_native_compaction_is_asked_then_refused() {
    let request = with_tools().with_last_user_text(plain_text("y")).unwrap();
    assert_eq!(
        request.with_compaction(plain_text("x")),
        Err(BuildError::CompactionWithLastUserText)
    );
}

#[test]
fn given_a_request_for_a_native_compaction_when_the_model_cannot_make_one_then_the_check_refuses_it()
 {
    let request = plain_request().with_compaction(plain_text("x")).unwrap();
    let capabilities = Capabilities::normalized(CapabilitiesSpec {
        compaction: false,
        ..CapabilitiesSpec::everything()
    });
    assert_eq!(
        capabilities.check(&plain_settings(), &request),
        Err(ClientError::CompactionNotSupported)
    );
    assert_eq!(
        Capabilities::nothing().check(&plain_settings(), &request),
        Err(ClientError::CompactionNotSupported)
    );
}

#[test]
fn given_a_request_for_a_native_compaction_when_the_model_can_make_one_then_the_check_passes() {
    let request = plain_request().with_compaction(plain_text("x")).unwrap();
    let capabilities = Capabilities::normalized(CapabilitiesSpec {
        compaction: true,
        ..CapabilitiesSpec::nothing()
    });
    assert_eq!(capabilities.check(&plain_settings(), &request), Ok(()));
}

#[test]
fn given_a_last_user_text_and_the_ban_when_checked_against_nothing_then_the_check_reads_neither() {
    let request = plain_request()
        .with_last_user_text(plain_text("Summarize."))
        .unwrap()
        .with_tool_calls_forbidden();
    assert_eq!(
        Capabilities::nothing().check(&plain_settings(), &request),
        Ok(())
    );
}

#[test]
fn given_the_compaction_refusal_when_asked_then_it_is_not_retryable() {
    assert!(!ClientError::CompactionNotSupported.is_retryable());
}
