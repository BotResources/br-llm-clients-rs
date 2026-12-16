# Changelog

All notable changes to `br-llm-clients-aws-bedrock` are documented here. The git tag
`br-llm-clients-aws-bedrock/v{version}` releases the crate; this crate is versioned
separately from the other crates of the repository. Format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow semver.
Release headings are plain `## X.Y.Z` — the release pipeline greps that exact
form to decide whether a version ships.

## Unreleased

## 0.6.1

Patch of the line 0.6. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-llm-clients-common-call` 0.5.1 and `br-llm-clients-api-anthropic-messages` 0.6.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.6.0

Opens the line 0.6 (Libraries registry: minor 0.6 of `br-llm-clients-aws-bedrock`): the provider's
own words in errors and refusals. The calls, the bodies and the headers are those of 0.5.0.

### Changed

- Breaking, the dependencies. The crate moves to `br-llm-clients-core` 0.7,
  `br-llm-clients-common-call` 0.5 and `br-llm-clients-api-anthropic-messages` 0.6, pinned by the
  git tags `br-llm-clients-core/v0.7.0`, `br-llm-clients-common-call/v0.5.0` and
  `br-llm-clients-api-anthropic-messages/v0.6.0`. Code that builds or matches the cases of
  `ClientError` that gain a field in core 0.7 changes.
- Breaking, the header `x-amzn-ErrorType` names the Bedrock exception (`Name` or
  `Name:namespace`). The text before the first `:`, trimmed, is the code of a `ProviderRejected`
  or a `ProviderFailed` whose body gives no code; a code of the body wins, and a blank name gives
  no code. The header never chooses the case: 402 stays `QuotaExceeded` and 413 `LimitExceeded`.
  A 424 `ModelErrorException` and a 408 `ModelTimeoutException` are `ProviderRejected` with that
  code, the body as received, and are not retried.
- The detail of a case that carries one is the `error.message` of an Anthropic error body; when
  the dialect reads none, the member `message` of a JSON object body when it is a string, and
  else its member `Message`.
- Breaking, a reply that ends with `refusal` is `ContentBlocked` whatever it holds, with the
  reason of its `stop_details` as its detail.
- The example `live_check` matches the new shapes of `ClientError`.

### Added

- `BedrockHooks` writes `error_code_of` and `error_message`. Tests through the client for the
  code of the header, the detail of the Bedrock bodies, and a refusal that holds text or a tool
  call.

## 0.5.0

Opens the line 0.5 (Libraries registry: minor 0.5 of `br-llm-clients-aws-bedrock`). It moves to
`br-llm-clients-core` 0.6, `br-llm-clients-common-call` 0.4, `br-llm-clients-api-anthropic-messages`
0.5 and `br-llm-messages` 2.2. A request with no compaction, no ban on tool calls and no cache
section in the settings sends the same body as 0.4.1: the same members, in the same fixed order,
with the same values, and the same headers, when the cache is not required. When the cache is
required, the body also carries the block markers of the dialect 0.5: one that closes the tools and
the system prompt, one before a closing user text.

### Added

- Example `live_cache_matrix` (live, billed, credential from the environment only): the cache
  matrix of `br-llm-clients-gcp-vertex` (same groups, same columns) on Bedrock. It includes the
  group code of that example by path; only its setup is of this crate. The groups with a reshaped
  body need the Bedrock API key. How to run it is in the head of the file.
- Cache options of the settings: `new` reads the section `PROVIDER_NAME` of
  `ClientSettings::cache_options()`. Its only member is `messages`, read as the cache options of the
  Messages API. When the section is there, it wins over the cache of the config (the environment
  variable and the chart default); an empty section gives the default of 5 minutes. With no
  section, the cache of the config is used. The sections of other providers are ignored.
- `BedrockBuildError::InvalidCacheOptions { reason }`: `new` refuses a section that is not a JSON object,
  that holds a member other than `messages`, or whose `messages` is refused. The reason names the
  section and the member, never the value. The refusal does not depend on the cache requirement.
- Compaction per model: `claude-fable-5-1`, `claude-opus-5-5`, `claude-sonnet-5-5`, `claude-haiku-5-5`, `claude-opus-4-8` and `claude-opus-4-7` (with or without a profile prefix); `claude-haiku-4-5-20251001-v1:0` declares no compaction declare `compaction`. A model id the table does not hold declares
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
- `BedrockClient` implements `Client::capabilities`: it gives the declaration of its model.
- The `CallSpec` carries `PROVIDER_NAME` (`with_provider`), so every call report names this
  provider, on success and on failure.
- With SigV4 credentials, the `anthropic-beta` header is one of the signed headers (checked on the wire with a local test server).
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

## 0.4.1

### Changed

- Pins `br-llm-clients-api-anthropic-messages` 0.4.1: the members of the body come in a fixed
  order, `tools` and `system` first and `messages` last. The body holds the same members with
  the same values as in 0.4.0.

## 0.4.0

Opens the line 0.4 (Libraries registry: minor 0.4 of `br-llm-clients-aws-bedrock`). The calls, the
bodies, the headers, the errors and the capabilities are those of 0.3; with the new items
unused, a call sends the same request and gives the same outcome as on the line 0.3.

### Added

- `PROVIDER_NAME`, the text `aws-bedrock`, at the root of the crate. It names this library in the
  `CallEndpoint` of every client.
- `BedrockClient` implements `ObservedClient` of `br-llm-clients-common-call` 0.3. `endpoint` gives
  the `CallEndpoint` that `new` builds once: the provider `PROVIDER_NAME`, the dialect
  `anthropic-messages` (the `DIALECT_NAME` of the api library), the base URL of the base of the config, or the default base `https://bedrock-runtime.{region}.amazonaws.com/` of the region when the config gives none, and the region of the config. The requested model is the model id the body sends, such as the inference profile `eu.anthropic.claude-haiku-5-5`, while the model that answered, in the report, can be `claude-haiku-5-5`. Building it
  adds no failure to `new`. `call_observed` runs `run_observed` on the `CallSpec` of the client
  with the cell of the caller and returns the outcome unchanged. `call` and the `Debug` of a
  client are unchanged.
