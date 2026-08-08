# NativeInfer Service Foundation Design

## Outcome

Create a portable, executable NativeInfer foundation that proves the process and
contract boundaries before any inference backend is integrated. The deliverable is a
small Rust workspace with validated immutable manifest facts, deterministic execution
planning facts, and a launcher-safe local service that exposes readiness and health.

This foundation is useful on its own as a conformance target for backend spikes. It
does not pretend to transcribe audio, download packages, or expose empty inference
routes.

## Product Boundary

[ADR 0001](../../adr/0001-standalone-service-boundary.md) is binding:

- OpenLess launches NativeInfer and owns its client adapter.
- NativeInfer runs as a standalone child service.
- First public surfaces are the CLI, startup JSON event, and loopback HTTP API.
- Internal Rust crates are not a supported embeddable SDK.
- Non-loopback listeners are rejected.

## Foundation Scope

### Included

- root Cargo workspace using Rust 1.96.0 and edition 2024;
- `nativeinfer-core`, containing backend-neutral manifest and planning facts;
- `nativeinfer-service`, producing the `nativeinfer` binary;
- model/runtime manifest parsing and boundary validation;
- stable error-code strings for contract failures;
- a deterministic pure planner over supplied inventory and candidates;
- `nativeinfer serve`, `nativeinfer doctor --format json`, readiness JSON, and
  `GET /nativeinfer/v1/health`;
- portable unit/integration tests and macOS/Windows/Linux CI.

### Excluded

- MLX, OminiX, ONNX Runtime, WinML, sherpa-onnx, and llama.cpp dependencies;
- model downloads, package installation, persistence, signing, or update logic;
- hardware probing beyond reporting compile-target facts in `doctor`;
- `/v1/models` and `/v1/audio/transcriptions` before real lifecycle behavior exists;
- remote binding, authentication, daemon installation, or an HTTP shutdown route;
- a stable public Rust embedding API.

## File and Crate Structure

```text
Cargo.toml
Cargo.lock
rust-toolchain.toml
.github/workflows/ci.yml
crates/
  nativeinfer-core/
    Cargo.toml
    src/lib.rs
    src/manifest.rs
    src/planner.rs
    tests/manifest_contract.rs
    tests/planner_contract.rs
    tests/fixtures/manifests/*.json
  nativeinfer-service/
    Cargo.toml
    src/lib.rs
    src/cli.rs
    src/http.rs
    src/server.rs
    src/main.rs
    tests/process_contract.rs
```

Only two crates are justified now. `nativeinfer-core` has no async runtime, HTTP, OS
SDK, or backend dependency. `nativeinfer-service` is the composition root and inbound
adapter. Registry, package, hardware, supervisor, and backend crates are introduced
only after spikes demonstrate a dependency or failure boundary.

## Manifest Contract

The foundation uses JSON schema version `1` with strongly typed model and runtime
documents. Both carry immutable upstream revisions, non-empty license identifiers,
and one or more artifacts. An artifact has a portable relative path, non-zero byte
size, and lowercase 64-character SHA-256 digest.

An immutable revision is a lowercase hexadecimal identifier of 40 or 64 characters.
Branches such as `main`, mutable tags, empty values, absolute artifact paths, parent
traversal, backslashes, duplicate paths, empty platform lists, and the reserved
case-insensitive license placeholder `unknown` are rejected at the boundary.
Artifact paths use a portable Foundation package-path subset: every `/`-delimited
segment is ASCII-only and retains the existing relative-path, control-character,
portable-filename, Windows device-name, and trailing-dot-or-ASCII-space restrictions;
leading ASCII space is also rejected. Artifact duplicate identity is the complete valid
path under ASCII case folding, so path and directory-segment case aliases are duplicates;
the duplicate error retains the second declared raw path. This subset does not define a
path-length policy or Unicode normalization behavior.
Foundation treats every other non-empty license value as an opaque identifier. SPDX,
`LicenseRef-*`, model-card, and redistribution-policy validation belongs to the later
trust/policy gate; Foundation must not invent an unapproved license allowlist.

Validation errors expose stable codes such as:

- `manifest.invalid_json`
- `manifest.unsupported_schema`
- `manifest.missing_field`
- `manifest.invalid_license`
- `manifest.invalid_revision`
- `manifest.invalid_sha256`
- `manifest.invalid_size`
- `manifest.unsafe_path`
- `manifest.duplicate_path`
- `manifest.empty_platforms`

