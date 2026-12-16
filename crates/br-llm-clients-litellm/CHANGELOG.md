# Changelog

All notable changes to `br-llm-clients-litellm` are documented here. The git tag
`br-llm-clients-litellm/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.5.1

Patch of the line 0.5. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-llm-clients-common-call` 0.5.1, `br-llm-clients-api-anthropic-messages` 0.6.1, `br-llm-clients-api-openai-chat-completions` 0.5.1 and `br-llm-clients-api-openai-responses` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.5.0

Opens the line 0.5 (Libraries registry: minor 0.5 of `br-llm-clients-litellm`): the provider's own
words in errors and refusals. The calls, the headers and the bodies are those of 0.4.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5, `br-llm-clients-api-anthropic-messages` 0.6,
  `br-llm-clients-api-openai-responses` 0.5 and `br-llm-clients-api-openai-chat-completions` 0.5,
  pinned by their `v0.7.0`, `v0.5.0`, `v0.6.0`, `v0.5.0` and `v0.5.0` git tags. Code that builds or
  matches the cases of `ClientError` that gain a field in core 0.7 changes.
- The `message` of the proxy's error object (in `error`, or at the top) is the detail of the cases
  that carry one; when it is not a string, the message of the route dialect. In that message, the
  value after each `Key Hash (Token) =` is replaced by `[redacted]`; the value ends at a white
  space, a `,`, a `.` or a `;`, and the rest is kept. The body of `ProviderRejected` and
  `ProviderFailed` is carried as received, with the listed secrets removed. On the responses
  route the hash is removed from the message of the error envelope too.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds. Its detail is
  the `stop_details` of the reply on the messages route, and its refusal text on the chat and
  responses routes.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- `LiteLlmHooks` writes `error_message`. Tests through the client for the detail of each status
  of the table, the hash and the key removed from a detail, an error frame in a stream, and a
  refusal on each route.

## 0.4.0

Opens the line 0.4. The routes, the key placement, the headers and the errors of a call are those of 0.3, except as listed.

### Added

- The client reads its own key of `cache_options` at build: an object whose only members are `messages` and `responses`, each parsed by its dialect. An invalid section fails with `InvalidCacheOptions`, whatever the family and the cache requirement.
- With `Required`, the member of the family replaces the cache options of the `ApiFamily`: the lifetime on the messages route, the key and the mode on the responses route.
- `Client::capabilities` answers the capabilities of the config with `compaction` false.
- The call report names the provider (`litellm`).
- A stored Compaction goes out as text. The tool-call ban is sent as `tool_choice` `none` when tools are declared. The re-exports `ChatCompletionsToolBanParameter`, `ResponsesToolBanParameter` and `MessagesToolBanParameter` let the operator omit it per family.

### Changed

- Breaking, the dependencies. The crate builds on `br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4, `br-llm-clients-api-openai-responses` 0.4, `br-llm-clients-api-openai-chat-completions` 0.4 and `br-llm-clients-api-anthropic-messages` 0.5.
- On the Messages route with the cache required, the body is that of `br-llm-clients-api-anthropic-messages` 0.5: the system prompt is one text block that carries a cache breakpoint, and a closing user text gets a breakpoint before it. The members keep their order.
- A native compaction request is refused with `CompactionNotSupported`.

## 0.3.1

### Changed

- Pins `br-llm-clients-api-anthropic-messages` 0.4.1: on the Messages route, the members of the
  body come in a fixed order, `tools` and `system` first and `messages` last. The body holds the
  same members with the same values as in 0.3.0. A wire test checks that the client sends the
  bytes of the dialect as they are.

## 0.3.0

Opens the line 0.3 (Libraries registry: minor 0.3 of `br-llm-clients-litellm`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.2; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.2.

### Added

- `PROVIDER_NAME`, the text `litellm`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `LiteLlmClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  the one of the `ApiFamily` (`openai-chat-completions`, `openai-responses` or `anthropic-messages`) (the `DIALECT_NAME` of the api library), the base URL of the root of the proxy, and no region: the proxy chooses its deployments. The deployment that served a call is the one of `LiteLlmCallOutcome`, not the endpoint. `call_observed` runs on the spec of `call`; `call_with` is unchanged and is not observed. Building it
  adds no failure to `new`. `call_observed` runs `run_observed` on the `CallSpec` of the client
  with the cell of the caller and returns the outcome unchanged. `call` and the `Debug` of a
  client are unchanged.
