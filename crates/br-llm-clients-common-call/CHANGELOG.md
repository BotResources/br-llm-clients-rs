# Changelog

All notable changes to `br-llm-clients-common-call` are documented here. The git tag
`br-llm-clients-common-call/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.5.1

Patch of the line 0.5. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8 (was 0.7), pinned by the git tag `br-llm-clients-core/v0.8.0`. An importer that names a type of core moves its own pin to that tag with this version: two versions of core give two copies of its types. The types of core are the same in 0.8; what changes is the rendering of a history, where the text of another agent in a frame is no longer escaped.

## 0.5.0

Opens the line 0.5 (Libraries registry: minor 0.5 of `br-llm-clients-common-call`).

### Changed

- Breaking, the dependencies. The library moves to `br-llm-clients-core` 0.7, pinned by the git tag `br-llm-clients-core/v0.7.0`. `br-llm-messages` stays 2.2. A dialect or a `DialectHooks` written for 0.4 compiles once it builds and matches the cases of `ClientError` as core 0.7 defines them.
- Breaking, the judgement. A reply that ends with `refusal` is `ContentBlocked` whatever it holds: text, a tool call, a structured value, or JSON that is incomplete or not valid. It was a `ModelResponse` when it held text, a tool call or a structured value. It is decided first, after the refusal of `provider_continuation`. The rule of `filtering` is unchanged.
- The cases of `ClientError` that carry a `detail` get the message of the provider: from a refusal by status, from an `Error` event, or from a `StopDetail` event for the `ContentBlocked` of the judgement. A detail that the dialect set is kept. The library writes no detail of its own. The message is cleaned of the secrets in effect before `refine_error` sees it, and the detail again before the outcome is returned. The case that a failure gives, and whether a retry could help, are unchanged.
- `ReplyUnusable` with the ending `output_exhaustion` carries the `max_output_tokens` of the dialect. With any other ending it carries none.
- The code that `error_code` gives for a refusal by status is cleaned of the secrets in effect.

### Added

- `ErrorInfo::with_message` and `ErrorInfo::message`: the message of the error, without the white space at its ends. A blank message is no message.
- `Dialect::error_message` (default: nothing): the message of a refusal body or of the text of an error event. When the decoder of a stream sets no message, the library asks it on the cleaned text of the event.
- `Dialect::error_code_of` (default: nothing): a code that the provider writes outside the body, such as in a header. It is the code of `ProviderRejected` and `ProviderFailed` when the body gives none, and nothing else: `refine_error` and `encode_after_refusal` never see it, and it never changes the case. It is not asked when the body cannot be collected.
- `Dialect::max_output_tokens` (default: nothing): the `MaxOutputTokens` that the dialect sends.
- `DialectHooks::error_message` and `DialectHooks::error_code_of`: they get the answer of the inner dialect, and the defaults keep it. `Layered` asks the inner dialect first, then the hook. `Layered::max_output_tokens` is the answer of the inner dialect.
- `ProviderEvent::StopDetail`: the reason that the provider gives with the end of the reply. It can come in any order with the other events, also after `Stop`. A second one makes the reply `MalformedResponse`. It sends no delta and changes no `Usage` and no report.

## 0.4.0

### Added

- `Dialect::encode_after_refusal`: asked once, with the request, the rendering
  and the `ErrorInfo` of a refusal by status, before the dialect refines it. It
  gives nothing (the default: the refusal goes on as before), a `ClientError`
  (the failure of the call), or an `EncodedRequest` that `run` sends once in
  place of the first. The call then goes on with the second response: its
  request id, its answered model, its reply or its refusal, which is refined
  and returned with no second resend. The times still run from the start of
  the call. The hook is not asked for an `Error` event inside a stream, nor for
  a failure of `send`.
- `Layered` passes `encode_after_refusal` to the inner dialect and gives an
  `EncodedRequest` that it returns to `after_encode` of the hooks; `check` is
  not run again.
- `CallSpec::with_provider`: the provider name (the `PROVIDER_NAME` of the
  provider library), written by `run` in the `CallReport` of every call, reply
  or refusal. A `CallSpec` made with `new` has none.

- `ProviderEvent::Compaction`: a native compaction made by the model, with its
  summary and, when the provider gives one, its replay material (format and
  text). It gives one whole `Compaction` block, inserted at once and after the
  blocks open before it. A blank summary, or a compaction after the stop, is
  a `MalformedResponse`.
- A reply that holds a `Compaction` block is not empty: with no other content,
  a filter ending does not give `ContentBlocked`, and an output exhaustion
  does not give `ReplyUnusable`. A `Compaction` block is not the answer of a
  structured output.

### Changed

- Breaking: the types of `br-llm-clients-core` and `br-llm-messages` that this
  library names are those of `br-llm-clients-core` 0.6 (tag
  `br-llm-clients-core/v0.6.0`) and `br-llm-messages` 2.2. A dialect and a `DialectHooks` written for 0.3
  compile and behave as before. A request that holds a last user text, a ban
  on tool calls or instructions for a native compaction is given to the
  dialect as it is: this library reads none of the three.

## 0.3.0

Dated 2026-11-28. Libraries registry: minor 0.3 of `br-llm-clients-common-call`.
A dialect or a provider library of line 0.2 needs no change of its code to build
on 0.3: with the new items unused, a call sends the same request and gives the
same outcome, the same deltas and the same report as on 0.2.0.

### Added

- `ProviderEvent::RawUsage(Map<String, Value>)`: the raw usage of the call so
  far, the usage block of the provider as a JSON object. A later one replaces an
  earlier one. It can come in any order with the other events, also after
  `Stop`. It never makes the reply `MalformedResponse`, it is not sent to the
  sink, it does not count as the first event of the reply, and it changes no
  `Usage`, no delta, no report and no outcome. Its `Debug` shows its members.
- `CallEndpoint`: where the calls of one client go — the provider, the dialect,
  an optional region and the base URL (the text of the base `Endpoint`, with no
  query). `CallEndpoint::new(provider, dialect, &base)`, `with_region`, and the
  accessors `provider`, `dialect`, `region` and `base_url`. `Debug`, `Clone`,
  `PartialEq`, `Eq`; no serialization.
- `RawUsageCell`: where `run_observed` keeps the raw usage of one call.
  `RawUsageCell::new` and `Default` give an empty cell; a clone shares the cell;
  `get` gives a copy of what it holds. Only this library writes into a cell. Its
  `Debug` says whether it holds a raw usage and shows none of it.
- `ObservedClient: Client`, an object-safe trait: `endpoint(&self) ->
  &CallEndpoint` and `call_observed(request, sink, &RawUsageCell)`, which gives
  the same outcome and the same deltas as `call` and keeps the raw usage in the
  cell. An `Arc<dyn ObservedClient>` is used where an `Arc<dyn Client>` is asked
  for.
- `run_observed(spec, request, sink, &RawUsageCell)`. `run` is `run_observed`
  with a cell that no one reads. Each accepted `RawUsage` event replaces what the
  cell holds before the next provider event is read, so a call that is dropped
  (by its caller or a timeout of its caller) leaves the last accepted raw usage,
  and a call that fails after a `RawUsage` event keeps it, whatever the failure.
  A call that fails before any `RawUsage` event, a refusal included, leaves the
  cell as it was. A raw usage whose JSON text holds a secret in effect (the
  listed secrets and those of the `SecretLog`, tested as for the request id) is
  not kept: the cell keeps what it held before. The library does not read,
  change or check any member of a raw usage.
- The re-exports `Map` and `Value` of `serde_json`.

### Unchanged

- `run`, `Usage`, every `Debug` text of 0.2, and the pins: `br-llm-clients-core`
  0.5.0, `br-llm-clients-common-http` 0.2.0, `br-llm-clients-common-sse` 0.1.0
  and `br-llm-messages` 2.1.0.

## 0.2.0

Dated 2026-10-28. This is a breaking line: the types of `br-llm-messages` 2.1 and
of `br-llm-clients-core` 0.5 that the crate names are the new ones, so a dialect
that compiles against 0.1.0 does not compile against 0.2.0. A library released on
a tag of line 0.1 stays valid on that tag and is not changed.

### Added

- `CallSpec::with_id_source`: the `IdSource` of the call, shared as a trait
  object. A `CallSpec` made with `new` holds the `DefaultIdSource` of the core.
  The id of a block comes from it, in the order of the blocks, when the first
  event of the block is sent.
- `ProviderEvent::ResponseId(String)`: the id that the provider gives to the
  response. An empty text is ignored entirely: it does not count as the first
  event of the reply and does not send `ResponseStarted`. A later id replaces an
  earlier one. It is sent as a metadata update and is the provider response id of
  the `ModelResponse`.
- `SecretLog`: the secrets that are made while a call runs, such as a token that
  an authorizer fetches inside `send`. `SecretLog::new` (and `Default`) makes an
  empty log; a clone shares the same list; `record` takes a `Secret` by
  reference, keeps a clone, cannot fail, and keeps a secret that equals one it
  holds only once. The log holds at most 1024 secrets and drops the one recorded
  first when a new one comes. It is `Send` and `Sync`, and its `Debug` text is
  its type name only. The library never records into a log and never empties one.
- `CallSpec::with_secret_log` sets the log and replaces an earlier one. The
  secrets in effect are the list of `with_secrets` and what the log holds at the
  moment a text is cleaned.
- `Dialect::answered_model`: takes the response headers and gives the model that
  the provider says answered, as text, or nothing. The default gives nothing.
  When the text is a valid `ModelName` and no secret in effect appears in it, it
  is the model of the `ResponseStarted` delta, of the `ModelResponse` of a reply
  with no `Model` event, and of the `CallReport`; a later `Model` event replaces
  it. Any other text is read as absent and never makes a call fail.
- `Layered<H>` and `DialectHooks`: a `Dialect` that puts a few changes over an
  inner `Dialect`. The order is fixed: `check` of the hooks, then the inner
  `encode`, then `after_encode`, and a `check` error means the inner dialect is
  not asked; `decoder` wraps the decoder of the inner dialect with
  `wrap_decoder`; `refine_error` asks the hooks first and the inner dialect
  second; `error_code`, `request_id` and `answered_model` ask the inner dialect
  first and give its answer to the hooks, whose answer is the answer. Every
  method of `DialectHooks` has a default body that changes nothing.

### Changed

- Breaking: `CallSpec::new(dialect, endpoint, authorizer, http)` no longer takes
  a model, and the model of the call no longer fills the model of the reply.
- Breaking: `Dialect::encode(&self, &ClientRequest, &RenderedHistory)`. `run`
  makes the rendering with `render_history` first; a history that cannot be
  rendered gives `InvalidMessages` and nothing is sent. `DialectHooks::check`
  gets the request; `after_encode` follows the new `encode`.
- Breaking: `ProviderEvent::Stop` carries a `ResponseEnding`;
  `ProviderEvent::SignatureDelta` and `ProviderEvent::RedactedThinkingData` carry
  a `ReplayFormat`, which the library sends unchanged.
- Breaking: the reply is a `br_llm_messages::ModelResponse` built from
  `ResponseDelta` values. The library applies each delta to a `ResponseDraft` and
  gives it to the `StreamSink` only after the draft accepts it; a refused delta is
  not given and makes the reply `MalformedResponse`. `ResponseStarted` is the
  first delta (sent when the first provider event other than `Error`, `Complete`
  and an empty `ResponseId` is accepted) and `ResponseCompleted`, with the
  corrected ending, is the last and only on success. `Model`, `Usage` and
  `ResponseId` events are sent as metadata updates when they are applied. No
  `observed_at` is set. A `Usage` event that holds one count is sent as it is.
- Blocks are given to the sink in the order of their `BlockStart`; the events of a
  later block are held until the earlier blocks close. A text block that is blank
  and a thinking block that holds no text and no replay fragment are held and are
  not sent. Held events are sent in order just before the first delta that
  qualifies. At the end of the stream the judgement runs on copies of the
  normalizer and of the draft, with ids of their own, so a failure never follows
  the release of held events.
- A block that the provider closes with complete JSON is finalized at once. A
  block closed with incomplete JSON gets no finalization. A tool call or a
  structured block still open at the end is incomplete JSON whatever its text.
  Incomplete JSON is judged by the ending of the `Stop` event as the core states:
  `ContentBlocked` for a `filtering` or `refusal` ending, `ReplyUnusable` carrying
  the ending before correction for `output_exhaustion`, and `MalformedResponse`
  for any other ending. JSON is classified as the draft reads it: a text that
  stops early is incomplete, one that is wrong before its end or that the draft
  refuses is malformed, and the arguments of a tool call must be an object. An
  empty text is incomplete, so a tool call with no argument fragment is
  incomplete.
- A signature delta fits only a thinking block, redacted data only a redacted
  thinking block, a structured delta only a structured block, and arguments only a
  tool call block; any other pairing makes the reply `MalformedResponse`.
  `ProviderContinuation` as an ending makes the reply `MalformedResponse`.
- The id of a tool call from the provider is the external id of the call, as
  received; an empty id is read as no id; a repeated id is no longer refused.
- A payload that holds only metadata (a `Model`, a `Usage` or a non-empty
  `ResponseId` event) now counts as the first event of the reply, because
  `ResponseStarted` is the first sink call: the time to the first event of the
  `CallReport` stops there.
- The crate pins `br-llm-clients-core` 0.5.0, `br-llm-clients-common-http` 0.2.0
  and `br-llm-clients-common-sse` 0.1.0 by git tag, each as `{crate}/v{version}`
  of this repository, and `br-llm-messages` 2.1.0 by the tag
  `br-llm-messages/v2.1.0` of `br-llm-messages-rs`, whose types `ProviderEvent`
  and the reply expose. A library that names the types of these crates must pin
  the same tags, so that one copy of each is resolved.
- The line of `br-llm-clients-common-http` is 0.2, because `Secret::appears_in`
  and `Response::retry_after_ms` are new in that line. `Secret`, `Endpoint`,
  `Headers`, `HttpClient` and `Authorizer`, which this crate re-exports, are now
  the types of `common-http` 0.2 and not the types of `common-http` 0.1: cargo
  keeps two copies and a value of one is not accepted as a value of the other.
  Every library that imports this crate in its line 0.2 and names one of these
  types must use the same `common-http` in the same release.
- A refusal body longer than 64 KiB is trimmed at its end before the secrets are
  replaced. Let the open start be the longest suffix of the collected bytes that
  equals the start of a secret in effect (at least one byte, fewer than the whole
  secret). The trim removes at least the open start. When a secret that is whole
  in the collected bytes reaches into the removed part, the trim goes further
  back, to the last point where each kept byte of such a secret is also inside a
  whole secret that is kept. So no byte of any secret, whole or crossing the cut,
  stays in clear, whatever the rest of the body was. The trim never keeps a byte
  that removing the open start removes, even when keeping it would be safe: with
  the secrets `xxx`, `zxz` and `zzx`, the cut bytes `xxx` give an empty text.
  Below that bound, it keeps the most bytes it can. In 0.1.0 the body was cut
  first and the secrets were replaced after, so a secret that crossed the cut left
  its first part in the text of the `ClientError` and in the text that
  `error_code` and `refine_error` read. Nothing is trimmed when the collection is
  not cut.
- The secrets are replaced in one pass over the text. Every occurrence of every
  secret in effect is found, also when occurrences overlap. Occurrences that
  share at least one byte make one range, and each range becomes one
  `[redacted]`. Occurrences that only touch, or that stand apart, keep one
  `[redacted]` each. So no byte of any occurrence stays in clear. Within one
  cleaning a placeholder is never scanned. A text that is cleaned twice is
  scanned again the second time, placeholders included: a refusal text and the
  code and the text of an `Error` event are cleaned before the dialect gets them
  and again before the outcome is returned. So with the secret `red` and the
  body `red`, the dialect gets `[redacted]` and the error holds
  `[[redacted]acted]`. In 0.1.0 each secret was replaced in turn over the whole
  text, so a secret that is a part of `[redacted]` rewrote the placeholders
  already written, and two secrets that overlapped kept a part of one of them.
- The secrets are found with an automaton over the secrets in effect, so the
  cost of a cleaning grows with the length of the text and the total length of
  the secrets, not with their product. Its storage is about 9 bytes per byte
  of the secrets. A call builds it at most once for each state of the
  `SecretLog`: the cleaning of a refusal or of an `Error` event and the cleaning
  of the outcome share it, and a secret recorded between the two makes the
  second cleaning build it again with that secret. If the secrets in effect
  hold more than 2^30 - 1 bytes in total, or if the memory for the automaton
  cannot be reserved, no automaton is built and nothing aborts: every non-empty
  text is replaced by one `[redacted]`, and a cut refusal body keeps no byte.
- A secret is also found when a text repeats it JSON-escaped, so a key that holds
  `"`, `\`, `/`, a control character or a non-ASCII character is removed when an
  error body repeats it inside a JSON string, whatever the encoder wrote for
  each character (`\"`, `\/`, `\u0022` in either case, a surrogate pair), and
  also when a proxy put that body inside another JSON string, up to three
  times. The text is read as is and also decoded up to three times: each valid
  escape is read as its character, and anything else is kept as it is. A secret
  found in any of these readings is replaced in the text at the bytes that
  wrote it. So a text that is not JSON can lose a little more than before: a
  part such as `sk\u002d1` is replaced when `sk-1` is a secret. The trim of a
  cut refusal body applies to every reading, and it also removes an escape
  that the cut left incomplete at the end, such as `\u00`, a lone `\`, or the
  first half of a surrogate pair, when a secret is in effect. A body with no
  backslash is read once, as before. The test of the request id and of the
  answered model finds these readings too. In 0.1.0 only the raw value was
  found.
- The text of a refusal that `error_code` and `refine_error` get is cut to
  64 KiB at a character boundary after the replacement. In 0.1.0 it was given
  uncut, so a replacement that made it longer gave the dialect up to ten times
  64 KiB. The error text of the outcome is cut as before.
- A secret recorded in the `SecretLog` is removed from every text of the outcome
  before the cut to 64 KiB, as the secrets of the list. The code and the text of
  an `Error` event are cleaned with the secrets in effect too, and so are the
  reason of an `unclassified` ending and the matched sequence of a `stop_sequence`
  ending inside a `ReplyUnusable`. The kind of the ending never changes: a cleaned
  text is never empty, so the core always accepts it.
- The delay of a refusal is read from `retry-after-ms` first, as
  `Response::retry_after_ms` reads it, and from `Retry-After` when the first gives
  nothing. In 0.1.0 only `Retry-After` was read. The delay of an error inside a
  stream is not changed.
- The request id of the `CallReport` is absent when a secret in effect appears in
  it, at any place in the text. In 0.1.0 it was never tested.
- An open block is found by its key in constant time, and a block that finished
  is freed, so the cost of a reply no longer grows with the square of its number
  of blocks. The deltas sent do not change.

### Removed

- `is_generated_id` and every `brgen_` id: an id is a `BlockId` from the
  `IdSource`.

## 0.1.0

### Added

- `Dialect`, the trait an api library implements for one wire dialect: `encode`
  (pure, gives an `EncodedRequest` or a `ClientError`), `decoder` (a new boxed
  `PayloadDecoder` for one call, from the `OutputMode`), `error_code`,
  `refine_error` and `request_id` (all pure). `Send` and `Sync`, object safe.
- `EncodedRequest` (body bytes and a list of headers), `ErrorInfo` (status,
  provider code, asked delay, text), `Payload` (event name and data text),
  `PayloadError`, the `PayloadDecoder` trait with its `End` result (`Events` or
  `MarkerMissing`), and `ProviderEvent` with `ProviderBlock`, the vocabulary in
  which a decoder tells the library what the provider said. `ProviderEvent`,
  `ProviderBlock` and `End` are `#[non_exhaustive]`: a later minor can add a
  case without breaking a dialect.
