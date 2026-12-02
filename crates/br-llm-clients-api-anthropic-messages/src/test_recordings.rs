use crate::test_recorded::*;
use crate::test_streams::*;
use crate::test_streams_constructed::*;

pub(crate) const RECORDINGS: [(&str, &str, &str); 15] = [
    ("BASIC", BASIC, RECORDED_ON),
    ("TOOL_USE", TOOL_USE, RECORDED_ON),
    ("THINKING", THINKING, RECORDED_ON),
    ("DOCUMENTED_USAGE", DOCUMENTED_USAGE, RECORDED_ON),
    ("MID_STREAM_ERROR", MID_STREAM_ERROR, RECORDED_ON),
    ("EMPTY_TOOL_CALL", EMPTY_TOOL_CALL, RECORDED_ON),
    ("OMITTED_THINKING", OMITTED_THINKING, RECORDED_ON),
    ("REDACTED_THINKING", REDACTED_THINKING, RECORDED_ON),
    ("STRUCTURED_REPLY", STRUCTURED_REPLY, RECORDED_ON),
    ("REFUSAL", REFUSAL, RECORDED_ON),
    (
        "MAX_TOKENS_IN_TOOL_CALL",
        MAX_TOKENS_IN_TOOL_CALL,
        RECORDED_ON,
    ),
    ("CACHE_COUNTS", CACHE_COUNTS, RECORDED_ON),
    (
        "REDACTED_THINKING_REAL",
        REDACTED_THINKING_REAL,
        RECORDED_ON,
    ),
    (
        "BEDROCK_CACHE_WRITE",
        BEDROCK_CACHE_WRITE,
        USAGE_RECORDED_ON,
    ),
    (
        "NATIVE_COMPACTION",
        NATIVE_COMPACTION,
        COMPACTION_DOCS_READ_ON,
    ),
];

fn declared_names(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("pub(crate) const "))
        .filter(|rest| rest.contains(": &str = r#\""))
        .filter_map(|rest| rest.split(':').next())
        .map(str::to_owned)
        .collect()
}

fn declared_file_names(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("include_str!(\"recordings/"))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
}

fn declared_constants(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("pub(crate) const "))
        .filter(|rest| rest.contains(": &str ="))
        .filter_map(|rest| rest.split(':').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn given_the_stream_fixtures_when_listed_then_every_one_carries_the_recording_date() {
    let mut declared = declared_names(include_str!("test_streams.rs"));
    declared.extend(declared_names(include_str!("test_streams_constructed.rs")));
    declared.extend(declared_constants(include_str!("test_recorded.rs")));
    let mut listed: Vec<String> = RECORDINGS
        .iter()
        .map(|(name, _, _)| (*name).to_owned())
        .collect();
    declared.sort();
    listed.sort();
    assert_eq!(listed, declared);
    assert!(!RECORDED_ON.is_empty());
    for (name, stream, date) in RECORDINGS {
        assert!(
            date == RECORDED_ON || date == USAGE_RECORDED_ON || date == COMPACTION_DOCS_READ_ON,
            "{name}"
        );
        assert!(stream.starts_with("event: message_start\n"), "{name}");
    }
}

#[test]
fn given_the_recorded_files_when_listed_then_every_file_of_the_directory_is_loaded() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/src/recordings");
    let mut on_disk: Vec<String> = std::fs::read_dir(directory)
        .expect("the recordings directory")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let mut loaded = declared_file_names(include_str!("test_recorded.rs"));
    on_disk.sort();
    loaded.sort();
    assert_eq!(on_disk, loaded);
}
