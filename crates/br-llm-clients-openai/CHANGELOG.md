# Changelog

All notable changes to `br-llm-clients-openai` are documented here. The git tag
`br-llm-clients-openai/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.4.1

Patch of the line 0.4. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-llm-clients-common-call` 0.5.1 and `br-llm-clients-api-openai-responses` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-openai`): the provider's own
words in errors and refusals. The headers and the cases of the errors of a call are those of 0.3.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5 and `br-llm-clients-api-openai-responses` 0.5, pinned by the
  git tags `br-llm-clients-core/v0.7.0`, `br-llm-clients-common-call/v0.5.0` and
  `br-llm-clients-api-openai-responses/v0.5.0`. Code that builds or matches the cases of
  `ClientError` that gain a field in core 0.7 changes.
- Each case that carries a detail, from the two rows of this library or from the tables, has the
  `error.message` of the body or of the error in the stream as its detail, as the dialect reads
  it. The two rows write no detail of their own. The `Authentication` of a 401 has OpenAI's
  message as its detail, with the word that holds the masked key replaced by `[redacted]`.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, with the
  refusal text of the reply as its detail.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- Tests through the client for the 401 with a masked key, the detail of the rows of this library
  and of the generic table, a stream error, and a refusal that holds text or a tool call.

## 0.3.0

Opens the line 0.3. The headers, the errors of a call and the capabilities are those of 0.2, except that `capabilities` states no compaction.

### Changed

- Breaking, the prompt cache key and the cache mode move from the config to the settings: the client reads them from the `responses` member of its own section (`openai`) of the cache options of the settings, and sends them only when the `CacheRequirement` is `Required`. `OpenAiConfig` loses `with_prompt_cache_key` and `with_cache_mode`, and the crate no longer re-exports `PromptCacheMode`.
- The crate builds on `br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4 and `br-llm-clients-api-openai-responses` 0.4.

### Added

- `OpenAiBuildError::InvalidCacheOptions`: the section `openai` is not an object, holds a member other than `responses`, or holds a `responses` that the dialect refuses. It is refused when the client is built, whatever the `CacheRequirement`. Its reason names the member and holds no value.
- `capabilities` of `Client`: the capabilities of the profile with `compaction` false.
- The provider name `openai` is set on every `CallReport`, with `CallSpec::with_provider`.
- A request that forbids tool calls sends `tool_choice` `none` (the dialect parameter stays `Sent`). A live check of the cache read with it is not part of this release.

## 0.2.0