- The requested model of a call is the model of the settings, the model id that the request
  sends unchanged.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 and `br-llm-clients-api-openai-chat-completions` 0.3, `br-llm-clients-api-openai-responses` 0.3 and `br-llm-clients-api-anthropic-messages` 0.4.
- The api library of the family `Messages` moves from line 0.2 to line 0.4. The items that
  this crate re-exports from it are those of 0.4, so `MessagesOptions` also takes the cache
  lifetime that its line 0.3 added. With the options of 0.2, the body and the decoding of the
  family `Messages` are as in 0.2, apart from the `RawUsage` events.
- The live check makes each call that gets an answer with `call_observed`, and prints the
  `CallEndpoint` of the client and the raw usage that the cell holds after the call.

## 0.2.0

LiteLLM session affinity. The new minor opens the line 0.2: in major 0 a new
minor is a new line, and this one adds public API and an intent change (a
per-call value and a response header that 0.1 does not read).

### Added

- `LiteLlmClient::call_with(&request, &LiteLlmCallOptions, sink)`: one call
  with per-call options. It gives a `LiteLlmCallOutcome`. One client serves
  any number of sessions at once.
- `LiteLlmCallOptions` (`new`, `Default`, `with_session_id`, `session_id`):
  the per-call options. With a `SessionId`, the call sends the header
  `x-litellm-session-id: <id>`, so a proxy group with `session_affinity`
  sends every call of that session to the same deployment. A fixed extra
  header of the same name (compared without regard to case) is replaced by
  the session id for that call. With no session id, the headers are those of
  `Client::call`.
- `SessionId` (`new`, `as_str`, `Display`) and `SessionIdError`
  (`#[non_exhaustive]`: `Empty`, `TooLong`, `OuterSpace`, `InvalidByte`). A
  session id is 1 to 256 bytes from 0x20 to 0x7E, with no space at its start
  or its end. No error text holds the value.
- `LiteLlmCallOutcome` (`outcome`, `deployment_id`, `into_parts`): the
  `CallOutcome` of the call, unchanged, and the deployment that served it:
  the value of the response header `x-litellm-model-id` (the `model_info.id`
  of the deployment), on a success and on an error reply. It is absent when
  the header is absent, empty, not valid text, or holds a secret of the call.

### Unchanged

- `Client::call` is the call of 0.1.0: same `CallSpec`, same headers, no
  session header, and the outcome unchanged.

## 0.1.0

### Added

- `LiteLlmClient`, the `Client` of `br-llm-clients-core` for a LiteLLM proxy.
  `LiteLlmClient::new` takes a `ClientSettings`, a `LiteLlmConfig` and an
  `HttpClient`, does no I/O and gives a `LiteLlmBuildError` or a client. It
  checks, in this order, the key, the key placement, the extra headers, the
  endpoint of the route and the options of the dialect, and returns the first
  failure. It is `Send`, `Sync` and `Clone`, holds one `CallSpec` behind an
  `Arc`, does not retry and has a hand-written `Debug` that shows no key, no
  header value and no extra body member.
- `LiteLlmConfig`: the base `Endpoint`, the virtual key as a `Secret`, the
  `ApiFamily` and the `Capabilities`, with `with_key_placement`,
  `with_extra_headers` and `with_id_source`. The `IdSource` is the
  `DefaultIdSource` until the operator sets one; the `Debug` text says whether
  one was set and never shows it. The constructors check nothing.
- `ApiFamily`: `ChatCompletions` (the `ChatCompletionsOptions` of
  `br-llm-clients-api-openai-chat-completions`), `Responses` (the `Options` of
  `br-llm-clients-api-openai-responses`) and `Messages` (the `MessagesOptions`
  of `br-llm-clients-api-anthropic-messages`). The routes are
  `/v1/chat/completions`, `/v1/responses` and `/v1/messages` under the path of
  the base. The dialect of the route is built once, when the client is built.
