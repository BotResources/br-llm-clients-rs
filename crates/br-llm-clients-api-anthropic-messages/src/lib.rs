#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )
)]

mod cache_options;
mod cache_ttl;
mod decode;
mod decode_blocks;
mod decode_compaction;
mod decode_envelope;
mod decode_fields;
mod decode_message;
mod decode_raw_usage;
mod decode_stop;
mod decode_usage;
mod dialect;
mod encode;
mod encode_blocks;
mod encode_messages;
mod encode_native_block;
mod encode_order;
mod encode_schema;
mod encode_settings;
mod encode_shared_breakpoint;
mod encode_tools;
mod errors;
mod native_refusal;
mod options;
mod options_error;
mod replay_formats;
mod tool_ban;

pub const DIALECT_NAME: &str = "anthropic-messages";

pub use cache_options::MessagesCacheOptions;
pub use cache_ttl::CacheTtl;
pub use dialect::AnthropicMessages;
pub use options::{MessagesOptions, ModelPlacement, VersionPlacement};
pub use options_error::OptionsError;
pub use serde_json::{Map, Value};
pub use tool_ban::ToolBanParameter;

#[cfg(test)]
mod cache_options_tests;
#[cfg(test)]
mod cache_ttl_tests;
#[cfg(test)]
mod decode_block_delta_tests;
#[cfg(test)]
mod decode_block_start_tests;
#[cfg(test)]
mod decode_compaction_tests;
#[cfg(test)]
mod decode_hold_tests;
#[cfg(test)]
mod decode_message_id_tests;
#[cfg(test)]
mod decode_message_tests;
#[cfg(test)]
mod decode_raw_usage_tests;
#[cfg(test)]
mod decode_shape_tests;
#[cfg(test)]
mod decode_stop_tests;
#[cfg(test)]
mod decode_stream_tests;
#[cfg(test)]
mod decode_usage_tests;
#[cfg(test)]
mod decode_usage_thinking_tests;
#[cfg(test)]
mod encode_block_extras_tests;
#[cfg(test)]
mod encode_cache_tests;
#[cfg(test)]
mod encode_compaction_last_assistant_tests;
#[cfg(test)]
mod encode_compaction_tests;
#[cfg(test)]
mod encode_envelope_tests;
#[cfg(test)]
mod encode_loop_prefix_tests;
#[cfg(test)]
mod encode_messages_tests;
#[cfg(test)]
mod encode_order_tests;
#[cfg(test)]
mod encode_prefix_breakpoint_tests;
#[cfg(test)]
mod encode_reasoning_tests;
#[cfg(test)]
mod encode_refusal_tests;
#[cfg(test)]
mod encode_shared_breakpoint_tests;
#[cfg(test)]
mod encode_structured_tests;
#[cfg(test)]
mod encode_thinking_tests;
#[cfg(test)]
mod encode_tool_ban_tests;
#[cfg(test)]
mod encode_tools_tests;
#[cfg(test)]
mod error_code_tests;
#[cfg(test)]
mod error_detail_tests;
#[cfg(test)]
mod options_default_tests;
#[cfg(test)]
mod options_equivalence_tests;
#[cfg(test)]
mod options_reserved_tests;
#[cfg(test)]
mod options_tests;
#[cfg(test)]
mod recorded_redacted_tests;
#[cfg(test)]
mod refine_rules_tests;
#[cfg(test)]
mod refine_table_tests;
#[cfg(test)]
mod refusal_compaction_tests;
#[cfg(test)]
mod run_combined_tests;
#[cfg(test)]
mod run_interleaved_tests;
#[cfg(test)]
mod run_malformed_tests;
#[cfg(test)]
mod run_refusal_tests;
#[cfg(test)]
mod run_request_tests;
#[cfg(test)]
mod run_stream_error_tests;
#[cfg(test)]
mod run_stream_tests;
#[cfg(test)]
mod run_truncation_tests;
#[cfg(test)]
mod static_tests;
#[cfg(test)]
mod stop_details_tests;
#[cfg(test)]
mod test_call;
#[cfg(test)]
mod test_compaction;
#[cfg(test)]
mod test_decode;
#[cfg(test)]
mod test_fixtures;
#[cfg(test)]
mod test_frames;
#[cfg(test)]
mod test_ids;
#[cfg(test)]
mod test_recorded;
#[cfg(test)]
mod test_recordings;
#[cfg(test)]
mod test_response;
#[cfg(test)]
mod test_server;
#[cfg(test)]
mod test_shapes;
#[cfg(test)]
mod test_sink;
#[cfg(test)]
mod test_streams;
#[cfg(test)]
mod test_streams_constructed;
#[cfg(test)]
mod test_thread;