Opens the line 0.2 (Libraries registry: minor 0.2 of `br-llm-clients-openai`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.1; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.1.

### Added

- `PROVIDER_NAME`, the text `openai`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `OpenAiClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  `openai-responses` (the `DIALECT_NAME` of the api library), the base URL of the base of the config, or the default base `https://api.openai.com` when the config gives none, and no region: a regional host is a base. Building it
  adds no failure to `new`. `call_observed` runs `run_observed` on the `CallSpec` of the client
  with the cell of the caller and returns the outcome unchanged. `call` and the `Debug` of a
  client are unchanged.
- The requested model of a call is the model of the settings, the model id that the request
  sends unchanged.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 and `br-llm-clients-api-openai-responses` 0.3.
- The live check makes each call that gets an answer with `call_observed`, and prints the
  `CallEndpoint` of the client and the raw usage that the cell holds after the call.

## 0.1.0

Dated 2026-10-30. First release. The library is built on
`br-llm-clients-common-call` 0.2 (tag `br-llm-clients-common-call/v0.2.0`),
`br-llm-clients-api-openai-responses` 0.2 (tag
`br-llm-clients-api-openai-responses/v0.2.0`), `br-llm-clients-core` 0.5 (tag
`br-llm-clients-core/v0.5.0`) and `br-llm-clients-common-http` 0.2 (tag
`br-llm-clients-common-http/v0.2.0`), the pins of common-call 0.2.

### Added

- `OpenAiClient`, built by `new` from a `ClientSettings`, an `OpenAiConfig` and
  an `HttpClient`, implements `Client` for the first-party OpenAI API. Every
  call is a `POST` to `/v1/responses`, on `https://api.openai.com` by default or
  after the base of the config (the origin, with an optional path prefix,
  before `/v1`), through the dialect
  `br-llm-clients-api-openai-responses`, with `Authorization: Bearer <key>`.
  `call` is `run` of common-call, and its outcome is given unchanged; `settings`
  gives the settings. The client is `Send`, `Sync` and `Clone`. Its `Debug`
  shows the model and the endpoint without its query, and no key and no header
  value. `new` does no I/O, builds no `HttpClient`, sets no timeout, and the
  client keeps nothing between calls.
- `new` checks, in this order, the key, the organization, the project, the
  endpoint and the extra body, and gives the first refusal; nothing is built
  after it. No refusal of `new` depends on the settings or the model.
- The key is the only secret given to common-call: it is cut from every error
  text, and a request id that holds it is dropped. The prompt cache key is not a
  secret. No `SecretLog` is set.
- `OpenAiConfig`, with `Debug` and `Clone`, built by `new` from a `Secret` key
  and a `ModelProfile`; it cannot fail and has no default. Its builders check
  nothing: `with_base` (an `Endpoint`), `with_organization` and `with_project`
  (sent as the headers `OpenAI-Organization` and `OpenAI-Project`, only when
  set), `with_prompt_cache_key`, `with_service_tier`, `with_cache_mode`,
  `with_extra_body` (a JSON object whose members go to the top level of every
  body) and `with_id_source` (an `IdSource` for the block ids of the reply; the
  default of common-call otherwise). Its `Debug` shows the profile, the base,
  the tier, the cache mode and the names of the extra body members, and only
  whether the organization, the project, the prompt cache key and the id
  source are set; never the key, a header value, the cache key or a member
  value.
- `OpenAiBuildError`, `#[non_exhaustive]` with `Debug`, `Clone`, `PartialEq`,
  `Eq`, `Display` and `Error`, with the cases `InvalidCredential` (the key holds
  a character outside `!` to `~`), `InvalidOrganization` and `InvalidProject`
  (the value is empty or holds such a character), `InvalidEndpoint` (the
  default base cannot be built or the joined path is too long; the reason is
  the text of the HTTP library error, without its `invalid endpoint:` prefix)
  and `InvalidExtraBody` (the extra body holds a member the dialect reserves;
  the reason is the text of the dialect error, which names the member and never
  a value). Each case holds a text `reason`, which never holds the key, a
  header value or a member value.
- `ModelProfile` (with `Debug`, `Clone` and `PartialEq`; a `Capabilities`, a
  `ReasoningParameter` and a `ReasoningSummary`, read by `capabilities`,
  `reasoning_parameter` and `reasoning_summary`, and `with_summary` to change
  the summary) and the presets `gpt_6_astra` and `gpt_6_1_sol` (levels `Low` to
  `Max`), `gpt_6_1_terra`, `gpt_6_sol`, `gpt_6_luna` and `gpt_5_6_sol` (levels
  `Off` to `Max`), `gpt_5_5`, `gpt_5_4` and `gpt_5_4_mini` (levels `Off` to
  `Extra`), all with an output ceiling of 128000 tokens, caching and the
  reasoning parameter sent, and `gpt_4_1_mini` (level `Off` only, ceiling 32768,
  caching, reasoning parameter omitted). Every preset has the summary `None`.
- The dialect options come from the profile and the config: the reasoning
  parameter and the summary of the profile, the summary forced to `None` when
  the parameter is omitted, and the prompt cache key, the service tier, the
  cache mode and the extra body of the config, none of which is sent when it is
  not set.
- Every call checks the `Capabilities` of the profile against the settings and
  the request before the dialect encodes it, and gives the refusal of
  `br-llm-clients-core`; this library adds no refusal of its own.
- Two error rows before the table of the dialect: status 404 with the code
  `model_not_found` is `ModelNotFound`, and the code `context_length_exceeded`,
  with any status or none, is `ContextTooLong` without a limit.
- Re-exports of `ReasoningParameter`, `ReasoningSummary`, `ServiceTier`,
  `PromptCacheMode`, `Map` and `Value` of the dialect, and of `Accepted`,
  `Capabilities`, `CapabilitiesError`, `CapabilitiesSpec` and `IdSource` of
  `br-llm-clients-core`.
- The example `live_check`, a developer tool that CI does not run, makes eight
  checks against the real service: a plain answer, streaming text deltas, a
  weather tool call answered with a fake result, the token counts of the usage,
  a call to an unknown model that must give `ModelNotFound`, one picture whose
  quarters the model must name, two pictures between text blocks named in
  order, and a three-turn dialogue at a reasoning level with a detailed summary,
  whose thinking blocks are sent back in the history and whose last turn holds a
  picture. The pictures are small PNG images embedded in the example. It reads only
  the environment variables `OPENAI_API_KEY` (required), `OPENAI_BASE_URL`
  (optional; unset or empty uses the default host of the library) and
  `OPENAI_MODEL` (optional, default `gpt-5.4-mini`; an id with no preset is
  refused), and never prints the key or a header value. A base is the origin,
  with an optional path prefix, before `/v1`: its scheme is `https` or `http` in
  any letter case, `http` only for `localhost`, `127.0.0.1` or `[::1]`, and a
  base with a query or whose last path segment is `v1` is refused.

### Known gaps

- The library has no test of its own: the `live_check` example is compiled, and
  each of its eight checks passed against the real service with `gpt-5.4-mini`
  on 2026-10-29. No single run passed all eight: the service answered some calls
  with `insufficient_quota` while the credit of the account was settling.