- The requested model of a call is the model of the settings, the model id that the request
  sends unchanged.

### Changed

- The crate builds on `br-llm-clients-common-call` 0.3 and `br-llm-clients-api-anthropic-messages` 0.4.
- The live check makes each call that gets an answer with `call_observed`, and prints the
  `CallEndpoint` of the client and the raw usage that the cell holds after the call.

## 0.3.0

Opens the line 0.3: an operator can choose the lifetime of the prompt cache, five minutes (the
default, the behaviour of 0.2) or one hour. Built on `br-llm-clients-api-anthropic-messages` 0.3.

### Added

- `CACHE_ENV`, the text `AWS_BEDROCK_CACHE`: the name of the variable that holds the cache setting
  of the client. The library reads no environment variable: the runner reads it when it starts
  and gives its text to `BedrockCache::parse`.
- `BedrockCache`: the cache options of the client. `BedrockCache::new` takes a `MessagesCacheOptions`.
  `BedrockCache::parse` takes the text of the
  variable, or nothing. Nothing, an empty text and a blank text give the default, five minutes,
  the behaviour of the previous line. Any other text is a JSON object whose only member is
  `messages`, optional, parsed by `MessagesCacheOptions::from_json` of the dialect; for example
  `{"messages":{"ttl":"1h"}}`. An absent `messages` gives the default of the dialect.
  `messages` gives the `MessagesCacheOptions`. `Default` gives five minutes.
- `CacheTtl` and `MessagesCacheOptions` of the dialect are re-exported, the items of the
  signatures of the cache type.
- `BedrockCacheError` (`#[non_exhaustive]`): `NotJson`, `NotAnObject`, `UnknownMember` with the
  member, and `InvalidMessages` with the member of the section `messages` that the dialect
  refused, when there is one. Its text names the variable and the member, and shows no value.
- `BedrockConfig::with_cache` takes a `BedrockCache`. A config built without it holds the default.
  The `Debug` of the config shows the cache options.
- `examples/live_check.rs` runs a seventh check, the cache read with the lifetime of one hour:
  the same request of more than 4096 tokens is sent twice with `CacheRequirement::Required` and
  a config built with `CacheTtl::OneHour`. It passes when the API accepts both
  calls and the second reads the cache. For a model whose Cache is no, it passes when the call is
  refused before sending with `CacheNotSupported`, as the cache read of 0.2 does.
