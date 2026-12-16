# Changelog

All notable changes to `br-llm-clients-omlx` are documented here. The git tag
`br-llm-clients-omlx/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.4.1

Patch of the line 0.4. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-llm-clients-common-call` 0.5.1 and `br-llm-clients-api-openai-chat-completions` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-omlx`): the provider's own
words in errors and refusals. The calls, the bodies and the headers are those of 0.3.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5 and `br-llm-clients-api-openai-chat-completions` 0.5, pinned by
  the git tags `br-llm-clients-core/v0.7.0`, `br-llm-clients-common-call/v0.5.0` and
  `br-llm-clients-api-openai-chat-completions/v0.5.0`. Code that builds or matches the cases of
  `ClientError` that gain a field in core 0.7 changes.
- Each case that carries a detail, from the steps or from the generic table, has oMLX's
  `error.message` of the body or of the error in the stream as its detail, as the chat dialect
  reads it. The steps write no detail of their own.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, with the
  refusal text of the reply as its detail.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- Tests through the client for the detail of the steps and of the generic table, an answer with
  no message, an error frame in a stream, and a refusal that holds text or a tool call.

## 0.3.0

Opens the line 0.3. The calls and the errors of a call are those of 0.2, except as listed.

### Added

- `Client::capabilities` answers the operator capabilities with `compaction` false.
- The client reads its own key of `cache_options` at build. Only an empty object is accepted; any other value fails with `InvalidCacheOptions`, whatever the cache requirement.
- A stored Compaction goes out as user text. The tool-call ban is sent as `tool_choice` `none` when tools are declared.
- The call report names the provider.

### Changed

- Breaking, the dependencies. The crate builds on `br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4 and `br-llm-clients-api-openai-chat-completions` 0.4.
- A native compaction request is refused with `CompactionNotSupported`.

## 0.2.0

Opens the line 0.2 (Libraries registry: minor 0.2 of `br-llm-clients-omlx`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.1; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.1.

### Added

- `PROVIDER_NAME`, the text `omlx`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `OmlxClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  `openai-chat-completions` (the `DIALECT_NAME` of the api library), the base URL of the root of the server, and no region. Building it
  adds no failure to `new`. `call_observed` runs `run_observed` on the `CallSpec` of the client
  with the cell of the caller and returns the outcome unchanged. `call` and the `Debug` of a
  client are unchanged.
- The requested model of a call is the model of the settings, the model id that the request
  sends unchanged.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 and `br-llm-clients-api-openai-chat-completions` 0.3.
- The live check makes each call that gets an answer with `call_observed`, and prints the
  `CallEndpoint` of the client and the raw usage that the cell holds after the call.

## 0.1.1

### Changed

- The crate is renamed from `br-llm-providers-omlx` to `br-llm-clients-omlx`, to match the
  names of the family. The code and the public API do not change. The tag
  `br-llm-providers-omlx/v0.1.0` keeps the old name; a project that pinned it moves
  to `br-llm-clients-omlx` at `br-llm-clients-omlx/v0.1.1`.

## 0.1.0

### Added

- `OmlxClient`, the `Client` of `br-llm-clients-core` for one oMLX server, on
  its chat route `/v1/chat/completions` under the path of the base.
  `OmlxClient::new` takes a `ClientSettings`, an `OmlxConfig` and an
  `HttpClient`, does no I/O and gives an `OmlxBuildError` or a client. It
  checks, in this order, the key, the extra headers, the endpoint of the route
  and the chat options, and returns the first failure. It is `Send`, `Sync` and
  `Clone`, holds one `CallSpec` behind an `Arc`, does not retry and has a
  hand-written `Debug` that shows no key, no header value and no extra body
  member.
- `OmlxConfig`: the base `Endpoint`, the `ReasoningTable` and the
  `Capabilities`, with `with_key`, `with_extra_body`, `with_extra_headers`,
  `with_reasoning_carry_back` and `with_id_source`. The configuration has no
  key, sends the reasoning back, and uses the `DefaultIdSource` until the
  operator sets them. The constructors check nothing.
- The library builds the chat options: the reasoning field `reasoning_content`,
  the reasoning carry-back field `reasoning_content` when the reasoning is sent
  back, and the extra body of the configuration.
- The key, when set, goes in `Authorization: Bearer`. With no key the request
  holds no key header. The key is the only secret removed from the texts of the
  outcome.
- `OmlxBuildError` (`#[non_exhaustive]`) with the cases `InvalidCredential`,
  `InvalidExtraHeader`, `InvalidEndpoint` and `InvalidDialectOptions`, each
  with a `reason` that never holds the key, a header value or a body.
- The hooks run the `Capabilities` check before the chat dialect encodes, and
  give the response header `X-oMLX-Request-ID` as the request id.
- Errors: a 404 with the code `not_found_error` is `ModelNotFound`; a 400 with
  the code `context_length_exceeded` is `ContextTooLong`, with the limit read
  from the message; a 409 is `Unavailable` with no delay. Every other error is
  left to the chat dialect and the generic table of
  `br-llm-clients-common-call`.
- The example `examples/live_check.rs`, a developer tool that is not run in CI,
  driven by `OMLX_BASE_URL`, `OMLX_MODEL`, `OMLX_API_KEY`, `OMLX_STRUCTURED`
  and `OMLX_MODEL_FALLBACK`. Its nine checks include the request id, the reuse
  of the prefix cache and an unknown model name.
- The example `examples/prefix_cache.rs`: one conversation of four calls, run
  with and without the reasoning sent back, that prints the share of each
  prompt read from the prefix cache.
- Re-exports: `Endpoint`, `Secret`, `HttpClient`, `IdSource`,
  `DefaultIdSource`, `ReasoningTable`, `ReasoningRule`, `ReasoningEffort`,
  `Map`, `Value`, `Capabilities`, `CapabilitiesSpec`, `Accepted`,
  `CapabilitiesError` and `ReasoningLevel`.
