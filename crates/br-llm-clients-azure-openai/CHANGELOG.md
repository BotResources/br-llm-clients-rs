# Changelog

All notable changes to `br-llm-clients-azure-openai` are documented here. The
git tag `br-llm-clients-azure-openai/v{version}` releases the crate; this crate
is versioned separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.4.1

Patch of the line 0.4. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-llm-clients-common-call` 0.5.1, `br-llm-clients-api-openai-chat-completions` 0.5.1 and `br-llm-clients-api-openai-responses` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-azure-openai`): the
provider's own words in errors and refusals. The calls, the bodies and the headers are those of
0.3.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5, `br-llm-clients-api-openai-responses` 0.5 and
  `br-llm-clients-api-openai-chat-completions` 0.5, pinned by their `v0.7.0`, `v0.5.0`, `v0.5.0` and
  `v0.5.0` git tags. Code that builds or matches the cases of `ClientError` that gain a field in
  core 0.7 changes.
- Each case that carries a detail, from the rows of this library or from the tables, has Azure's
  `error.message` of the body or of the error in the stream as its detail, as the api libraries
  read it. The rows write no detail of their own.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, with the
  refusal text of the reply as its detail.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- Tests through the client, on both routes, for the detail of the rows of this library and of the
  generic table, a stream error, and a refusal that holds text or a tool call.

## 0.3.0

Opens the line 0.3. The calls, the headers, the errors of a call and the capabilities are those of 0.2. With settings that hold no section under `azure-openai`, the bodies are those of 0.2.

### Changed

- The crate builds on `br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4, `br-llm-clients-api-openai-responses` 0.4 and `br-llm-clients-api-openai-chat-completions` 0.4.
- The client reads its own section (`azure-openai`) of the cache options of the settings. On the Responses route, with `Required`, its `responses` member replaces both the prompt cache key and the cache mode of the `Options` of the caller.

### Added

- `AzureOpenAiBuildError::InvalidCacheOptions`: the section is not an object, holds a member other than `responses`, or holds a `responses` that the dialect refuses. Refused when the client is built, on both routes, whatever the `CacheRequirement`. The reason names the member and holds no value.
- `capabilities` of `Client`: the capabilities of the config with `compaction` false, or `Capabilities::nothing()` when the config holds none (the client still checks no capability then).
- The provider name `azure-openai` is set on every `CallReport`, with `CallSpec::with_provider`.
- The crate re-exports `ToolBanParameter`. The ban on tool calls follows the `tool_ban_parameter` of the options that the caller gives, `Sent` by default. A live check of the cache read with it is not part of this release.

## 0.2.0

Opens the line 0.2 (Libraries registry: minor 0.2 of `br-llm-clients-azure-openai`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.1; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.1.

### Added

- `PROVIDER_NAME`, the text `azure-openai`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `AzureOpenAiClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  `openai-chat-completions` for the route `ChatCompletions` and `openai-responses` for `Responses` (the `DIALECT_NAME` of the api library), the base URL of the endpoint of the resource, before the path of the route (on both forms), and no region: the region and the data zone of a deployment are not known to this library. Building it
  adds no failure to `new`. `call_observed` runs `run_observed` on the `CallSpec` of the client
  with the cell of the caller and returns the outcome unchanged. `call` and the `Debug` of a
  client are unchanged.
- The requested model of a call is the model of the settings, the model id that the request
  sends unchanged.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 and `br-llm-clients-api-openai-chat-completions` 0.3 and `br-llm-clients-api-openai-responses` 0.3.
- The live check makes each call that gets an answer with `call_observed`, and prints the
  `CallEndpoint` of the client and the raw usage that the cell holds after the call.

## 0.1.0

Dated 2026-11-02. First release. The library is built on
`br-llm-clients-common-call` 0.2 (tag `br-llm-clients-common-call/v0.2.0`),
`br-llm-clients-api-openai-chat-completions` 0.2 (tag
`br-llm-clients-api-openai-chat-completions/v0.2.0`),
`br-llm-clients-api-openai-responses` 0.2 (tag
`br-llm-clients-api-openai-responses/v0.2.0`), `br-llm-clients-core` 0.5 (tag
`br-llm-clients-core/v0.5.0`) and `br-llm-clients-common-http` 0.2 (tag
`br-llm-clients-common-http/v0.2.0`), the pins of common-call 0.2.

### Added

- `AzureOpenAiClient`, built by `new` from a `ClientSettings`, an
  `AzureOpenAiConfig` and an `HttpClient`, implements `Client` for a classic
  Azure OpenAI resource. Every call is a `POST` to one route of the resource,
  through the dialect of that route, with the key in the header `api-key`.
  `call` is `run` of common-call, and its outcome is given unchanged;
  `settings` gives the settings. The client is `Send`, `Sync` and `Clone`. Its
  `Debug` shows the deployment (the model of the settings) and the endpoint of
  the route without its query, and no key and no header value. `new` does no
  I/O, builds no `HttpClient`, sets no timeout, and the client keeps nothing
  between calls.
- The routes, added after the endpoint of the resource, segment by segment:
  - v1 form: `/openai/v1/chat/completions` and `/openai/v1/responses`, with no
    `api-version`;
  - dated form: `/openai/deployments/{deployment}/chat/completions` and
    `/openai/responses`, each with the query `api-version` set to the dated
    value.
  A query already in the endpoint of the resource is kept and sent. An endpoint
  whose path ends with the segment `openai` or the segments `openai/v1`, or
  whose query holds a pair named `api-version`, is refused. The model of
  the settings goes, unchanged, in the `model` member of the body on every route
  and form; on the dated Chat Completions route it is also the deployment
  segment of the path.
