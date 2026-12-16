# Changelog

All notable changes to `br-llm-clients-gcp-vertex` are documented here. The git tag
`br-llm-clients-gcp-vertex/v{version}` releases the crate; this crate is versioned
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

Opens the line 0.5 (Libraries registry: minor 0.5 of `br-llm-clients-gcp-vertex`): the provider's
own words in errors and refusals. The calls, the bodies and the headers are those of 0.4.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5 and `br-llm-clients-api-anthropic-messages` 0.6, pinned by the
  git tags `br-llm-clients-core/v0.7.0`, `br-llm-clients-common-call/v0.5.0` and
  `br-llm-clients-api-anthropic-messages/v0.6.0`. Code that builds or matches the cases of
  `ClientError` that gain a field in core 0.7 changes.
- The detail of a case that carries one, `ModelNotFound` included, is the `error.message` of an
  Anthropic body, as the dialect reads it; when there is none, the `error.message` of a Google
  body, as an object or wrapped in an array (`[{"error": {...}}]`).
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, with the
  reason of its `stop_details` as its detail.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- `VertexHooks` writes `error_message`. Tests through the call of the client for the Google 404,
  the detail of the generic table in both body shapes, an `error` event, and a refusal that holds
  text or a tool call.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-gcp-vertex`). It moves to
`br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4, `br-llm-clients-api-anthropic-messages`
0.5 and `br-llm-messages` 2.2. A request with no compaction, no ban on tool calls and no cache
section in the settings sends the same body as 0.3.1: the same members, in the same fixed order,
with the same values, and the same headers, when the cache is not required. When the cache is
required, the body also carries the block markers of the dialect 0.5: one that closes the tools and
the system prompt, one before a closing user text.

### Added

- Cache options of the settings: `new` reads the section `PROVIDER_NAME` of
  `ClientSettings::cache_options()`. Its only member is `messages`, read as the cache options of the
  Messages API. When the section is there, it wins over the cache of the config (the environment
  variable and the chart default); an empty section gives the default of 5 minutes. With no
  section, the cache of the config is used. The sections of other providers are ignored.
- `VertexBuildError::InvalidCacheOptions { reason }`: `new` refuses a section that is not a JSON object,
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
- Example `live_cache_matrix` (live, billed, credentials from the environment only): prints the
  input, cache write and cache read tokens and the request id of each call for the text summary
  pair in several cache forms, a native compaction of a history that ends with an assistant reply
  and the calls after it, a tool loop of 3 steps and its control groups. How to run it is in the
  head of the file. Its group code is provider-neutral and shared, by path, with the same example
  of `br-llm-clients-anthropic`.
- `VertexClient` implements `Client::capabilities`: it gives the declaration of its model.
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
  order, `tools` and `system` first and `messages` last, so the global endpoint of Vertex AI
  reads the cache on the steps of a tool loop. The body holds the same members with the same
  values as in 0.3.0.

### Added

- The example `live_tool_loop`: one tool loop on Vertex AI with the cache required, which prints the
  cache tokens of each step and passes when every step after the first reads from the cache.

## 0.3.0

