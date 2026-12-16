# Changelog

All notable changes to `br-llm-clients-api-anthropic-messages` are documented here. The git tag
`br-llm-clients-api-anthropic-messages/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.6.1

Patch of the line 0.6. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0 and `br-llm-clients-common-call` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.6.0

Opens the line 0.6 (Libraries registry: minor 0.6 of
`br-llm-clients-api-anthropic-messages`): the provider's own words in errors and refusals. The
body, the headers, the options, the stop reason table, the codes and the cases of the error
tables, and the Helm chart are as in 0.5.0.

### Changed

- Breaking, the dependencies. The dialect moves to `br-llm-clients-core` 0.7 and
  `br-llm-clients-common-call` 0.5, pinned by the git tags `br-llm-clients-core/v0.7.0` and
  `br-llm-clients-common-call/v0.5.0`; `br-llm-messages` stays 2.2. An importer moves its own
  pins to those tags. Code that builds or matches the cases of `ClientError` that gain a field
  in core 0.7 changes.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, in `Plain`
  and in `Structured` mode (rule of the core, applied by common-call). In 0.5 a refusal with
  text was a `ModelResponse` with the ending `refusal` in `Plain` mode, and a refusal with a text
  that is not JSON was `MalformedResponse` in `Structured` mode.

### Added

- The decoder reads `delta.stop_details` of a `message_delta`: the words are
  `{category}: {explanation}`, or the one of the two that is given, each without the white space
  at its ends. A field that is absent, null, not a string or blank counts as absent; a
  `stop_details` that is absent, null or not an object gives no words and never a
  `PayloadError`. The words of the last `message_delta` that gives some are kept. At
  `message_stop` the decoder gives one `ProviderEvent::StopDetail` with them, after the held
  tool calls and before `Stop`, whatever the stop reason. They are the detail of the
  `ContentBlocked` of a refusal.
- `Dialect::error_message`: the `error.message` of an error body, given as it is. The error
  event gives the same message in its `ErrorInfo`. common-call puts the message, without the
  white space at its ends, as the detail of the case that `refine_error` or the generic table
  gives; a case a rule chose from the message (`QuotaExceeded`, `ContextTooLong`) has the whole
  message as its detail. `refine_error` itself writes no detail.
- `Dialect::max_output_tokens`: the `MaxOutputTokens` of the settings, the `max_tokens` the
  body sends. common-call puts it in the `ReplyUnusable` of a reply that stops on `max_tokens`
  and holds nothing usable.

## 0.5.0

Opens the line 0.5 (Libraries registry: minor 0.5 of
`br-llm-clients-api-anthropic-messages`): the native compaction of the API and the ban on tool
calls. With the default options, for a request with no Compaction entry, no ban on tool calls
and no instructions for a native compaction, the members, their order and their values in the
body, the headers, the decoder, the error tables and the Helm chart are as in 0.4.1 when the
cache is not required. When the cache is required, the body changes (see Changed): besides the
top-level automatic `cache_control`, it carries block markers, one that closes the tools and the
system prompt and one before a closing user text.

### Added

- `MessagesOptions::with_native_compaction(platform)`. A provider library sets it with its
  `PROVIDER_NAME`, only for a model that declares `compaction`. With it, the dialect:
  - sends a request built with `with_compaction` with the member
    `compaction: {"type":"summarize","instructions":…}`, every other member unchanged;
  - reads a `compaction` block of the reply into one `ProviderEvent::Compaction` at its
    `content_block_stop`: the `content` as the summary, character for character, the
    `signature` as replay material in the format `br-llm-clients-api-anthropic-messages/compaction`;
    a blank summary gives no block, a block with no signature has no replay material;
  - sends a stored Compaction entry as the native block `{"type":"compaction","content","signature"}`
    when the part is the first of the rendering, its replay material is text in the compaction
    format and its producer names the platform of the options. The block opens an assistant
    message, or heads the next assistant message when its own user message holds nothing else.
- The usage of a call that runs a compaction is the whole work of the call: the top-level counts
  of the API (which hold the other iterations, the reply, and are zero when the only work is the
  compaction) plus the counts of every `compaction` entry of `usage.iterations` (input, cache
  read, cache write, output). The input count keeps the rule of the core: input, cache read and
  cache write together. A `message` entry is not added again. The raw usage keeps the
  `iterations` array as the API sent it. Before this, the report of a native compaction held a
  usage of zeros. Thinking tokens come from the top level only.
- The compaction header `anthropic-beta: compact-2026-09-04` on a request for a native
  compaction and on a request that holds a native block, and on no other request.
- `encode_after_refusal`: after a 400 whose `error.details.error_code` is
  `compaction_signature_invalid` or `compaction_content_mismatch`, for a request that held a
  native block and asks for no native compaction, the same request in the text form (no native
  block, no compaction header). `run` of `br-llm-clients-common-call` sends it once.
- `ToolBanParameter` (`Sent`, the default, or `Omitted`) and
  `MessagesOptions::with_tool_ban_parameter`. For a request built with
  `with_tool_calls_forbidden` that declares at least one tool, the body holds
  `tool_choice: {"type":"none"}`; not with `Omitted`, and not when the extra body holds `tool_choice`.

### Changed

- Builds on `br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4 and `br-llm-messages` 2.2.
- A Compaction entry that does not go in its native form is sent as user text, the text of
  `compaction_text` of the core (a fixed sentence, then the summary between
  `<conversation_summary>` tags; the sentence is provisional until a live comparison). The native
  block keeps the bare summary. It is never a reason to refuse.