- The Helm library chart `br-llm-clients-aws-bedrock-chart` 0.1.0, in
  `charts/br-llm-clients-aws-bedrock-chart` of this repository. It depends on
  `br-llm-clients-api-anthropic-messages-chart` 0.1.0 under the alias `messages`, and its named
  template `br-llm-clients-aws-bedrock-chart.env` renders the container env entry
  `AWS_BEDROCK_CACHE` with the text `{"messages": …}`, or nothing when no value is set.

### Changed

- The dialect is `AnthropicMessages::with_options` with the default placements (the model in
  the body, the version in the header) and the cache lifetime of the config. With Cache yes,
  `CacheRequirement::Required` makes Bedrock cache the prompt for that lifetime, five minutes or
  one hour: the top-level `cache_control` is `{"type":"ephemeral","ttl":"1h"}` for one hour.
  With the default, every request is the one of 0.2. With Cache no, `Required` is still refused
  before sending with `CacheNotSupported`, whatever the lifetime.
- Depends on `br-llm-clients-api-anthropic-messages` 0.3 and on `serde_json` 1, which was a
  dev-dependency.
- A cache of one hour is no longer outside the scope of the library. Explicit cache breakpoints
  still are.

## 0.2.0

Opens the line 0.2. The public API is unchanged; the declared capabilities of the models
change, so a request that 0.1 accepted may be refused before sending, and the reverse.

### Changed

- The declared capabilities are one explicit table, looked up by the base name of the
  model id (one inference profile prefix and one `anthropic.` removed), with a row for each
  of the seven models that `/anthropic/v1/messages` serves:

  | Base name | Accepted levels | Largest output tokens | Cache |
  | --- | --- | --- | --- |
  | `claude-fable-5-1` | `Low` to `Max` | 128000 | no |
  | `claude-opus-5-5` | `Low` to `Max` | 128000 | yes |
  | `claude-sonnet-5-5` | `Low` to `Max` | 128000 | yes |
  | `claude-haiku-5-5` | `Off` to `Max` | 128000 | yes |
  | `claude-opus-4-8` | `Off` to `Max` | 128000 | yes |
  | `claude-opus-4-7` | `Off` to `Max` | 128000 | yes |
  | `claude-haiku-4-5-20251001-v1:0` | `Off` only | 64000 | yes |

  No row accepts structured output with tools, because the dialect refuses that pair.
  `claude-opus-4-8`, `claude-opus-4-7` and `claude-haiku-4-5-20251001-v1:0` were declared
  with everything in 0.1; they now refuse a reasoning level, a largest output and
  structured output with tools that they do not accept, before sending.
- With Cache yes, `CacheRequirement::Required` is accepted, and the dialect sends the
  top-level `cache_control`, so Bedrock caches the prompt for 5 minutes up to its last
  block that can be cached. With Cache no, and for any id outside the table, it is still
  refused before sending with `CacheNotSupported`.

### Added

- `examples/live_check.rs` runs a sixth check, the cache read: the same request of more
  than 4096 tokens is sent twice with `CacheRequirement::Required`, and the check passes
  when the second call reports a cache read above zero. For a model whose Cache is no, it
  passes when the call is refused before sending with `CacheNotSupported`.

## 0.1.2

### Changed

- Pins `br-llm-clients-api-anthropic-messages` 0.2.1: every adaptive `thinking` is sent with
  `"display": "summarized"`, so the models whose default omits the thinking text answer with a
  summary of their thinking.

## 0.1.1

### Changed

- `aws-sigv4` moves from `~1.3` to `~1.6.2` and `aws-credential-types` from `~1.2`
  to `~1.3.1`. `aws-smithy-http` 0.64.2 and `aws-smithy-types` 1.9 under them no
  longer depend on `pin-utils`, which RUSTSEC-2026-0441 flags as unmaintained, so
  the advisory leaves the dependency tree of this crate. The signed headers are
  unchanged: the same request, credentials and time give the same `authorization`,
  `x-amz-date` and `x-amz-security-token` on 1.3.8 and 1.6.4.
- The minimum supported Rust version of this crate rises from 1.89 to 1.94.1, the
  one of `aws-sigv4` 1.6. The other crates of the repository stay on 1.89.

## 0.1.0

Built on `br-llm-clients-core` 0.5, `br-llm-clients-common-call` 0.2,
`br-llm-clients-api-anthropic-messages` 0.2 and `br-llm-clients-common-http` 0.2.
Written from the documentation of AWS and Anthropic read on 2026-10-29; not verified
against the real service.