- `CallSpec`: the dialect (shared trait object), the `Endpoint`, the
  `Authorizer`, the `HttpClient`, the extra headers of the provider, the
  `Secret` values to remove from texts, and the `ModelId`. `Send` and `Sync`.
  The types of `br-llm-clients-common-http` that appear in these signatures
  (`Authorizer`, `Endpoint`, `Headers`, `HttpClient`, `Secret`) are re-exported.
- `run`, the call: borrows a `CallSpec`, a `ClientRequest` and a `StreamSink`,
  gives a `CallOutcome`; its future is `Send`. It checks the messages with the
  check of the core (`InvalidMessages`, nothing sent), asks the dialect to
  encode (a refusal comes back with its case unchanged, nothing sent), builds
  one request, and sends it once with the authorizer; it never retries.
- Headers. The library always sends `Accept: text/event-stream` and replaces any
  `Accept` of the dialect or of the provider; a header of the provider replaces
  a header of the dialect with the same name (case-insensitive). A header that
  the HTTP library refuses, or a name given twice inside one list, is a defect
  of the dialect or of the provider: `ProviderRejected` with no status and no
  code, a text that names which side it came from and never shows a name or a
  value, and nothing is sent. The check also covers a header that is replaced.
- Refusals. A status outside 200 to 299 is a refusal. The body is collected up
  to 64 KiB, read as text (each invalid byte sequence becomes one U+FFFD), and
  every secret of the `CallSpec` is replaced by `[redacted]`, the longest first;
  `error_code` and `refine_error` are given that text uncut (it can be longer
  than 64 KiB after the replacements; the last cleaning of the error cuts it to
  64 KiB). If the body cannot be collected the
  `ErrorInfo` holds the status and the delay, no code and an empty text.