- Without the native compaction option, a request for a native compaction is refused with
  `CompactionNotSupported`, and a `compaction` block in a reply is a `PayloadError`, as in 0.4.1.
- The extra body refuses one more member, `compaction`.
- The `Debug` of the options shows the platform of the native compaction and the `ToolBanParameter`.
- With the cache required, when the last message is a user message that ends with a text block,
  the nearest block before that text that takes `cache_control` (text that is not empty, image,
  document, tool use, tool result) gets an explicit breakpoint with the same lifetime as the
  top-level one. That is where the automatic breakpoint of the previous request sat when the
  request is the previous one plus a closing user text (a summary request), so the shared prefix
  is read at a breakpoint and not only through the lookback of the automatic one. A request uses
  at most two of the four breakpoints. Thinking, redacted thinking and compaction blocks are
  passed over. A request that ends with tool results, or that holds one user text only, is sent as
  before.
- With the cache required, the system prompt is sent as one text block that carries an explicit
  breakpoint with the top-level lifetime, so the system prompt and the tools are read on every
  call, also after a compaction changes the start of the messages. With no system prompt, the
  last tool definition carries it. Without the cache, the system prompt stays a plain string. A
  request uses at most three of the four breakpoints.
- The body keeps the fixed order of 0.4.1: `tools`, `system`, the other members by name (byte
  order: `anthropic_version`, `cache_control`, `compaction`, `max_tokens`, `model`,
  `output_config`, `stream`, `thinking`, `tool_choice`, and the members of the extra body among
  them), then `messages`; the members of every object inside are written by name. The new members
  `compaction` and `tool_choice` take their place by name. The native compaction request and the
  text form sent after a refusal use the same order. Verified live with this encoder on
  2026-12-02 (`claude-opus-5-5`, example `live_cache_matrix`): the first-party API reads on 68 of
  68 calls of the matrix; the Vertex global endpoint reads at every step of the tool loop, of the
  text rounds, of the control with the same system and tools and another user message, and of the
  repeat control, and the calls after a native compaction of a history that ends with a reply
  read. Tests on the raw bytes (`encode_order_tests`, `encode_loop_prefix_tests`) fail if the
  order changes.
- A compaction request (`with_compaction`) may end with an assistant message: the API generates no
  reply after the messages, so the prefill refusal does not apply (on-demand compaction page). A
  request for a reply that ends with an assistant message is still refused.

### Not verified

- The stream shape of the native block (the fixture follows the documentation, read on
  2026-11-27), the place of the two refusal codes in the body of a 400 on a streamed request,
  and a request with the native block at the head of an assistant message that has other
  blocks. Each needs a recorded real call.
- The cache form. Measured on Vertex (`claude-opus-5-5`, 2026-12-02): a text summary request sent
  5 s or 30 s after its step reads the whole step prefix in 12 of 12 pairs with the form this
  version sends (top-level automatic `cache_control` and block markers), with or without the ban
  on tool calls, and in 6 of 6 with the top-level member alone; with block markers alone it reads
  0 in 4 of 4. This version keeps both: the top-level member reads the messages, the marker after
  the system or the tools keeps that part readable after a change of the messages.
