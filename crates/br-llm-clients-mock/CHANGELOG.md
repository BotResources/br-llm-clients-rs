# Changelog

All notable changes to `br-llm-clients-mock` are documented here. The git tag
`br-llm-clients-mock/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.8.1

Patch of the line 0.8. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8 (was 0.7), pinned by the git tag `br-llm-clients-core/v0.8.0`. An importer that names a type of core moves its own pin to that tag with this version: two versions of core give two copies of its types. The types of core are the same in 0.8; what changes is the rendering of a history, where the text of another agent in a frame is no longer escaped.

## 0.8.0

Opens the line 0.8 (Libraries registry: minor 0.8 of `br-llm-clients-mock`).

### Changed

- Breaking, the dependency. The mock moves to `br-llm-clients-core` 0.7, pinned by the git tag `br-llm-clients-core/v0.7.0`. An importer moves its own pin of core to that tag. `br-llm-messages` stays 2.2. Code that builds or matches the cases of `ClientError` that gain a field in core 0.7 changes.
- Breaking, a success that ends with `refusal` gives `ContentBlocked` with no detail, whatever it holds: text, a runtime tool call, a structured value or any other block. It was served as a response when it held text, a tool call or a structured value. Its ending is no longer corrected to `tool_use` when it holds a runtime tool call, in the deltas and in `derive_deltas` too. The rule of `filtering` is unchanged.
- Any `ClientError` in a failure, a cut or a broken stream is given as it is, with any detail and any `MaxOutputTokens`.

### Added

- The `ReplyUnusable` of a success that ends with `output_exhaustion` carries the `MaxOutputTokens` of the settings of the handle that makes the call.

## 0.7.0

Opens the line 0.7 (Libraries registry: minor 0.7 of `br-llm-clients-mock`).

### Changed

- Breaking, the dependencies. The mock moves to `br-llm-clients-core` 0.6 and to `br-llm-messages` 2.2. An importer moves its own pins of both.
- Breaking, the capabilities. A `CapabilitiesSpec` has the field `compaction`, so a spec written with every field named adds it. `CapabilitiesSpec::everything()` sets it.

### Added

- `capabilities` of `Client`: the mock gives the capabilities that it was built with. Every handle of a mock gives the same.
- The refusal `CompactionNotSupported`, the last of the checks of the capabilities, for a request for a native compaction on a mock whose capabilities say no.
- A `Compaction` block in a reply is sent whole, as a block of any other kind. It counts as a text in the checks of a success, and the identity source renews its id. The mock does not read the ban on tool calls and does not ask that the reply to a request for a native compaction hold a `Compaction` block.
- The report of a call of the mock holds no provider name.

## 0.6.0

### Changed

- Breaking, the types of a reply. A reply holds a `ModelResponse` where it held a `Step`. A hang and a cut count deltas. A broken stream holds `ResponseDelta` values. The sink receives `ResponseDelta` values, and `RecordingSink` keeps them. The types `Step`, `StreamEvent` and `WireMessage` no longer exist for the mock.
- Breaking, the events. `derive_events` is replaced by `derive_deltas`, which takes a turn, a response and a chunking. `DerivedEvents` becomes `DerivedDeltas` and `before_finish` becomes `before_completed`. The names `EventCountOutOfRange` and `StepSettingWithoutStep` become `DeltaCountOutOfRange` and `ChunkingWithoutResponse`. The text cut applies to the same four kinds. The signature has no separate delta: it is replay material, sent whole. `DerivedDeltas::events()` becomes `deltas()`. `RecordingSink::events` and `wait_for_events` become `deltas` and `wait_for_deltas`, and `WaitForEvents` becomes `WaitForDeltas`.
- Breaking, the identities. The call gives the response the entry of the request and block identities from a source, citations included. A mock built with no source makes its own `SequentialIdSource`, which starts at `DEFAULT_ID_START`. A source that repeats an identity inside one response, or gives an identity equal to the entry of the request (which is the id of the response), gives `ProviderRejected` with the code `mock.identity_collision`.
- Breaking, the model. The mock no longer gives the response the model of the settings when the response holds none. The model of the report of a success is the model of the response, and a reply no longer sets the two models apart: `model` is removed from the builder of a success, and the builders of a failure, a cut and a broken stream take a `ModelName`.
- Breaking, the ending. A response that holds a runtime tool call ends with `tool_use` in the deltas and in the response the call gives, whatever ending the reply gave. This replaces the other endings.
- Breaking, the history. The check of the history is `render_history` of core. The rule about a tool call answered by id in the next `User` message, and the examples of it, are gone. The rules are those of core.
- Breaking, the count of deltas. `ResponseStarted` is a new first delta, and the usage moves from the finish event to a metadata update. For the same content, the number N of a cut and of a hang and the gate positions shift.
- Breaking, the images. The image checks read the images in the order that core states.
- Breaking, the broken stream. Its deltas keep the identities they hold, unless the test asks for the identities of the request with `with_request_identities`.
- Breaking, the history may start with an `Assistant` message. The mock 0.5 refused it. Core judges neither the first message nor the last of a rendering.
- Breaking, the usage. `UsageBreaksCounting` also covers a cache count with no input count and a thinking count with no output count.
- Breaking, the reply checks. The refusal of a response that holds a tool call whose id is the id of a tool call of the request is gone, with the renaming of tool call ids (`rename_tool_call_ids`) and the helper `tool_call_id`. Identities come from a source and never repeat within one source. An external id that repeats is a matter of core, which makes the wire ids distinct.
- Breaking, the fold of `RecordingSink`. `RecordingSink::fold` exists in 0.5.0 and takes a model id; it takes none now, because the model comes from the deltas, and it folds the deltas it holds into a `ModelResponse`.
- Breaking, the types inside the capabilities and the errors. `ModelId` becomes `ModelName`, `ImageMime` becomes `MediaType` (so a set of image media types is an `Accepted<MediaType>`), and `ReplyUnusable` carries a `ResponseEnding`. The capabilities are still the types of `br-llm-clients-core`, re-exported at the same paths.
- Breaking, the dependencies. The mock needs `br-llm-clients-core` 0.5.0, pinned by the git tag `br-llm-clients-core/v0.5.0`, and `br-llm-messages` 2.1.0, pinned by the git tag `br-llm-messages/v2.1.0`, both with the same git url as an importer uses. An importer that names core or messages pins the same tags, `br-llm-clients-core/v0.5.0` and `br-llm-messages/v2.1.0`; with another tag it gets two copies of the types, which are not the same types.

### Added

- The response sketch `Sketch` and the short forms `Reply::text`, `Reply::tool_call` and `Reply::structured`. A reply takes a sketch wherever it takes a `ModelResponse`. `JsonInput` and `ResponseInput` are the types of their arguments, and both are `#[non_exhaustive]`.
- `SequentialIdSource` and the constant `DEFAULT_ID_START`, with `MockBuilder::id_source`. A clone shares the count; `next_number` and `given` read it; `next_entry_id` and `next_turn_id` take from the same count. A source asked for an identity at or above the number 2^62 - 1 panics instead of repeating one.
- `derive_deltas` takes a turn, and a response or a sketch; a sketch that breaks a rule of `br-llm-messages` gives `SketchInvalid`. `fold_deltas` and `fold_partial` with `PartialFold` and `Stop`.
- The code `CODE_IDENTITY_COLLISION`, `mock.identity_collision`.
- `MockBuildError` cases `SketchInvalid` and `DerivationFailed`. `DerivationFailed` is a guard only: it carries the reason of `br-llm-messages` when that crate refuses a delta of a derivation, no test of this crate reaches it, and a caller is not expected to meet it. The type stays `#[non_exhaustive]`.