- The Generic table. A failure of `send`: an authorizer with no credential or
  an invalid authorization is `Authentication`; a failure of the authorizer to
  fetch, a connect, TLS or timeout failure, or an interrupted send is
  `Transport`; a protocol failure is `MalformedResponse`. A refusal status: 401
  `Authentication`, 403 `PermissionDenied`, 429 `RateLimited` and 503 or 529
  `Unavailable` (both with the delay of the response), another 400 to 499
  `ProviderRejected`, any other `ProviderFailed`, both with the status, the code
  and the text. `refine_error` is asked first; when it gives `RateLimited` or
  `Unavailable` with no delay and the `ErrorInfo` holds one, the library sets
  it. An error inside a stream with no status in 400 to 599 reads the status as
  absent and is `ProviderFailed`; its code and text are cleaned and cut to 64
  KiB before the dialect sees them. A case that a later version of
  `common-http` or `common-sse` adds is read as `Transport` for a send, as
  `StreamTruncated` for a body, and as `MalformedResponse` for the SSE decoder.
- The outcome. Before it is returned, the secrets are removed from every text of
  the `ClientError` (the texts of `InvalidMessages`, `ReasoningNotSupported`,
  `LimitExceeded`, `ToolSchemaRejected`, `OutputShapeRejected`,
  `MalformedResponse`, and the code and the body of `ProviderRejected` and
  `ProviderFailed`), whoever made the text, the longest secret first, and then
  every such text is cut to 64 KiB at a character boundary. A case added to
  `ClientError` later is returned unchanged. The `CallReport` holds the request
  id found by `request_id`, the usage and the model when there were any, and the
  total duration, measured on the tokio clock from the first poll of `run`.