- On the global endpoint of one host (Vertex), calls sent seconds apart around repeated summaries
  were seen to miss an entry with a matching prefix (`claude-sonnet-5-5`: 5 of 27 calls, all in
  one run that compacted six times in a row; the five runs with one compaction read 15 of 15).
  The cause is not known. Bedrock is not measured.

## 0.4.1

### Fixed

- The members of the body come in a fixed order: `tools`, then `system`, then every other
  member by name in byte order (a member of the extra body takes its place by name), then
  `messages` last. The members of every object inside the body are written by name. 0.4.0 wrote
  the body as a `serde_json` map, so every member came by name and `messages` came before
  `system` and `tools`. The encoder now writes the order itself, so it does not depend on the
  key order of the map or on the `preserve_order` feature of `serde_json`.
- With this order, everything before `messages` is the same bytes from one step of a tool loop
  to the next, and the messages of a step are the first bytes of the messages of the next. One
  host (the global endpoint of Vertex AI) was seen to read the cache on the steps of a tool loop
  only with this order; the Anthropic API reads it with either order.
- Nothing else changes: the body holds the same members with the same values as in 0.4.0, and
  the headers, the options, the decoder and the error tables are as in 0.4.0. Raw byte tests fix
  the order.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of
`br-llm-clients-api-anthropic-messages`). The decoder gives the raw usage of the call. With
the same stream, every other event, every `Usage` event and every `PayloadError` are as in
0.3.0; the body, the headers, the options, the error tables and the Helm chart are as in
0.3.0.

### Added

- `DIALECT_NAME`, the text `anthropic-messages`, at the root of the crate. A provider library
  gives it as the dialect of its `CallEndpoint`.
- `ProviderEvent::RawUsage`: the decoder keeps one JSON object, merged from the
  `message.usage` of `message_start` and then from the `usage` of each `message_delta`, in the
  order of the stream. The merge is member by member: a later member that is present and not
  null replaces the stored one, a null member leaves it, two objects are merged in the same
  way, and a member that the later object does not hold stays. So `cache_creation` (with
  `ephemeral_5m_input_tokens` and `ephemeral_1h_input_tokens`), `service_tier`,
  `inference_geo` and `speed`, which the API gives in `message_start` only, stay in the raw
  usage. No member is read, renamed or converted; unknown members are kept.
- After a payload that changed the raw usage, the decoder gives one `RawUsage` with the whole
  raw usage, after the `Usage` event of that payload when there is one. A payload that leaves
  it unchanged, an absent or null `usage`, and a stream with no usage give none.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 (its `Dialect` is the one of 0.3).

## 0.3.0

Opens the line 0.3: an operator can choose the lifetime of the cache that
`CacheRequirement::Required` asks for, five minutes (the default, the behaviour of 0.2) or
one hour. With the default options, the headers, the body bytes and the errors are those of
0.2.1.

### Added

- `CacheTtl` (`#[non_exhaustive]`, `Copy`, `Eq`, `Hash`): `FiveMinutes`, written `5m`, the
  default and the lifetime of 0.2, and `OneHour`, written `1h`. `as_str` gives the written form;
  `CacheTtl::parse` gives the `CacheTtl` whose written form is exactly the text, or nothing.
- `MessagesOptions::with_cache_ttl` sets the lifetime. `Required` with `OneHour` sends the
  top-level `cache_control` `{"type":"ephemeral","ttl":"1h"}`; with `FiveMinutes` it sends
  `{"type":"ephemeral"}`, and the body is the body of 0.2, byte for byte. `NotRequired` sends no
  `cache_control`, whatever the lifetime. The `Debug` of the options shows the lifetime
  (`cache_ttl`).
- `MessagesCacheOptions`: the cache options of the dialect as an operator writes them in the
  setting of a provider library. `MessagesCacheOptions::new` takes a `CacheTtl`.
  `MessagesCacheOptions::from_json` takes a JSON object whose only
  member is `ttl`, optional, with the text `5m` or `1h`; an absent `ttl` gives the default.
  `ttl` gives the lifetime, which a provider library applies with `with_cache_ttl`. `Default`
  gives five minutes.