## 0.5.0

### Changed

- Breaking: the order of the refusals. The check of the messages moves to the
  first place. In 0.4 the order was: level, cache, tokens, messages, tools,
  structured output, structured output with tools, images, image media types.
  In 0.5 it is: messages, level, cache, tokens, tools, structured output,
  structured output with tools, images, image media types. A request whose
  list of messages is not valid and that also breaks the rule of the level, of
  the cache or of the tokens gave that refusal in 0.4 and gives
  `InvalidMessages` now. Every other pair of broken rules gives the answer it
  gave.
- Breaking: a mock with an empty set of levels refused every call with
  `ReasoningNotSupported` in 0.4. It now refuses every call whose messages pass
  the check of the messages; a call with a list that does not pass gives
  `InvalidMessages`.
- Breaking: the `reason` of `ReasoningNotSupported` is the text of
  `br-llm-clients-core` 0.4.1, which names the model id of the settings. It
  named the mock in 0.4. The case and the level are the same.
- Breaking: the dependency on core. The mock needs `br-llm-clients-core` 0.4.1
  or later on the line 0.4, pinned by path and version `0.4.1`. An importer that
  names `br-llm-clients-core` itself by a git tag moves it to the tag of 0.4.1
  together with the mock.
- Not a promise: the `Debug` text of `Capabilities`, `CapabilitiesSpec`,
  `Accepted` and `CapabilitiesError` is the one that core gives now.