- The reply stream. A status of 200 to 299 is a reply; its content type is not
  checked. The chunks of the body go to the SSE decoder of
  `br-llm-clients-common-sse` with its default limit, each frame becomes a
  `Payload` and goes to the payload decoder, and the events of a payload go to
  the sink one by one: the payload decoder gets the next payload only after the
  sink returned.
  The frames that the SSE decoder returned before an error are processed first.
  A body failure is `StreamTruncated` for an interrupted body, an idle timeout
  and a total timeout, and `MalformedResponse` for an unsupported encoding and a
  protocol failure; an error of the SSE decoder is `MalformedResponse`, except
  an input that ends inside a frame, which is `StreamTruncated`; a
  `PayloadError` is `MalformedResponse` with its text.
- The first failure stops the call and the stream is not read further; no event
  after it reaches the sink. An `Error` provider event is classified by
  `refine_error` and then by the Generic table. When a failure is not itself an
  `Error` event, the rest of the same list is scanned up to a `Complete`, and
  the first `Error` found replaces the failure. When the failure is an `Error`
  event, it stands, and a later `Error` of the same list does not replace it.
  The list given by `end` is read like the list of a payload.
- `Complete` ends the call: `end` is not called, the body is not read further,
  the SSE decoder is not finished, no later failure of the body counts, the
  events after it in the same list are dropped and the frames after it are not
  decoded. When the body ends with no `Complete`, the SSE decoder is finished
  (a failure is acted on and `end` is not called), then `end` is called once:
  events are read, a `PayloadError` is `MalformedResponse`, and a missing end
  marker is `StreamTruncated`. A call that is complete with no `Stop` is
  `StreamTruncated`, whatever the stream held.
