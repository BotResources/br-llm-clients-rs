use std::time::Duration;

use serde_json::{Value, json};

use crate::{CallOutcome, CallReport, ClientError};

fn report() -> CallReport {
    CallReport::new(Duration::from_secs(1))
}

#[test]
fn given_a_new_report_when_asked_then_it_has_no_provider_name() {
    assert_eq!(report().provider(), None);
}

#[test]
fn given_a_report_with_a_provider_name_when_asked_then_it_gives_it() {
    assert_eq!(
        report().with_provider("aws-bedrock").provider(),
        Some("aws-bedrock")
    );
}

#[test]
fn given_a_report_with_a_provider_name_when_stored_then_it_is_a_bare_string_under_provider() {
    let json = serde_json::to_value(report().with_provider("anthropic")).unwrap();
    assert_eq!(
        json,
        json!({"provider": "anthropic", "total_duration": {"secs": 1, "nanos": 0}})
    );
}

#[test]
fn given_a_report_without_a_provider_name_when_stored_then_the_key_is_omitted() {
    let json = serde_json::to_value(report()).unwrap();
    assert!(json.get("provider").is_none());
}

#[test]
fn given_an_outcome_with_a_provider_name_when_round_tripped_then_identical() {
    let outcome = CallOutcome::failure(report().with_provider("anthropic"), ClientError::Transport);
    let text = serde_json::to_string(&outcome).unwrap();
    assert_eq!(serde_json::from_str::<CallOutcome>(&text).unwrap(), outcome);
}

#[test]
fn given_an_outcome_of_the_previous_schema_when_loaded_then_its_report_has_no_provider_name() {
    let document = r#"{"schema":"br-llm-clients-core/2","report":{"model":"m","total_duration":{"secs":1,"nanos":0}},"result":{"status":"failure","error":{"type":"transport"}}}"#;
    let loaded = serde_json::from_str::<CallOutcome>(document).unwrap();
    assert_eq!(loaded.report().provider(), None);
    assert_eq!(loaded.report().model().map(|m| m.as_str()), Some("m"));
    assert_eq!(
        serde_json::to_value(&loaded).unwrap()["schema"],
        json!("br-llm-clients-core/3")
    );
}

#[test]
fn given_an_outcome_of_the_previous_schema_with_a_provider_name_when_loaded_then_refused_naming_the_key()
 {
    let documents = [
        r#"{"schema":"br-llm-clients-core/2","report":{"provider":"anthropic","total_duration":{"secs":1,"nanos":0}},"result":{"status":"failure","error":{"type":"transport"}}}"#,
        r#"{"report":{"provider":"anthropic","total_duration":{"secs":1,"nanos":0}},"result":{"status":"failure","error":{"type":"transport"}},"schema":"br-llm-clients-core/2"}"#,
    ];
    for document in documents {
        let text = serde_json::from_str::<CallOutcome>(document)
            .unwrap_err()
            .to_string();
        assert!(text.contains("provider"), "{text}");
        let value: Value = serde_json::from_str(document).unwrap();
        assert!(serde_json::from_value::<CallOutcome>(value).is_err());
    }
}

#[test]
fn given_a_provider_name_stored_as_null_or_not_a_string_when_loaded_then_refused() {
    for stored in [json!(null), json!(7), json!({})] {
        let mut json =
            serde_json::to_value(CallOutcome::failure(report(), ClientError::Transport)).unwrap();
        json["report"]["provider"] = stored.clone();
        assert!(
            serde_json::from_value::<CallOutcome>(json).is_err(),
            "{stored}"
        );
    }
}