- Not breaking: `Capabilities`, `CapabilitiesSpec`, `Accepted` and
  `CapabilitiesError` are the types of `br-llm-clients-core`, re-exported by
  the mock at the same paths, not copies. The mock calls
  `ClientRequest::check_messages` of core first, then `Capabilities::check` of
  core. The statement of 0.4 that
  `CapabilitiesSpec::everything` is the only way to build capabilities without
  writing every field is withdrawn.
- Not breaking: code written for 0.4 compiles unchanged when it uses only these
  items, which are facts of core 0.4.1. `Accepted` is an enum with the variants
  `Any` and `Only(Vec<T>)`, not marked non-exhaustive. `CapabilitiesSpec` is a
  struct with the same eight public fields and types as in 0.4, not marked
  non-exhaustive, so the struct syntax with or without
  `..CapabilitiesSpec::everything()` compiles; `everything()` has the same
  signature. `Capabilities::new` takes a `CapabilitiesSpec` by value and gives
  `Result<Capabilities, CapabilitiesError>`. `CapabilitiesError` has one case,
  `InconsistentCapabilities`, with no field, and the `Display` text `images are
  supported but the set of image media types is empty`. The four types have
  `Debug`, `Clone`, `PartialEq` and `Eq`; `CapabilitiesError` also has `Display`
  and `Error`.

### Added

- The operations that core 0.4.1 adds are available through the re-export:
  `CapabilitiesSpec::nothing`, `CapabilitiesSpec::max_output_tokens_of`,
  `Capabilities::normalized`, `Capabilities::everything`,
  `Capabilities::nothing`, `Capabilities::check`, and the accessors of
  `Capabilities` (`spec`, `reasoning_levels`, `image_media_types`,
  `max_output_tokens`, `tools`, `structured_output`,
  `structured_output_with_tools`, `caching`, `images`,
  `accepts_structured_output_with_tools`). `structured_output_with_tools` is
  new; the other accessors were private in 0.4.

### Removed

- Breaking: the rule `mock.unknown_value`, the constant `CODE_UNKNOWN_VALUE`
  and the refusal of a `CacheRequirement` or an `OutputMode` that the mock does
  not know. The mock has no rule for a value that it does not know; core 0.4
  defines no value that could trigger the rule, so only a `use` of the constant
  stops compiling.

## 0.4.0

### Changed

- Breaking: follows `br-llm-clients-core` 0.4.0 and `br-llm-messages` 0.5.0
  (tag `br-llm-messages/v0.5.0`), its line 0.5. The types of both libraries in
  the public API are now those of these releases; an importer must move to
  them too, because the types of the earlier releases are not the same types.
  The behaviour of the mock is unchanged: what `br-llm-messages` 0.5 changes
  (a required id on a user input, entry ids unique in a conversation,
  `DuplicateEntryId` in place of `DuplicateTurnId`, the conversation schema
  `br-llm-messages/3`) lies in types the mock does not use, and the steps,
  stream events and stream draft it builds on are unchanged from 0.4.