- Normalization. Blocks reach the sink in the order of their start; the events
  of a block that starts while an earlier one is open wait until every earlier
  block has closed. Indexes are made by the library when the first event of a
  block is sent, consecutive from 0. A text block sends nothing until it holds a
  non-blank character; then its start and its blank deltas go one by one just
  before that delta; a text block that stays blank is dropped with its held
  events. A tool call starts with `ToolCallStart`. These make the reply
  `MalformedResponse` when the provider event arrives: an event or an end for a
  key that is not open, a start for a key that is open, a delta that does not
  fit its block, a block event after `Stop`, a second `Stop`, a model that is
  not a valid `ModelId`, a tool name that is not a valid `ToolName`, a provider
  tool call id that starts with the reserved prefix or is already used in the
  messages of the request or in the reply.
- A tool call with no id (or an empty id) gets an id that starts with `brgen_`
  and is unique among the tool call ids of the request and of the reply;
  `is_generated_id` tells whether an id has that prefix.
- The judgement at the end of the stream is made before anything more is sent:
  it replays the events already sent, the events that closing the open blocks
  would send and the finish event on a fresh `StepDraft` (a `StepDraft` cannot
  be copied), and only if that gives a `Step` are those events sent. When it
  fails, nothing more reaches the sink. JSON of a tool call or of a structured
  value is incomplete when it is empty, when the provider did not close its
  block, or when the parser reports an unexpected end of input (the crate
  depends on `serde_json` for this); incomplete JSON is judged by the stop
  reason of the `Stop` event (`ContentBlocked` for a content filter or a
  refusal, `ReplyUnusable` for `max_tokens`, `MalformedResponse` otherwise), any
  other parse failure is `MalformedResponse`. A reply with no non-blank text, no
  tool call and no structured value is `ContentBlocked` for a content filter or
  a refusal and `ReplyUnusable` otherwise (in the structured mode, a content
  filter or a refusal with no structured block and no tool call is
  `ContentBlocked` whatever text it holds). The stop reason is then set from the
  content (`awaiting_tool_results` with a tool call, `end_turn` when the
  provider said `awaiting_tool_results` with none), the structured mode accepts
  one structured block with no text and no tool call, or, when the request
  declares tools, tool calls with no structured block (text can come beside
  them), and any other reply is `MalformedResponse`. An event that the
  `StepDraft` refuses, or a `Step` that it refuses, is `MalformedResponse`.
- The `Step` and the finish event carry the last `Usage` event; the model of the
  `Step` is the last `Model` event or else the `ModelId` of the `CallSpec`. The
  `CallReport` holds the last `Usage` and the last `Model` on success and on
  failure (absent when there was none), and the time to the first event, which
  runs from the start of the call to just before the first call of the sink and
  is absent when the sink got no event.