### Added

- `BedrockClient`, a `Client` of `br-llm-clients-core` for Claude on Amazon Bedrock:
  the Anthropic Messages API at `POST /anthropic/v1/messages` of the host
  `bedrock-runtime.{region}.amazonaws.com`, streamed. `BedrockClient::new` takes a
  `ClientSettings`, a `BedrockConfig` and an `HttpClient`, does no I/O, checks the
  region, then the credential, then builds the base, the endpoint and the
  authorizer, and gives the first failure as a `BedrockBuildError`. It builds one
  `CallSpec`: the `AnthropicMessages` dialect with its default options inside a
  `Layered` with the private hooks of this library. The call runs `run` of
  common-call and returns its outcome unchanged, with no retry. It is `Send`,
  `Sync` and `Clone`, and its `Debug` shows the model, the region and whether a
  base override is set, never a credential.
- `BedrockConfig`: the region, the credential, `with_base` (replaces the host, for
  a VPC endpoint or a gateway; the route `anthropic`, `v1`, `messages` is added to
  it) and `with_id_source`. Building it cannot fail. Its `Debug` shows no
  credential.
- `BedrockCredential` (`#[non_exhaustive]`): `ApiKey`, a Bedrock API key sent in
  `x-api-key` by the `ApiKeyAuthorizer` of common-http and listed in the secrets
  of the `CallSpec`; `Sigv4`, a `CredentialSource` asked once per request, whose
  request is signed with AWS Signature Version 4 (the `aws-sigv4` crate, service
  name `bedrock`, the region of the config, the system time). The signature adds
  `authorization`, `x-amz-date` and, with a session token, `x-amz-security-token`,
  as `Secret` values; the secret access key and the session token are recorded in
  the `SecretLog` of the `CallSpec`, so every text of `run` is cleaned of them.
  The signer runs with no tracing dispatcher, so its trace events, which hold the
  canonical request and so the session token, are dropped. A binary must not
  enable the `tracing` feature `log-always`: with it, `aws-sigv4` sends that trace
  event to the `log` crate as well, and this crate cannot stop it. Every signing
  failure is `AuthorizerError::Unavailable`, which is not retried; no failure of
  the signer is a `FetchFailed`. The `Debug` shows the case only.
- `AwsCredentials` (an access key id, a secret access key and an optional session
  token; `AwsCredentials::new` refuses an access key id that is empty or not
  visible ASCII with `InvalidCredential`, and the signer checks it again; the
  `Debug` shows no value, not even the access key id),
  `CredentialSource` (a `Send + Sync` trait whose async `credentials` gives
  `AwsCredentials` or an `AuthorizerError`; a failure stops the request before it
  is sent) and `StaticCredentials`. `AuthorizerError`, `BoxFuture`, `Endpoint`,
  `HttpClient` and `Secret` of common-http, the items of its public signatures,
  are re-exported.
- `BedrockBuildError` (`InvalidRegion`, `InvalidCredential`, `InvalidEndpoint`,
  `#[non_exhaustive]`, each with a text `reason` that never holds a credential).
- The request id of a report is the one of the dialect and, when there is none,
  the value of `x-amzn-requestid`.
- The declared capabilities, looked up by the base name of the model id (one
  inference profile prefix and `anthropic.` removed): `claude-fable-5-1`,
  `claude-opus-5-5` and `claude-sonnet-5-5` accept `Low` to `Max`,
  `claude-haiku-5-5` accepts `Off` to `Max`, each with 128000 output tokens and no
  structured output with tools; any other id declares everything. Caching is false
  for every id, so `CacheRequirement::Required` is refused before sending with
  `CacheNotSupported`.
- `examples/live_check.rs`, run by hand against the real service: a plain answer,
  streaming, a tool call, usage, and an unknown model id, which passes only with
  `ModelNotFound`, `ModelNotAccessible` or `ProviderRejected`. With both a Bedrock
  API key and an access key pair set, it runs the five checks once per path,
  labelled `sigv4` and `api-key`. It reads `AWS_REGION`
  (required), `BEDROCK_MODEL` (default
  `eu.anthropic.claude-haiku-4-5-20251001-v1:0`), `AWS_BEARER_TOKEN_BEDROCK` or
  `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_SESSION_TOKEN`, and
  `BEDROCK_ENDPOINT` from the environment only, and never prints a credential.
