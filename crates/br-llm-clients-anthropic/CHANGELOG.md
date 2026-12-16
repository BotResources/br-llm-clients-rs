# Changelog

All notable changes to `br-llm-clients-anthropic` are documented here. The git tag
`br-llm-clients-anthropic/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.5.1

Patch of the line 0.5. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-llm-clients-common-call` 0.5.1 and `br-llm-clients-api-anthropic-messages` 0.6.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.5.0

Opens the line 0.5 (Libraries registry: minor 0.5 of `br-llm-clients-anthropic`): the provider's
own words in errors and refusals. The calls, the bodies and the headers are those of 0.4.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5 and `br-llm-clients-api-anthropic-messages` 0.6, pinned by the
  git tags `br-llm-clients-core/v0.7.0`, `br-llm-clients-common-call/v0.5.0` and
  `br-llm-clients-api-anthropic-messages/v0.6.0`. Code that builds or matches the cases of
  `ClientError` that gain a field in core 0.7 changes.
- The cases of `ClientError` that carry a detail have the `error.message` of the error body, or of
  the `error` event of a 200 stream, as their detail, as the dialect reads it. This library adds
  nothing to it. A detail that echoes the key holds `[redacted]` and not the key.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds (text, a tool
  call, a structured value). Its detail is the `stop_details` of the reply, joined as
  `{category}: {explanation}`, or the one of the two that is present.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- Tests through the client for the detail of each case of the table, the detail of an `error`
  event, the removal of the key from a detail, and a refusal that holds text or a tool call.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-anthropic`). It moves to
`br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4, `br-llm-clients-api-anthropic-messages`
0.5 and `br-llm-messages` 2.2. A request with no compaction, no ban on tool calls and no cache
section in the settings sends the same body as 0.3.1: the same members, in the same fixed order,
with the same values, and the same headers, when the cache is not required. When the cache is
required, the body also carries the block markers of the dialect 0.5: one that closes the tools and
the system prompt, one before a closing user text.

### Added

- Example `live_cache_matrix` (live, billed, key from the environment only): the cache matrix of
  `br-llm-clients-gcp-vertex` (same groups, same columns) on the first-party API, as the control
  of the same bytes on another host. It includes the group code of that example by path; only its
  setup is of this crate. How to run it is in the head of the file.
- Cache options of the settings: `new` reads the section `PROVIDER_NAME` of
  `ClientSettings::cache_options()`. Its only member is `messages`, read as the cache options of the
  Messages API. When the section is there, it wins over the cache of the config (the environment
  variable and the chart default); an empty section gives the default of 5 minutes. With no
  section, the cache of the config is used. The sections of other providers are ignored.
- `AnthropicBuildError::InvalidCacheOptions { reason }`: `new` refuses a section that is not a JSON object,
  that holds a member other than `messages`, or whose `messages` is refused. The reason names the
  section and the member, never the value. The refusal does not depend on the cache requirement.
- Compaction per model: `claude-fable-5-1`, `claude-opus-5-5`, `claude-sonnet-5-5` and `claude-haiku-5-5` declare `compaction`. A model id the table does not hold declares
  no compaction.
- When the model declares compaction, the dialect gets `with_native_compaction(PROVIDER_NAME)`: a
  compaction request is sent with the `compaction` member and the beta header
  `anthropic-beta: compact-2026-09-04`, and a stored Compaction produced by this provider is sent as
  the native block. When the native block is refused with `compaction_signature_invalid` or
  `compaction_content_mismatch`, the request is sent once more with the summary as text (through
  `Dialect::encode_after_refusal`). When the model declares no compaction, a compaction request is
  refused with `CompactionNotSupported` before anything is sent, and a stored Compaction is sent as
  text.
- The ban on tool calls of `ClientRequest` is sent as `tool_choice: {"type": "none"}`
  (`ToolBanParameter::Sent`, the default of the dialect).
