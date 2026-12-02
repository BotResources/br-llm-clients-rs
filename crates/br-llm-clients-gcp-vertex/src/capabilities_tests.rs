use br_llm_clients_api_anthropic_messages::{CacheTtl, MessagesCacheOptions};

use crate::cache::VertexCache;
use crate::capabilities::of_model;
use crate::client::dialect_options;

const DECLARED: [&str; 4] = [
    "claude-fable-5-1",
    "claude-opus-5-5",
    "claude-sonnet-5-5",
    "claude-haiku-5-5",
];

fn options_text(native: bool) -> String {
    let cache = VertexCache::new(MessagesCacheOptions::new(CacheTtl::FiveMinutes));
    format!("{:?}", dialect_options(cache, native))
}

#[test]
fn given_each_declared_model_when_its_capabilities_are_read_then_compaction_is_declared() {
    for model in DECLARED {
        assert!(of_model(model).compaction(), "{model}");
    }
}

#[test]
fn given_a_model_the_table_does_not_hold_when_its_capabilities_are_read_then_compaction_is_false() {
    assert!(!of_model("claude-unlisted-9-9").compaction());
}

// `VertexClient::new` cannot be built here without a real service account key; it gives
// `capabilities.compaction()` to `dialect_options`, which is checked on its own.
#[test]
fn given_a_model_that_declares_compaction_when_the_options_are_built_then_the_native_platform_is_gcp_vertex()
 {
    let text = options_text(true);
    assert!(
        text.contains(r#"native_compaction: Some("gcp-vertex")"#),
        "{text}"
    );
}

#[test]
fn given_a_model_that_does_not_declare_compaction_when_the_options_are_built_then_no_native_platform_is_set()
 {
    let text = options_text(false);
    assert!(text.contains("native_compaction: None"), "{text}");
}