- Contract: the intent now states that the types of `br-llm-messages` it
  names are those of its line 0.5. Nothing else in the contract changes.
- Panic message updated: an assistant block kind unknown to 0.5 stays
  `unreachable!`, and the message now names 0.5. A new kind needs a
  `br-llm-messages` intent change, hence a new 0.x line outside `^0.5.0`.

## 0.3.0

### Added

- `MockClient` implements `Client::settings`: each handle gives back its own
  `ClientSettings`. A clone gives back the settings of the handle it was cloned
  from, and a handle made with `with_settings` gives back the settings it was
  made with.

### Changed

- Breaking: follows `br-llm-clients-core` 0.3.0 and `br-llm-messages` 0.4.0 (tag
  `br-llm-messages/v0.4.0`). The types of both libraries in the public API are
  now those of these releases; an importer must move to them too, because the
  types of the earlier releases are not the same types. A `MockClient` handle
  now also answers the new required `Client::settings` of core 0.3.

### Tests

- The original mock, a clone, a handle with other settings, a clone of that
  handle and a handle made from it each give back their own settings, and a
  call through a handle is logged with the settings that handle gives back.

## 0.2.0

### Changed

- Breaking: follows `br-llm-clients-core` 0.2.0 and `br-llm-messages` 0.3.0 (tag
  `br-llm-messages/v0.3.0`). The types of both libraries in the public API are
  now those of these releases; an importer must move to them too, because the
  types of the earlier releases are not the same types. No API of this crate is
  added, removed or renamed.

## 0.1.0

### Added

- `MockClient`, a `Client` of `br-llm-clients-core` that answers from a script
  the test writes. It makes no network call, reads no clock, starts no thread,
  opens no file, uses no global and depends on no async runtime. It is `Send`
  and `Sync`, usable as a trait object, cloneable (a clone shares script, rules,
  fallback and log) and can make handles with other `ClientSettings`
  (`with_settings`). Built with `MockClient::new` or `MockClient::builder`
  (`MockBuilder`: `reply`, `rule`, `fallback`, `log` on or off, `build`). After
  the build, `push_reply`, `push_rule`, `set_fallback` and `remove_fallback`
  change the script.
- `Capabilities` is made from a `CapabilitiesSpec` with `Capabilities::new`,
  which refuses an inconsistent spec with
  `CapabilitiesError::InconsistentCapabilities` (images on, no accepted image
  media type). `CapabilitiesSpec::everything()` is the single starting point
  that accepts any reasoning level and image media type, the largest output
  tokens and every feature; its public fields can be changed before `new`.
  `Accepted` is `Any` or `Only` a set of values (reasoning levels, image media
  types).
- Strictness: the mock is always strict and refuses with the `ClientError` case
  of a real client library, in the order settings first, then request, using
  `ClientRequest::check_messages` of core for the message rules. A refusal takes
  no entry and no rule, sends no event and reports a zero duration only. A
  `CacheRequirement` or an `OutputMode` unknown to the mock gives
  `ProviderRejected` with the code `mock.unknown_value`.
- `Reply` and its checked builders `Reply::success`, `failure`, `cut`, `hang`
  and `broken_stream`, each giving a `ReplyBuilder<K>`. The kind `K` is one of
  the marker types `SuccessKind`, `FailureKind`, `CutKind`, `HangKind` and
  `BrokenStreamKind`, bound by the sealed traits `ReplyKind`, `Reported` and
  `NamesUsage`. This typestate is a deliberate compile-time guarantee: a hang
  has no report values (`model`, `request_id`, `time_to_first_event`,
  `total_duration` need `Reported`), and only a failure, a cut and a broken
  stream can name a `usage` (`NamesUsage`) because a success takes the usage of
  its step. `gate_at`, `chunking` and `rename_tool_call_ids` are on every kind;
  `chunking` and the renaming need a reply that has a step.
  `build` returns a `Reply` or a `MockBuildError`.