- `new` checks, in this order, the key, the api version, the endpoint of the
  route and the options of the dialect, and gives the first refusal; nothing is
  built after it.
- The key is the only secret given to common-call: it is cut from every error
  text, and a request id that holds it is dropped. No `SecretLog` is set.
- `AzureOpenAiConfig`, with `Debug` and `Clone`, built by `new` from an
  `Endpoint`, a `Secret` key, an `AzureOpenAiApi` and an `AzureOpenAiVersion`;
  it cannot fail and has no default. Its builders check nothing:
  `with_capabilities` adds a `Capabilities`, and `with_id_source` adds an
  `IdSource` for the block ids of the reply (the default of common-call
  otherwise). Its `Debug` shows the endpoint without its query, the route, the
  form, the capabilities and only whether an id source is set; never the key.
- The `Debug` of `AzureOpenAiApi` shows only the name of the Chat Completions
  route, never its options, because the `Debug` of `ChatCompletionsOptions`
  prints the values of the extra body. For the Responses route it shows the
  `Debug` of the `Options`, which names the extra body members and never their
  values.
- `AzureOpenAiApi`, `#[non_exhaustive]`: `ChatCompletions` holds the
  `ChatCompletionsOptions` of the Chat Completions dialect and `Responses` holds
  the `Options` of the Responses dialect, both unchanged. The library sets no
  option of a dialect and adds no member to the body.
- `AzureOpenAiVersion`, `#[non_exhaustive]`: `V1`, or `Dated` with the text of
  an `api-version`.
- `AzureOpenAiBuildError`, `#[non_exhaustive]` with `Debug`, `Clone`,
  `PartialEq`, `Eq`, `Display` and `Error`, with the cases `InvalidCredential`
  (the key holds a character outside `!` to `~`; the reason is a fixed text;
  an empty key cannot be built, `Secret::new` refuses it), `InvalidApiVersion`
  (a dated value that is not `YYYY-MM-DD`, with or without the suffix
  `-preview`; the reason is a fixed text),
  `InvalidEndpoint` (the endpoint path ends with `openai` or `openai/v1`, or its
  query holds a pair named `api-version` in any letter case, with a fixed
  reason; or the endpoint of the route cannot be built, for example a
  deployment name that is `.` or `..` on the dated Chat Completions route, or a
  path that is too long, and the reason is the text of the HTTP library error,
  without its `invalid endpoint:` prefix) and `InvalidDialectOptions` (the Chat
  Completions dialect refuses its options; the reason is the text of its
  `OptionsError`). Each case holds a text `reason`, which never holds the key
  or a header value.
- When the config has a `Capabilities`, every call checks it against the
  settings and the request before the dialect encodes it, and gives the refusal
  of `br-llm-clients-core`. Without it, no capability is checked.
- Error rows before the table of the dialect: the codes `content_filter` and
  `content_policy_violation`, with any status, are `ContentBlocked`; status 404
  with the code `DeploymentNotFound` is `ModelNotFound`; the code
  `context_length_exceeded`, with any status or none, is `ContextTooLong`
  without a limit; on the Responses route only, the code `no_capacity` in a
  stream error (no status) is `Unavailable`, with no delay (a stream error
  carries none).
- The request id is the value of the header `apim-request-id` when it is valid
  text and not empty, else the request id of the dialect.
- Re-exports of `ChatCompletionsOptions`, `ReasoningTable`, `ReasoningRule`,
  `ReasoningEffort`, `MaxTokensField`, `ToolOnlyContent`, `Map` and `Value` of
  the Chat Completions dialect; of `Options` (as `ResponsesOptions`),
  `OptionsError` (as `ResponsesOptionsError`), `ReasoningParameter`,
  `ReasoningSummary`, `ServiceTier` and `PromptCacheMode` of the Responses
  dialect; and of
  `Accepted`, `Capabilities`, `CapabilitiesError`, `CapabilitiesSpec` and
  `IdSource` of `br-llm-clients-core`.
- The example `live_check`, a developer tool that CI does not run, makes five
  checks on each route against a real resource: a plain answer, streaming text
  deltas, a weather tool call answered with a fake result (it passes when the
  tool ran and the final answer is not empty), the token counts of
  the usage, and a call to a deployment that does not exist, which must give
  `ModelNotFound` (it prints what came back). It reads only the environment
  variables `AZURE_OPENAI_ENDPOINT`, `AZURE_OPENAI_API_KEY`,
  `AZURE_OPENAI_API_VERSION` (`v1`, or a dated value) and
  `AZURE_OPENAI_CHAT_DEPLOYMENT`, all required, and
  `AZURE_OPENAI_RESPONSES_DEPLOYMENT`, optional: when it is not set, the
  Responses route is skipped and the example says so. It never prints the key.

### Known gaps

- The library has no test of its own. The `live_check` example passed on
  2026-11-02 against a Sweden Central resource on its `openai.azure.com` host,
  on both routes, in the v1 form and in the dated form `2025-04-01-preview`.
  That resource is a Foundry resource: a classic Azure OpenAI resource was not
  tried.
- The paths, headers and error codes come from the documentation of Microsoft,
  read on 2026-10-29. The live check observed the paths, the `api-key` header,
  `apim-request-id` and the 404 `DeploymentNotFound`. The content filter
  refusal, `content_policy_violation`, `context_length_exceeded`, `no_capacity`
  and a 429 with `retry-after-ms` are not verified against the real service.
