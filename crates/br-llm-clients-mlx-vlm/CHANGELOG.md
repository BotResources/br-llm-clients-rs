# Changelog

All notable changes to `br-llm-clients-mlx-vlm` are documented here. The git tag
`br-llm-clients-mlx-vlm/v{version}` releases the crate; this crate is versioned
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

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-mlx-vlm`): the provider's own
words in errors and refusals. The calls, the bodies and the headers are those of 0.3.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5 and `br-llm-clients-api-openai-chat-completions` 0.5, pinned by
  the git tags `br-llm-clients-core/v0.7.0`, `br-llm-clients-common-call/v0.5.0` and
  `br-llm-clients-api-openai-chat-completions/v0.5.0`. Code that builds or matches the cases of
  `ClientError` that gain a field in core 0.7 changes.
- The detail of the cases that carry one is the message of the chat dialect; when there is none,
  the `detail` of the body `{"detail": <text>}` of mlx-vlm when it is a JSON text. The steps write
  no detail, so `ContextTooLong` of step 1 has the whole `detail` text, trimmed, as its detail.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, with the
  refusal text of the reply as its detail.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- `MlxVlmHooks` writes `error_message`. Tests through the client for the detail of step 1 and of
  the generic table, a body with no text detail, and a refusal that holds text or a tool call.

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

Opens the line 0.2 (Libraries registry: minor 0.2 of `br-llm-clients-mlx-vlm`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.1; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.1.

### Added

- `PROVIDER_NAME`, the text `mlx-vlm`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `MlxVlmClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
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

- The crate is renamed from `br-llm-providers-mlx-vlm` to `br-llm-clients-mlx-vlm`, to match the
  names of the family. The code and the public API do not change. The tag
  `br-llm-providers-mlx-vlm/v0.1.0` keeps the old name; a project that pinned it moves
  to `br-llm-clients-mlx-vlm` at `br-llm-clients-mlx-vlm/v0.1.1`.

## 0.1.0

### Added

- `MlxVlmClient`, the `Client` of `br-llm-clients-core` for one mlx-vlm server, on
  its chat route `/v1/chat/completions` under the path of the base.
  `MlxVlmClient::new` takes a `ClientSettings`, an `MlxVlmConfig` and an
  `HttpClient`, does no I/O and gives an `MlxVlmBuildError` or a client. It
  checks, in this order, the key, the extra headers, the endpoint of the route
  and the chat options, and returns the first failure. It is `Send`, `Sync` and
  `Clone`, holds one `CallSpec` behind an `Arc`, does not retry and has a
  hand-written `Debug` that shows no key, no header value and no extra body
  member.
- `MlxVlmConfig`: the base `Endpoint`, the `ReasoningTable` and the
  `Capabilities`, with `with_key`, `with_extra_body`, `with_extra_headers`,
  `with_reasoning_carry_back` and `with_id_source`. The configuration has no
  key, sends the reasoning back, and uses the `DefaultIdSource` until the
  operator sets them. The constructors check nothing.
- The library builds the chat options: the reasoning field `reasoning_content`,
  the reasoning carry-back field `reasoning_content` when the reasoning is sent
  back, the token limit member `max_tokens` (mlx-vlm does not read
  `max_completion_tokens`), and the extra body of the configuration.
- The key, when set, goes in `Authorization: Bearer`. With no key the request
  holds no key header. The key is the only secret removed from the texts of the
  outcome.
- `MlxVlmBuildError` (`#[non_exhaustive]`) with the cases `InvalidCredential`,
  `InvalidExtraHeader`, `InvalidEndpoint` and `InvalidDialectOptions`, each
  with a `reason` that never holds the key, a header value or a body.
- The hooks run the `Capabilities` check before the chat dialect encodes. The
  request id is the rule of the chat dialect; mlx-vlm sets none on the chat
  route.
- Errors: a 400 whose `detail` starts with `Request needs ` and holds
  `, but MAX_KV_SIZE is ` is `ContextTooLong`, with the limit read from the
  text. Every other error is left to the chat dialect and the generic table of
  `br-llm-clients-common-call`.
- The example `examples/live_check.rs`, a developer tool that is not run in CI,
  driven by `MLX_VLM_BASE_URL`, `MLX_VLM_MODEL` and `MLX_VLM_API_KEY`. Its
  eight checks include the token limit and the reuse of the prefix cache.
- The example `examples/prefix_cache.rs`: one conversation of four calls, run
  with and without the reasoning sent back, that prints the share of each
  prompt read from the prefix cache.
- Re-exports: `Endpoint`, `Secret`, `HttpClient`, `IdSource`,
  `DefaultIdSource`, `ReasoningTable`, `ReasoningRule`, `ReasoningEffort`,
  `Map`, `Value`, `Capabilities`, `CapabilitiesSpec`, `Accepted`,
  `CapabilitiesError` and `ReasoningLevel`.