Foundation tests lock the current redacted human messages; callers branch only on
codes, so a future wording change does not alter machine behavior.

## Planner Contract

The first planner is intentionally a pure ranking function. It consumes already
discovered facts:

- hardware inventory: OS, architecture, usable memory;
- a request: requested model ID plus exact or smaller-model-allowed selection;
- candidates: immutable model/runtime/backend/device/platform variants with required
  memory, an explicit `requested` or `smaller` model relation established by the
  resolver, and a resolver-provided preference rank.

It filters incompatible platform and memory candidates, enforces exact-model
semantics, sorts deterministically, and returns a primary plus fallbacks. A CPU
candidate remains visible when compatible. A model substitution must be labeled
`smaller` by the resolver and can appear only when the request explicitly allows it.
An empty result returns
`planner.no_compatible_plan` with available memory facts.

This function does not probe hardware or invent memory estimates. Backend spikes and
future resolver work will supply those facts.

## Process and API Contract

Default startup:

```text
nativeinfer serve --bind 127.0.0.1:0 --data-dir <absolute-or-client-owned-path>
```

Once bound, stdout receives exactly one line:

```json
{"event":"nativeinfer.ready","protocol_version":"1","base_url":"http://127.0.0.1:43127"}
```

All logs and structured startup errors go to stderr. The readiness line is not a log.
The service creates the data directory if its parent policy permits it, but Foundation
does not write model/runtime state.

Health:

```http
GET /nativeinfer/v1/health
```

```json
{"api_version":"v1-preview","service_version":"0.1.0","status":"ready"}
```

Unknown response fields must be ignored. `status` is an enum whose Foundation value
is `ready`. The process exits non-zero for invalid arguments, non-loopback binding,
data-directory creation failure, or listener failure.

Process failures use a single JSON envelope with `code` and a fixed public `message`.
The envelope never includes a requested path, bind address, operating-system error,
argument value, environment value, or error source. Foundation defines:

| Code | Public message |
|---|---|
| `config.invalid_arguments` | `command-line arguments are invalid` |
| `config.non_loopback_bind` | `listener address must be loopback` |
| `service.data_dir_unavailable` | `data directory is unavailable` |
| `service.bind_failed` | `loopback listener could not be started` |
| `service.readiness_write_failed` | `readiness event could not be written` |
| `service.diagnostic_write_failed` | `diagnostic output could not be written` |
| `service.runtime_failed` | `service runtime stopped unexpectedly` |

Underlying I/O sources are retained only for in-process diagnostics and are never
serialized or used as the public display text.

`nativeinfer doctor --format json` is read-only and returns the service version,
compile-target OS, and compile-target architecture. It establishes the diagnostic
shape without claiming accelerator discovery.

## Security and Privacy

- No network listener other than IPv4/IPv6 loopback is accepted.
- No credentials, prompts, audio paths, environment variables, or model content are
  included in readiness, health, doctor output, or default errors.
- Manifest paths are validated with platform-independent rules before filesystem use.
- Foundation performs no archive extraction or remote download.
- Crates remain `publish = false`: [ADR 0006](../../adr/0006-license-contribution-policy.md)
  selects Apache-2.0/DCO 1.1/no CLA but is inactive pending factual rights confirmation
  and operational activation; selection does not authorize publication.
- External validation receives only a freshly generated, secret-scanned, read-only
  project snapshot after internal integrated acceptance.

## Verification

Every behavior is introduced through an observed failing test. The portable gate is:

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
```

The process contract test starts the real binary on an ephemeral loopback port,
parses readiness, requests health, and terminates the child. A separate negative test
proves `0.0.0.0` binding is rejected. CI runs the gate on macOS, Windows, and Linux.

## Acceptance

Foundation passes only when:

1. manifest contract fixtures and negative cases pass with stable codes;
2. Apple Silicon facts rank an MLX candidate with an explicit CPU fallback, while
   exact-model requests exclude substitutions;
3. the real binary satisfies startup/readiness/health/termination on loopback;
4. non-loopback binding fails closed;
5. all workspace commands pass locally and on the three-OS CI matrix;
6. independent Validator and Rust Reviewer reports are PASS; and
7. Main Agent finds no drift from ADR 0001 or the long-term phase boundary.