- `OptionsError::InvalidCacheOption`, given by `from_json` for a value that is not an object
  (no member), a member other than `ttl` (that member), and a `ttl` that is not one of the two
  texts (`ttl`). Its text names the member and shows no value.
- The Helm library chart `br-llm-clients-api-anthropic-messages-chart` 0.1.0, in
  `charts/br-llm-clients-api-anthropic-messages-chart` of this repository: the named template
  `br-llm-clients-api-anthropic-messages-chart.cache` renders the JSON object of the values of
  a `MessagesCacheOptions`, and its `values.schema.json` accepts what `from_json` accepts, plus
  the member `global` of Helm. It defines no environment variable.

### Changed

- `OptionsError` has two cases. It is `#[non_exhaustive]`, so an importer already matches it
  with a fallback.
- A cache of one hour is no longer outside the scope of the dialect. Explicit cache markers on a
  block still are.

## 0.2.1

### Fixed

- Every adaptive `thinking` (levels `Low` to `Max`) is sent with `"display": "summarized"`. The
  field was left out, and the models whose default omits the thinking text (Claude Opus 4.7 and
  later, Claude Sonnet 5 and later) answered with empty thinking blocks. `Off` is unchanged.

## 0.2.0

### Added

- `MessagesOptions`, `ModelPlacement`, `VersionPlacement` and `OptionsError` are exported, and
  `Map` and `Value` of `serde_json` are re-exported. `AnthropicMessages::with_options` takes the
  settings and a `MessagesOptions`; for the default options it gives the same dialect as `new`.
  `new` still takes no option.
- `ModelPlacement::Omitted` leaves the member `model` out of the body. `VersionPlacement::Body`
  writes the member `anthropic_version` with its text and drops the header `anthropic-version`.
  `with_extra_body` adds members to the top level of every body and refuses, with
  `OptionsError::ReservedExtraBodyMember`, the ten members that the dialect writes or may write.
  The `Debug` of the options and the text of the error never show a value of the extra body.
- `OptionsError` is the only error type of the crate; 0.1 defined none.
- The decoder gives a `ResponseId` event when `message.id` of `message_start` is a non-empty
  string.

### Changed

- The `Dialect` implemented is the one of `br-llm-clients-common-call` 0.2. `encode` takes the
  `RenderedHistory` that `run` made and encodes it in its order; the crate renders nothing. The
  rendering replaces the 0.1 rules on relayed texts, on the order of the tool results, on the
  structured block and on the turn in progress. A tool result holds image blocks as well as text
  blocks.
- The signature of a thinking block and the data of a redacted thinking block are replay
  material, in the formats `br-llm-clients-api-anthropic-messages/signature` and
  `br-llm-clients-api-anthropic-messages/redacted-data`. `SignatureDelta` and
  `RedactedThinkingData` carry their format. A thinking or redacted thinking block of the turn in
  progress whose replay material is missing or in another format is refused with
  `InvalidMessages`.
- The decoder gives a `ResponseEnding` where 0.1 gave a stop reason: `end_turn` is `finished`,
  `max_tokens` is `output_exhaustion`, `stop_sequence` is `stop_sequence` with no matched
  sequence, `tool_use` is `tool_use`, `refusal` is `refusal`, and any other non-empty string
  (`pause_turn` and `model_context_window_exceeded` included) is `unclassified` with the string.
- Usage: the cache fields of the `Usage` are `cache_read_input_tokens` and
  `cache_creation_input_tokens`. A `Usage` event is given when the payload changed the record
  and the record holds an input count or an output count; a cache count comes only with an input
  count and a thinking count only with an output count.
- With the default options, the headers, the body bytes for a rendering that holds the same
  messages, the order of the headers and of the arrays, and the messages of the errors are those
  of 0.1. The closed field list and the never-sent list hold with the default options only.

### Removed

- The 0.1 refusals of a message with no block and of tool call arguments that are not a JSON
  object: the rendering holds no empty message and the arguments are always a JSON object.

## 0.1.0

### Added

- `AnthropicMessages`: the dialect of the Anthropic Messages API for `br-llm-clients-common-call`.
  It implements `Dialect`, is built by `AnthropicMessages::new(&ClientSettings)` (infallible, no
  option), is `Send + Sync`, and keeps the model, reasoning level, cache requirement and maximum
  output tokens of the settings. It is the only public item.