- `AnthropicClient` implements `Client::capabilities`: it gives the declaration of its model.
- The `CallSpec` carries `PROVIDER_NAME` (`with_provider`), so every call report names this
  provider, on success and on failure.
- The live-check example gains (g) the tool ban and the cache read: the same request of more
  than 4096 tokens with one tool, sent with the cache required, then with the ban; it passes when
  the second call reads the cache. It gains (h) a native compaction round trip when the model
  declares compaction: a compaction request, then a request that starts with the returned block.

### Not verified

- No live call was made for this version. The beta header and the native block on this
  provider, the cache read under the ban, and the resend in text form are checked only against a
  local test server; the live checks (g) and (h) are ready to run.
- The resend in text form may be refused again when the turn in progress holds thinking; the
  second refusal is then returned as is.
- The `Usage` of a compaction reply is 0 input and 0 output tokens (the top-level usage); the
  cost is only in the raw usage (`usage.iterations`).

## 0.3.1

### Changed

- Pins `br-llm-clients-api-anthropic-messages` 0.4.1: the members of the body come in a fixed
  order, `tools` and `system` first and `messages` last. The body holds the same members with
  the same values as in 0.3.0.

## 0.3.0

Opens the line 0.3 (Libraries registry: minor 0.3 of `br-llm-clients-anthropic`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.2; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.2.

### Added

- `PROVIDER_NAME`, the text `anthropic`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `AnthropicClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  `anthropic-messages` (the `DIALECT_NAME` of the api library), the base URL of the base of the config, or the default base `https://api.anthropic.com/` when the config gives none, and no region. Building it
  adds no failure to `new`. `call_observed` runs `run_observed` on the `CallSpec` of the client
  with the cell of the caller and returns the outcome unchanged. `call` and the `Debug` of a
  client are unchanged.
- The requested model of a call is the model of the settings, the model id that the request
  sends unchanged.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 and `br-llm-clients-api-anthropic-messages` 0.4.
- The live check makes each call that gets an answer with `call_observed`, and prints the
  `CallEndpoint` of the client and the raw usage that the cell holds after the call.

## 0.2.0

Opens the line 0.2: an operator can choose the lifetime of the prompt cache, five minutes (the
default, the behaviour of 0.1) or one hour. Built on `br-llm-clients-api-anthropic-messages` 0.3.

### Added

- `CACHE_ENV`, the text `ANTHROPIC_CACHE`: the name of the variable that holds the cache setting
  of the client. The library reads no environment variable: the runner reads it when it starts
  and gives its text to `AnthropicCache::parse`.
- `AnthropicCache`: the cache options of the client. `AnthropicCache::new` takes a `MessagesCacheOptions`.
  `AnthropicCache::parse` takes the text of the
  variable, or nothing. Nothing, an empty text and a blank text give the default, five minutes,
  the behaviour of the previous line. Any other text is a JSON object whose only member is
  `messages`, optional, parsed by `MessagesCacheOptions::from_json` of the dialect; for example
  `{"messages":{"ttl":"1h"}}`. An absent `messages` gives the default of the dialect.
  `messages` gives the `MessagesCacheOptions`. `Default` gives five minutes.
- `CacheTtl` and `MessagesCacheOptions` of the dialect are re-exported, the items of the
  signatures of the cache type.
- `AnthropicCacheError` (`#[non_exhaustive]`): `NotJson`, `NotAnObject`, `UnknownMember` with the
  member, and `InvalidMessages` with the member of the section `messages` that the dialect
  refused, when there is one. Its text names the variable and the member, and shows no value.
- `AnthropicConfig::with_cache` takes an `AnthropicCache`. A config built without it holds the
  default.
  The `Debug` of the config shows the cache options.
- `examples/live_check` runs a sixth check, (f) the cache read with the lifetime of one hour:
  the same request of more than 4096 tokens is sent twice with `CacheRequirement::Required` and
  a config built with `CacheTtl::OneHour`. It passes when the API accepts both
  calls and the second reports a cache read above zero.
- The Helm library chart `br-llm-clients-anthropic-chart` 0.1.0, in
  `charts/br-llm-clients-anthropic-chart` of this repository. It depends on
  `br-llm-clients-api-anthropic-messages-chart` 0.1.0 under the alias `messages`, and its named
  template `br-llm-clients-anthropic-chart.env` renders the container env entry
  `ANTHROPIC_CACHE` with the text `{"messages": …}`, or nothing when no value is set.

### Changed

- The dialect is `AnthropicMessages::with_options` with the default placements and the cache
  lifetime of the config. `CacheRequirement::Required` asks for that lifetime: the top-level
  `cache_control` is `{"type":"ephemeral","ttl":"1h"}` for one hour. With the default, every
  request is the one of 0.1.
- Depends on `br-llm-clients-api-anthropic-messages` 0.3 and on `serde_json` 1.

## 0.1.1

### Changed

- Pins `br-llm-clients-api-anthropic-messages` 0.2.1: every adaptive `thinking` is sent with
  `"display": "summarized"`, so the models whose default omits the thinking text answer with a
  summary of their thinking.

## 0.1.0

### Added

- `AnthropicClient`: the `Client` of the Anthropic first-party API (the Messages API on
  `api.anthropic.com`, with streaming), on `br-llm-clients-core` 0.5, `br-llm-clients-common-call`
  0.2 and `br-llm-clients-api-anthropic-messages` 0.2.
  `AnthropicClient::new(ClientSettings, AnthropicConfig, HttpClient)` is not async, does no I/O and
  refuses no model id. It checks the key, then the workspace id, then builds the base, the endpoint
  `{base}/v1/messages` and the authorizer, in this order. `call` runs `run` of common-call on one
  shared `CallSpec` and returns the outcome unchanged. It can be cloned, and a clone shares the
  `CallSpec` and the connections. Its `Debug` shows the model and the endpoint without its query,
  never the key.
- `AnthropicConfig`: the key as a `Secret`, an optional base `Endpoint` (default
  `https://api.anthropic.com/`), an optional workspace id (sent in the header
  `anthropic-workspace-id`), `with_bearer_auth` (the key goes in `authorization: Bearer` instead of
  `x-api-key`), and an optional `IdSource` (default `DefaultIdSource`). Building it cannot fail. Its
  `Debug` never shows the key, shows which header carries the key, and says whether an `IdSource` is
  set.
- `AnthropicBuildError`: `InvalidCredential`, `InvalidEndpoint` and `InvalidWorkspaceId`, each with a
  text `reason` that holds no part of the key. It is `#[non_exhaustive]`.
- The dialect of the call is a `Layered` of `AnthropicMessages` (default options) with private hooks
  that only run `Capabilities::check` with the settings; every other hook keeps its default. The key
  is the one entry of the list of secrets of the call, so a provider text or a `request-id` that
  echoes it is cleaned by `run`. The extra headers hold only `anthropic-workspace-id`, when set.
- The declared capabilities of the current ids `claude-fable-5-1`, `claude-opus-5-5`,
  `claude-sonnet-5-5` and `claude-haiku-5-5`: output limit 128000, the level `Off` refused except
  for `claude-haiku-5-5`, structured output with tools refused, everything else accepted. Any other
  id declares everything and goes to the dialect and to the API.
- The example `live_check`: a by-hand check against the real service, configured by the environment
  variables `ANTHROPIC_API_KEY`, `ANTHROPIC_BASE_URL` (required), `ANTHROPIC_MODEL` (default
  `claude-haiku-5-5`), `ANTHROPIC_WORKSPACE_ID` and `ANTHROPIC_AUTH` (`x-api-key` or `bearer`). It
  checks a plain answer, a streamed answer, a tool round trip, a structured output with three fields
  and the refusal of an unknown model id, and prints the usage of every answer. It reads no file, is
  not part of the API and is not run in CI.