Opens the line 0.3 (Libraries registry: minor 0.3 of `br-llm-clients-gcp-vertex`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.2; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.2.

### Added

- `PROVIDER_NAME`, the text `gcp-vertex`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `VertexClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  `anthropic-messages` (the `DIALECT_NAME` of the api library), the base URL of the base of the config, or the default base of the location when the config gives none, and the location of the config as the region (`global`, `us`, `eu` or a region code). The requested model is the model id of the path segment `{model}:streamRawPredict`. Building it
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

- `CACHE_ENV`, the text `GCP_VERTEX_CACHE`: the name of the variable that holds the cache setting
  of the client. The library reads no environment variable: the runner reads it when it starts
  and gives its text to `VertexCache::parse`.
- `VertexCache`: the cache options of the client. `VertexCache::new` takes a `MessagesCacheOptions`.
  `VertexCache::parse` takes the text of the
  variable, or nothing. Nothing, an empty text and a blank text give the default, five minutes,
  the behaviour of the previous line. Any other text is a JSON object whose only member is
  `messages`, optional, parsed by `MessagesCacheOptions::from_json` of the dialect; for example
  `{"messages":{"ttl":"1h"}}`. An absent `messages` gives the default of the dialect.
  `messages` gives the `MessagesCacheOptions`. `Default` gives five minutes.
- `CacheTtl` and `MessagesCacheOptions` of the dialect are re-exported, the items of the
  signatures of the cache type.
- `VertexCacheError` (`#[non_exhaustive]`): `NotJson`, `NotAnObject`, `UnknownMember` with the
  member, and `InvalidMessages` with the member of the section `messages` that the dialect
  refused, when there is one. Its text names the variable and the member, and shows no value.
- `VertexConfig::with_cache` takes a `VertexCache`. A config built without it holds the default.
  The `Debug` of the config shows the cache options and still never a credential.
- `examples/live_check.rs` sends the same request of more than 4096 tokens twice with
  `CacheRequirement::Required` and a config built with `CacheTtl::OneHour`, after the usage check. It passes when the API
  accepts both calls, and prints the cache read of the second call without requiring it, because
  cache hits on Vertex are not reliable (see Known limits).
- The Helm library chart `br-llm-clients-gcp-vertex-chart` 0.1.0, in
  `charts/br-llm-clients-gcp-vertex-chart` of this repository. It depends on
  `br-llm-clients-api-anthropic-messages-chart` 0.1.0 under the alias `messages`, and its named
  template `br-llm-clients-gcp-vertex-chart.env` renders the container env entry
  `GCP_VERTEX_CACHE` with the text `{"messages": …}`, or nothing when no value is set.

### Changed

- The dialect gets the cache lifetime of the config beside its placements
  (`ModelPlacement::Omitted`, `VersionPlacement::Body("vertex-2023-10-16")`).
  `CacheRequirement::Required` asks for that lifetime: the top-level `cache_control` is
  `{"type":"ephemeral","ttl":"1h"}` for one hour. With the default, every request is the one of
  0.1.
- Depends on `br-llm-clients-api-anthropic-messages` 0.3.

### Known limits

- Cache hits are not reliable. On 2026-11-27, with front-agent 0.7.0 on `claude-opus-5-5` in
  the locations `eu` and `global`, 7 of 12 calls that should have read a prefix written by an
  earlier call read nothing, while the same runs on the Anthropic API and on Bedrock read it
  every time.
- The known limits of 0.1.0 still hold.

## 0.1.1

### Changed

- Pins `br-llm-clients-api-anthropic-messages` 0.2.1: every adaptive `thinking` is sent with
  `"display": "summarized"`, so the models whose default omits the thinking text answer with a
  summary of their thinking.

## 0.1.0

Built on `br-llm-clients-core` 0.5, `br-llm-clients-common-call` 0.2,
`br-llm-clients-api-anthropic-messages` 0.2, `br-llm-clients-common-auth` 0.1 and
`br-llm-clients-common-http` 0.2. Written from the documentation of Google Cloud and
Anthropic read on 2026-10-29. Checked against the real service on 2026-11-02 with
`examples/live_check.rs` in the location `eu`, with `claude-haiku-5-5` and
`claude-sonnet-5-5`: a plain answer, streaming, a tool call, usage, the
`request-id` header, and the Google error body of an unknown model (a 404 as a JSON
array, status `NOT_FOUND`). Still unverified: the Anthropic error body of the model,
the top-level `cache_control` on Vertex, and `retry-after` on a 429.

### Added

- `VertexClient`, a `Client` of `br-llm-clients-core` for Claude on Google Cloud
  Vertex AI: the Anthropic Messages API at `POST
  v1/projects/{project}/locations/{location}/publishers/anthropic/models/{model}:streamRawPredict`,
  streamed. The base is `https://aiplatform.googleapis.com/` for the location
  `global`, `https://aiplatform.{location}.rep.googleapis.com/` for `us` and `eu`,
  and `https://{location}-aiplatform.googleapis.com/` for any other location.
  `VertexClient::new` takes a `ClientSettings`, a `VertexConfig` and an
  `HttpClient`, does no I/O, checks the project, then the location, then builds the
  endpoint and the authorizer, and gives the first failure as a `VertexBuildError`.
  It refuses nothing about the model. It builds one `CallSpec`: the
  `AnthropicMessages` dialect with `ModelPlacement::Omitted` (no `model` in the
  body) and `VersionPlacement::Body("vertex-2023-10-16")` (the member
  `anthropic_version`, no `anthropic-version` header) inside a `Layered` with the
  private hooks of this library. The headers are `content-type`, `accept` and
  `authorization`; no `anthropic-beta` and no `x-goog-user-project`. The call runs
  `run` of common-call and returns its outcome unchanged, with no retry. It is
  `Send`, `Sync` and `Clone`, and its `Debug` shows the model, the project, the
  location and whether a base override is set, never a credential.
- `VertexConfig`: the project, the location, the credential, `with_base` (replaces
  the host, for a Private Service Connect endpoint or a gateway; the route from
  `v1` to `{model}:streamRawPredict` is added to it; a base that is not `https` is
  refused with `InvalidEndpoint`, because the bearer token has the
  `cloud-platform` scope) and `with_id_source`. Building it cannot fail. Its
  `Debug` shows no credential.
- A project is a project id (6 to 30 bytes of lowercase ASCII letters, digits and
  hyphens, starting with a letter and not ending with a hyphen) or a project number
  (1 to 30 ASCII digits). A location is 1 to 32 bytes of lowercase ASCII letters,
  digits and hyphens, starts with a letter, does not end with a hyphen and holds no
  two hyphens in a row.
- `VertexCredential` (`#[non_exhaustive]`) with one case, `ServiceAccount`, which
  holds a `ServiceAccountKey`. Its `Debug` shows the case only.
- `ServiceAccountKey::from_json` reads the JSON text of a Google service account
  key that the caller gives; the library reads no file and no environment
  variable. It refuses with `InvalidCredential` a text that is not a JSON object, a
  `type` other than `service_account`, a `universe_domain` other than
  `googleapis.com`, a `client_email` or `private_key` that is missing, empty or not
  a text, a `private_key` that is not an RSA private key of 2048 to 8192 bits in
  PKCS#8 PEM (read with `rustls-pki-types`, loaded with `ring`), a
  `private_key_id` or `token_uri` that is not a text, and a `token_uri` that is not
  a valid `https` URL. A member set to JSON `null` counts as absent. With no
  `token_uri`, the token URI is `https://oauth2.googleapis.com/token`. The key pair
  is loaded once, so a bad key is refused here and not at the first call. Its
  `Debug` shows the client email and the private key id only.
- The access token comes from the JWT bearer grant (RFC 7523): a JWT signed RS256
  with `ring` at the system time, header `alg`, `typ` and `kid` (the private key
  id; no `kid` when the id is absent or empty), claims `iss` (the client email),
  `scope` (`https://www.googleapis.com/auth/cloud-platform`), `aud` (the token
  URI), `iat` and `exp` (`iat` plus 3600 seconds), posted with
  `TokenForm::jwt_bearer` by the `FormTokenClient` of common-auth to the token URI
  through the same `HttpClient` as the calls. The `expires_in` of the answer sets
  the life of the token in one `TokenCache`; `TokenAuthorizer::bearer` sends it as
  `Authorization: Bearer`. A system clock before 1970 or a signing failure is
  `AuthorizerError::Unavailable`, with a fixed text, and nothing is sent. The
  private key is in the secrets of the `CallSpec`; every assertion and every
  access token is recorded in its `SecretLog` (the assertion before it is posted,
  the token by the observer of the authorizer), so every text of `run` is cleaned
  of them.
- The error code of a refusal is the one of the dialect (`error.type` of an
  Anthropic body) and, when there is none, `error.status` of a Google body
  (`{"error":{"code","message","status"}}`, or a JSON array whose first element
  has that shape, as `streamRawPredict` answers), such as `RESOURCE_EXHAUSTED`,
  when it is 1 to 64 bytes of uppercase ASCII letters and `_`. A 404 whose code is the
  Google status `NOT_FOUND` is `ModelNotFound`; an Anthropic body is left to the
  dialect. Every other hook keeps the behaviour of the dialect and of common-call.
- The declared capabilities: `claude-fable-5-1`, `claude-opus-5-5` and
  `claude-sonnet-5-5` accept `Low` to `Max`, `claude-haiku-5-5` accepts `Off` to
  `Max`, each with 128000 output tokens and no structured output with tools; any
  other id declares everything. Caching is declared allowed (the top-level
  `cache_control` on Vertex is not verified).
- `Endpoint` and `HttpClient` of common-http, the items of the public signatures,
  are re-exported. No error of common-http, common-auth or core crosses
  `VertexBuildError`, `ServiceAccountKey::from_json` or `VertexClient::new`.
- `examples/live_check.rs`, run by hand against the real service: a plain answer,
  streaming, a tool call, usage, and the unknown model id `claude-does-not-exist`,
  which passes only with `ModelNotFound` or `ModelNotAccessible` and prints the
  variant otherwise. It reads `VERTEX_AI_PROJECT_ID`, `VERTEX_AI_LOCATION`,
  `VERTEX_AI_MODEL` and `VERTEX_AI_CREDENTIALS_FILE` (the path of the key file,
  which the example reads) from the environment only, stops before any call when
  one is missing or empty, and never prints a credential.

### Known limits

- A legacy domain-scoped project id (`example.com:proj`) is refused; use the
  project number.
- A location typo is not caught when the client is built; each call then fails
  as a transport error.
- Each `VertexClient` keeps its own token cache: one token fetch per client per
  hour.
- A token is not dropped early when Vertex answers 401; it is used until it
  ends.
- The system clock is used as is for the `iat` of the token assertion.
- Google also answers 404 `NOT_FOUND` for a wrong project or location, or a wrong
  path behind a base override; these too become `ModelNotFound`.