- `encode`: one JSON body with the closed field list `model`, `max_tokens`, `stream` (always
  `true`), `messages`, `system`, `tools`, `thinking` (always present), `output_config` and
  `cache_control`; headers exactly `content-type: application/json` and
  `anthropic-version: 2023-06-01`; never a beta header or a credential; never `tool_choice`,
  sampling fields, `display` or a thinking budget.
- Messages: text, base64 image and tool result blocks (tool results first, `content` absent when
  empty, `is_error` only when true, no tool name); a `Relay` joins the `User` message before it or
  becomes a new `User` message; tool calls keep their ids; structured blocks replay as compact JSON
  text; thinking blocks (with their signature) and redacted thinking blocks (with their data) are
  sent only for the turn in progress, in place.
- Refusals before sending, as `InvalidMessages`: a last assistant message, a message with no
  block that can be sent, tool call arguments that are not a JSON object, a thinking block of the
  turn in progress without a signature, a block kind this version does not know. Also
  `StructuredOutputWithToolsNotSupported`, `ToolSchemaRejected` and `OutputShapeRejected` (unknown
  parameter kind), `ReasoningNotSupported` and `CacheNotSupported` (unknown value).
- Reasoning table: `Off` is `thinking` disabled with no effort; `Low`, `Medium`, `High`, `Extra`
  and `Max` are `thinking` adaptive with `output_config.effort` `low`, `medium`, `high`, `xhigh`
  and `max`. Cache: `Required` sets the top-level `cache_control` to ephemeral; `NotRequired` sets
  nothing.
- Tools and structured output: tool schemas as object schemas without `additionalProperties` or
  `strict`; a structured shape as `output_config.format` of type `json_schema`, closed with
  `additionalProperties: false` on every object, the shape description as the schema description.
- `decoder`: a decoder per call that reads the SSE payloads of the stream: `message_start`
  (model, usage), `content_block_start`, `content_block_delta` and `content_block_stop` for text,
  structured, thinking, redacted thinking and tool call blocks, `message_delta` (stop reason and
  usage), `message_stop`, `ping`, and the error event. Event types that are unknown are ignored;
  anything else that does not fit is a `PayloadError`.
- The stop reason is held until `message_stop`; `end_turn`, `max_tokens`, `stop_sequence`,
  `tool_use` and `refusal` map to their `StopReason`, any other non-empty text to `Other`. A tool
  call that received no argument text is held and, only when the stop reason is `tool_use`, closed
  at `message_stop` with `{}` before `Stop`; for any other stop reason it is left open so that the
  call is judged incomplete. A stream that ends without `message_stop` is always a missing marker.
- Usage: cumulative merge of `message_start` and `message_delta` usage; the input is the sum of
  `input_tokens`, `cache_read_input_tokens` and `cache_creation_input_tokens`; a `Usage` event is
  given only when the record changed and both input and output have been seen; `thinking_tokens`
  is the `output_tokens_details.thinking_tokens` of the API (given by the real API in the
  `message_delta` event), with the rules of the cache fields: `None` while no payload carried it,
  `Some(0)` when it was present with zero, kept by a later payload that does not carry it; a
  `null` counts as absent; an `output_tokens_details` that is not an object, or a
  `thinking_tokens` that is not a whole number from 0 up, is a `PayloadError`.
- Errors: `error_code` reads `error.type`; `refine_error` maps the spend-limit 429
  (`enforced_spend_limit_reached`), the usage-limit 400 prefixes, `prompt is too long` and the
  three documented thinking phrases first, then the table of codes and statuses (`overloaded_error`,
  `rate_limit_error`, `billing_error`, `request_too_large`, `authentication_error`,
  `permission_error`, status 402 and 413 with no code); it sets no delay; `request_id` reads the
  `request-id` header.
- Redacted thinking: the stream shape was recorded on 2026-10-19 from a real call to the Anthropic
  API (thinking enabled, the documented test string that forces redaction). It has 22 consecutive
  `redacted_thinking` blocks, each with its `data` in the `content_block_start`, no delta and a
  `content_block_stop`, then a text block; the recording is a test fixture and the decoder reads
  it as the shape described above, including the padded JSON of the real stream.