- `KeyPlacement`: `AuthorizationBearer` (the default), `LiteLlmKeyHeader` (the
  header `x-litellm-api-key`) and `ConfiguredKeyHeader` (the header named by the
  setting `litellm_key_header_name` of the proxy). The two header placements
  send `Bearer ` and the key.
- `LiteLlmBuildError` (`#[non_exhaustive]`) with the cases `InvalidCredential`,
  `InvalidKeyHeader`, `InvalidExtraHeader`, `InvalidEndpoint` and
  `InvalidDialectOptions`, each with a `reason` that never holds the key, a
  header value or a body.
- `InvalidCredential`: the key is refused when it holds a byte outside 0x21 to
  0x7E, or a `"` or a `\`.
- `InvalidKeyHeader`: a `ConfiguredKeyHeader` name is refused when it is not a
  valid header name, when `br-llm-clients-common-http` manages it, or when it is
  `authorization`, `x-litellm-api-key`, `accept` or `content-type`, compared
  without regard to case.
- `InvalidExtraHeader`: the extra headers are checked in list order, and the
  first fault is returned. A fault is a name or a value that
  `br-llm-clients-common-http` refuses, a name given twice, or the name
  `accept`, `authorization` or `x-litellm-api-key`, compared without regard to
  case. The `reason` gives the index of the header, counted from 0, says
  whether its name or its value is at fault, and never shows a value.
- `InvalidEndpoint`: adding the route to the base gives a result longer than the
  limit of an `Endpoint`. `InvalidDialectOptions`: the chat completions options
  are refused by their library, and the `reason` is its text.
- The dialect given to `run` is a `Layered` of the route dialect and private
  hooks. The hooks run the `Capabilities` check before the route dialect
  encodes, give the `type` of the error object as the error code, and give the
  response header `x-litellm-call-id` as the request id.
- Errors: two rows of the proxy come first, on the error object, whatever the
  status and the route: the `type` `budget_exceeded` is `QuotaExceeded`, and a
  `type` that ends with `_model_access_denied` is `ModelNotAccessible`. Then the
  route dialect refines the error. Then, for an error with no HTTP status, the
  status in the `code` of the error object is mapped with the generic table.
- The key and its abbreviated form (`sk-...` and the last four characters) are
  the secrets of the call and are removed from every text of the outcome.
- The example `examples/live_check.rs`, a developer tool that is not run in CI.
  It reads every value from environment variables. With no argument it checks a
  cloud proxy (`LITELLM_API_KEY`, `LITELLM_BASE_URL`, `LITELLM_MODEL`); with the
  argument `mlx` it checks a proxy in front of mlx-vlm and oMLX
  (`LITELLM_MLX_BASE_URL`, `LITELLM_MLX_API_KEY`, `LITELLM_MLX_VLM_MODEL`,
  `LITELLM_OMLX_MODEL`). The checks: a plain answer, the streamed deltas, the
  usage, a weather tool called twice, a structured output with three fields
  (skipped on oMLX) and a wrong key that must give `Authentication`.
- Re-exports of the types needed to build a `LiteLlmConfig`: `Endpoint`,
  `Secret`, `HttpClient`, `IdSource`, `DefaultIdSource`, `Map`, `Value`,
  `ChatCompletionsOptions`, `ReasoningTable`, `ReasoningRule`,
  `ReasoningEffort`, `MaxTokensField`, `ToolOnlyContent`, `Options`,
  `ReasoningParameter`, `ReasoningSummary`, `PromptCacheMode`, `ServiceTier`,
  `MessagesOptions`, `ModelPlacement`, `VersionPlacement`, `Capabilities`,
  `CapabilitiesSpec`, `Accepted`, `CapabilitiesError` and `ReasoningLevel`; the
  three `OptionsError` types as `ChatCompletionsOptionsError`,
  `ResponsesOptionsError` and `MessagesOptionsError`. The `ClientSettings` of
  the client comes from `br-llm-clients-core`, and the `HttpConfig` that builds
  the `HttpClient` from `br-llm-clients-common-http`.