- `MockBuildError` (`#[non_exhaustive]`) reports a reply or a rule that breaks a
  rule when it is built: `UsageBreaksCounting` (the cache read and cache write
  tokens together above the input tokens, compared without overflow, or the
  thinking tokens above the output tokens), `EventCountOutOfRange`,
  `GatePositionOutOfRange`, `ChunkSizeZero`, `StepSettingWithoutStep`,
  `FirstEventAfterEnd`, `FirstEventWithoutEvent` and `RuleLimitZero`.
- `ReplySource` makes a reply a value (`ReplySource::value`, or `From<Reply>`)
  or a function (`ReplySource::function`) of one `ReplyContext` (`request`,
  `settings`, `sequence`, `claimed_before`). `Rule` pairs a matcher, a function
  of one `MatchContext` (`request`, `settings`, `sequence`), with a reply
  source, and has an optional limit of uses (`with_limit`). A success is checked
  against the request (`ContentBlocked`, `ReplyUnusable`, `MalformedResponse`).
- `tool_call_id` makes ids of the form `{prefix}-{seq}` or `{prefix}-{seq}-{i}`.
- `derive_events` and `Chunking` (`none`, `text`, `thinking`, `tool_arguments`,
  `structured`): the pure derivation of the `StreamEvent` list of a step, with
  text, thinking, tool call arguments and structured value cut into pieces of K
  Unicode scalar values. `DerivedEvents` gives the list (`events`) and the
  number of events before the finish event (`before_finish`). Folding the events
  with the stream draft of `br-llm-messages` gives the step back.
- Script and rules: claim order fixed by the first poll, atomic claims, rules
  tried in the order added as they stood when the call began, limits, fallback.
  An exhausted script gives `ProviderRejected` with the code
  `mock.script_exhausted`; a reply function that returns a `MockBuildError`
  gives the code `mock.invalid_reply`. The codes are exported as
  `CODE_SCRIPT_EXHAUSTED`, `CODE_INVALID_REPLY` and `CODE_UNKNOWN_VALUE`. A
  failure of the mock to assemble a reply that was already checked gives
  `MalformedResponse`, never a `mock.` code.
- The call log: `LoggedCall` (`sequence`, copies of `request` and `settings`,
  `served`, `state`), `Served` (`Entry`, `Rule`, `Fallback`, `Exhausted`,
  `Refusal`, `Nothing`, `NotYetClaimed`), `CallState` (with `kind`) and
  `StateKind`, `log`, `calls`, `unused_entries`, `unused_uses`,
  `wait_for_calls` and `wait_for_state`. `LogDisabled` is the error of
  `wait_for_state` when the log is switched off.
- `Gate` (`new`, `open`, `release`, `waiting`, `is_open`, `wait_for_waiting`) to
  decide when a reply goes on, and `RecordingSink` (`new`, `events`, `take`,
  `len`, `is_empty`, `wait_for_events`, `fold` with a model id). `fold` returns
  a `FoldError` (`reason`) when the events do not fold into a step.
- The wait futures (`WaitForCalls`, `WaitForState`, `WaitForWaiting`,
  `WaitForEvents`) are `Send`, `Sync`, `Unpin` and `'static`, and `#[must_use]`
  like `MockBuilder`, `ReplyBuilder` and `Chunking`. A waker is released when it
  is replaced or when its future is dropped, and is never cloned, dropped or
  woken under a lock. A waker that panics on wake does not stop the others:
  every waker is woken first, then the first panic is re-raised from `open`,
  `release`, a poll, and also from a drop (the end of a call, a gate pass)
  unless the thread is already panicking, in which case the panic is dropped so
  that the process does not abort. A call that is begun when a waker panics is
  logged as dropped once its future is dropped, never as running forever.
- A call that meets no gate, no hang and no sink that is not ready is complete
  at its first poll. No lock is held while a sink, a matcher or a reply
  function runs; a panic in user code leaves the mock usable.
