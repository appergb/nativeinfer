# NativeInfer Service Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a portable Rust foundation that validates immutable model/runtime facts, ranks execution candidates without silent model substitution, and runs a launcher-safe loopback service with readiness and health contracts.

**Architecture:** Keep backend-neutral data and pure planning in `nativeinfer-core`; keep CLI, process startup, and HTTP in the `nativeinfer-service` composition root. OpenLess launches the executable and adapts to its versioned protocol; Foundation does not link an inference engine or expose fake inference endpoints.

**Tech Stack:** Rust 1.96.0, edition 2024, Cargo resolver 3, serde 1.0.229, serde_json 1.0.151, thiserror 2.0.19, clap 4.6.6, axum 0.8.9, tokio 1.53.1, tracing 0.1.44, tracing-subscriber 0.3.23, tower 0.5.3, http-body-util 0.1.4, tempfile 3.27.0, GitHub Actions.

## Global Constraints

- ADR 0001 is binding: NativeInfer is a standalone child service; OpenLess owns process launch and client adaptation.
- Use Rust 1.96.0 with edition 2024 and Cargo resolver 3.
- Keep every crate `publish = false`: [ADR 0006](../../adr/0006-license-contribution-policy.md)
  selects Apache-2.0/DCO 1.1/no CLA but remains inactive pending factual rights
  confirmation and operational activation; selection does not authorize publishing.
- Add no inference backend, download, archive, or persistence dependency.
- Accept IPv4 `127.0.0.0/8` and IPv6 `::1` listeners only; reject every non-loopback address.
- Emit exactly one readiness JSON line to stdout after binding; write logs and errors only to stderr.
- Do not expose `/v1/models` or `/v1/audio/transcriptions` until a real ASR lifecycle exists.
- Do not use `unsafe`, `unwrap`, or `expect` in production code.
- Introduce each production behavior only after its focused test has been observed failing.
- Keep all public error codes and serialized field names exactly as specified here.
- Run every module through Developer implementation, independent Validator acceptance, and independent Rust review before Main acceptance.

## File Map

| Path | Responsibility |
|---|---|
| `Cargo.toml` | Two-member workspace and pinned shared dependency ranges. |
| `rust-toolchain.toml` | Exact toolchain plus rustfmt and clippy components. |
| `crates/nativeinfer-core/src/manifest.rs` | Validated manifest types, parsing, portable path and boundary rules. |
| `crates/nativeinfer-core/src/planner.rs` | Pure candidate filtering/ranking and fallback labeling. |
| `crates/nativeinfer-core/src/lib.rs` | Minimal public exports for contract modules. |
| `crates/nativeinfer-core/tests/manifest_contract.rs` | Positive and negative manifest tests. |
| `crates/nativeinfer-core/tests/planner_contract.rs` | Exact-model, CPU fallback, memory, platform, and ordering tests. |
| `crates/nativeinfer-service/src/cli.rs` | Clap contract and loopback validation. |
| `crates/nativeinfer-service/src/http.rs` | Router and health response only. |
| `crates/nativeinfer-service/src/server.rs` | Listener, readiness emission, and shutdown wiring. |
| `crates/nativeinfer-service/src/lib.rs` | Dispatch, doctor response, and service errors. |
| `crates/nativeinfer-service/src/main.rs` | Tokio entry point and exit mapping. |
| `crates/nativeinfer-service/tests/process_contract.rs` | Real child-process protocol tests. |
| `.github/workflows/ci.yml` | macOS, Windows, and Linux verification. |

---

### Task 1: Immutable Manifest Contracts

**Files:**
- Create: `Cargo.toml`
- Create: `rust-toolchain.toml`
- Create: `crates/nativeinfer-core/Cargo.toml`
- Create: `crates/nativeinfer-core/src/lib.rs`
- Create: `crates/nativeinfer-core/src/manifest.rs`
- Create: `crates/nativeinfer-core/tests/manifest_contract.rs`
- Create: `crates/nativeinfer-core/tests/fixtures/manifests/model-valid.json`
- Create: `crates/nativeinfer-core/tests/fixtures/manifests/runtime-valid.json`

**Interfaces:**
- Consumes: JSON bytes from reviewed manifest sources; no filesystem or network access.
- Produces: `parse_model_manifest(&[u8]) -> Result<ModelManifest, ManifestError>`, `parse_runtime_manifest(&[u8]) -> Result<RuntimeManifest, ManifestError>`, `ManifestError::code() -> &'static str`, and the value types below.

- [ ] **Step 1: Create workspace metadata and the failing manifest contract test**

Create the root workspace:

```toml
[workspace]
members = ["crates/nativeinfer-core", "crates/nativeinfer-service"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.96"

[workspace.dependencies]
axum = "0.8.9"
clap = { version = "4.6.6", features = ["derive"] }
http-body-util = "0.1.4"
serde = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.151"
tempfile = "3.27.0"
thiserror = "2.0.19"
tokio = { version = "1.53.1", features = ["fs", "macros", "net", "rt-multi-thread", "signal"] }
tower = { version = "0.5.3", features = ["util"] }
tracing = "0.1.44"
tracing-subscriber = { version = "0.3.23", features = ["env-filter", "fmt"] }
```

Create the toolchain file:

```toml
[toolchain]
channel = "1.96.0"
components = ["clippy", "rustfmt"]
profile = "minimal"
```

Create `nativeinfer-core/Cargo.toml`:

```toml
[package]
name = "nativeinfer-core"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish = false

[dependencies]
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
```

Because the workspace already names `nativeinfer-service`, create a manifest-only
service member in this step. Its package is `nativeinfer-service`, inherits workspace
version/edition/rust-version, has `publish = false`, and its `src/lib.rs` contains
only a crate-level description. Task 3 replaces it with service behavior.

Create `model-valid.json`:

```json
{
  "schema_version": 1,
  "model_id": "qwen3-asr-0.6b",
  "revision": "0123456789abcdef0123456789abcdef01234567",
  "license": "Apache-2.0",
  "artifacts": [{
    "path": "weights/model.safetensors",
    "size_bytes": 1024,
    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  }],
  "runtime_ids": ["mlx-qwen3-asr"]
}
```

Create `runtime-valid.json`:

```json
{
  "schema_version": 1,
  "runtime_id": "mlx-qwen3-asr",
  "revision": "89abcdef0123456789abcdef0123456789abcdef",
  "license": "MIT",
  "backend": "mlx",
  "artifacts": [{
    "path": "bin/nativeinfer-mlx",
    "size_bytes": 2048,
    "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
  }],
  "platforms": [{ "os": "macos", "arch": "aarch64" }]
}
```

Create `manifest_contract.rs` with imports from the absent module and these tests:

```rust
use nativeinfer_core::manifest::{
    parse_model_manifest, parse_runtime_manifest, Architecture, BackendKind,
    ManifestError, OperatingSystem,
};

#[test]
fn parses_reviewed_model_and_runtime_manifests() {
    let model = parse_model_manifest(include_bytes!("fixtures/manifests/model-valid.json"))
        .expect("reviewed model fixture must parse");
    let runtime = parse_runtime_manifest(include_bytes!("fixtures/manifests/runtime-valid.json"))
        .expect("reviewed runtime fixture must parse");

    assert_eq!(model.model_id(), "qwen3-asr-0.6b");
    assert_eq!(model.runtime_ids(), ["mlx-qwen3-asr"]);
    assert_eq!(runtime.backend(), BackendKind::Mlx);
    assert!(runtime.supports(OperatingSystem::Macos, Architecture::Aarch64));
}

#[test]
fn rejects_invalid_hash_with_stable_code() {
    let mut value: serde_json::Value = serde_json::from_slice(include_bytes!(
        "fixtures/manifests/model-valid.json"
    ))
    .expect("fixture is JSON");
    value["artifacts"][0]["sha256"] = serde_json::json!("ABC");
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_model_manifest(&bytes).expect_err("bad hash must fail");

    assert_eq!(error.code(), "manifest.invalid_sha256");
    assert!(matches!(error, ManifestError::InvalidSha256 { .. }));
}
```

- [ ] **Step 2: Run the focused test and record RED**

Run:

```sh
cargo test -p nativeinfer-core --test manifest_contract
```

Expected: FAIL because `nativeinfer_core::manifest` and its types do not exist. The
Module Implementation Report records the command and first relevant compiler error.

- [ ] **Step 3: Implement validated manifest types and stable errors**

Export only the contract module:

```rust
#![forbid(unsafe_code)]

pub mod manifest;
```

Implement these public types in `manifest.rs`; fields not accompanied by a `pub`
keyword stay private and are reachable only through read-only accessors:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingSystem { Macos, Windows, Linux }

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture { Aarch64, X86_64 }

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackendKind { Mlx, Onnx, Sherpa, LlamaCpp, Cpu }

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PlatformSelector { pub os: OperatingSystem, pub arch: Architecture }

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Artifact { path: String, size_bytes: u64, sha256: String }

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ModelManifest {
    schema_version: u32,
    model_id: String,
    revision: String,
    license: String,
    artifacts: Vec<Artifact>,
    runtime_ids: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct RuntimeManifest {
    schema_version: u32,
    runtime_id: String,
    revision: String,
    license: String,
    backend: BackendKind,
    artifacts: Vec<Artifact>,
    platforms: Vec<PlatformSelector>,
}
```

Use private raw deserialize structs with `#[serde(default)]` values, then validate
before constructing public structs. Provide read-only accessors for every private
field plus:

```rust
pub fn parse_model_manifest(input: &[u8]) -> Result<ModelManifest, ManifestError>;
pub fn parse_runtime_manifest(input: &[u8]) -> Result<RuntimeManifest, ManifestError>;

impl RuntimeManifest {
    pub fn supports(&self, os: OperatingSystem, arch: Architecture) -> bool {
        self.platforms.iter().any(|item| item.os == os && item.arch == arch)
    }
}
```

Implement this complete error/code contract. Stored values never appear in the fixed
`Display` text:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("manifest JSON is invalid")]
    InvalidJson { message: String },
    #[error("manifest schema version is unsupported")]
    UnsupportedSchema { actual: u32 },
    #[error("required manifest field is missing")]
    MissingField { field: &'static str },
    #[error("manifest license uses a reserved placeholder")]
    InvalidLicense { license: String },
    #[error("manifest revision is not an immutable identifier")]
    InvalidRevision { revision: String },
    #[error("artifact SHA-256 digest is invalid")]
    InvalidSha256 { path: String },
    #[error("artifact size must be greater than zero")]
    InvalidSize { path: String },
    #[error("artifact path is unsafe")]
    UnsafePath { path: String },
    #[error("artifact path is duplicated")]
    DuplicatePath { path: String },
    #[error("runtime manifest has no supported platforms")]
    EmptyPlatforms,
}

impl ManifestError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidJson { .. } => "manifest.invalid_json",
            Self::UnsupportedSchema { .. } => "manifest.unsupported_schema",
            Self::MissingField { .. } => "manifest.missing_field",
            Self::InvalidLicense { .. } => "manifest.invalid_license",
            Self::InvalidRevision { .. } => "manifest.invalid_revision",
            Self::InvalidSha256 { .. } => "manifest.invalid_sha256",
            Self::InvalidSize { .. } => "manifest.invalid_size",
            Self::UnsafePath { .. } => "manifest.unsafe_path",
            Self::DuplicatePath { .. } => "manifest.duplicate_path",
            Self::EmptyPlatforms => "manifest.empty_platforms",
        }
    }
}
```

Validate in deterministic order: JSON; schema equals `1`; non-empty identifiers,
license, and referenced ID lists; license not case-insensitive `unknown`; revision is
40 or 64 lowercase hexadecimal bytes; non-empty artifacts; portable paths; non-zero
size; 64 lowercase hexadecimal hash bytes; unique paths; non-empty runtime platforms.
A portable path is rejected if it is empty, begins with `/` or `\\`, contains `\\`
or `:`, or has an empty, `.`, or `..` segment after splitting on `/`.

- [ ] **Step 4: Run the focused test and verify GREEN**

Run `cargo test -p nativeinfer-core --test manifest_contract`.

Expected: both tests PASS.

- [ ] **Step 5: Add the complete negative matrix first, then make it pass**

Add table-driven mutations for invalid JSON, schema `2`, revision `main`, missing
license, license `unknown`, zero size, `../escape`, `C:/escape`, duplicate paths,
uppercase hash, and an empty runtime
platform array. Assert `manifest.missing_field` for missing license and
`manifest.invalid_license` for `unknown`; assert the remaining exact codes and fixed
`Display` messages shown in the enum. Also prove a non-empty opaque value such as
`LicenseRef-Model-Community` is accepted without an implicit allowlist. Run the
focused test once and observe a new failure, implement only the missing rules, then run:

```sh
cargo test -p nativeinfer-core --test manifest_contract
cargo fmt --all -- --check
cargo clippy -p nativeinfer-core --all-targets -- -D warnings
```

Expected: all commands PASS.

- [ ] **Step 6: Commit Task 1**

```sh
git add Cargo.toml Cargo.lock rust-toolchain.toml crates/nativeinfer-core crates/nativeinfer-service
git commit -m "feat(core): add immutable manifest contracts"
```

Independent module acceptance checks schema behavior, error stability, path safety,
and the absence of filesystem/network IO before Task 2 begins.

---

### Task 2: Deterministic Execution Planning Contract

**Files:**
- Modify: `crates/nativeinfer-core/src/lib.rs`
- Create: `crates/nativeinfer-core/src/planner.rs`
- Create: `crates/nativeinfer-core/tests/planner_contract.rs`

**Interfaces:**
- Consumes: `OperatingSystem`, `Architecture`, and `BackendKind` from Task 1 plus resolver-supplied candidate facts.
- Produces: `rank_candidates(&PlanRequest, &HardwareInventory, &[ExecutionCandidate]) -> Result<ExecutionPlan, PlanError>` and the planning values below.

- [ ] **Step 1: Write the failing Apple Silicon primary-plus-CPU-fallback test**

Create `planner_contract.rs`:

```rust
use nativeinfer_core::manifest::{Architecture, BackendKind, OperatingSystem};
use nativeinfer_core::planner::{
    rank_candidates, DeviceClass, ExecutionCandidate, FallbackReason,
    HardwareInventory, ModelRelation, ModelSelection, PlanRequest,
};

fn candidate(
    model_id: &str,
    runtime_id: &str,
    backend: BackendKind,
    device: DeviceClass,
    model_relation: ModelRelation,
    required_memory_bytes: u64,
    preference_rank: u16,
) -> ExecutionCandidate {
    ExecutionCandidate {
        model_id: model_id.into(),
        runtime_id: runtime_id.into(),
        backend,
        device,
        model_relation,
        os: OperatingSystem::Macos,
        arch: Architecture::Aarch64,
        required_memory_bytes,
        preference_rank,
    }
}

#[test]
fn ranks_mlx_primary_and_keeps_cpu_fallback() {
    let inventory = HardwareInventory {
        os: OperatingSystem::Macos,
        arch: Architecture::Aarch64,
        usable_memory_bytes: 8_000,
    };
    let request = PlanRequest {
        model_id: "qwen3-asr-0.6b".into(),
        selection: ModelSelection::Exact,
    };
    let candidates = vec![
        candidate("qwen3-asr-0.6b", "cpu", BackendKind::Cpu, DeviceClass::Cpu, ModelRelation::Requested, 4_000, 100),
        candidate("qwen3-asr-0.6b", "mlx", BackendKind::Mlx, DeviceClass::Gpu, ModelRelation::Requested, 5_000, 10),
        candidate("qwen3-asr-0.6b", "mlx-too-large", BackendKind::Mlx, DeviceClass::Gpu, ModelRelation::Requested, 9_000, 0),
    ];

    let plan = rank_candidates(&request, &inventory, &candidates)
        .expect("two exact candidates fit");

    assert_eq!(plan.primary.runtime_id, "mlx");
    assert_eq!(plan.fallbacks[0].runtime_id, "cpu");
    assert_eq!(plan.fallbacks[0].reason, Some(FallbackReason::CpuFallback));
}
```

- [ ] **Step 2: Run the focused test and record RED**

Run `cargo test -p nativeinfer-core --test planner_contract`.

Expected: FAIL because `nativeinfer_core::planner` does not exist.

- [ ] **Step 3: Implement the pure planner with exact serialized names**

Add `pub mod planner;` to `lib.rs`. Implement these types:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass { Cpu, Gpu, Npu }

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSelection { Exact, AllowSmaller }

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelRelation { Requested, Smaller }

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason { AlternateBackend, CpuFallback, SmallerModelAllowed }

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct HardwareInventory {
    pub os: OperatingSystem,
    pub arch: Architecture,
    pub usable_memory_bytes: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PlanRequest { pub model_id: String, pub selection: ModelSelection }

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ExecutionCandidate {
    pub model_id: String,
    pub runtime_id: String,
    pub backend: BackendKind,
    pub device: DeviceClass,
    pub model_relation: ModelRelation,
    pub os: OperatingSystem,
    pub arch: Architecture,
    pub required_memory_bytes: u64,
    pub preference_rank: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct PlannedExecution {
    pub model_id: String,
    pub runtime_id: String,
    pub backend: BackendKind,
    pub device: DeviceClass,
    pub required_memory_bytes: u64,
    pub reason: Option<FallbackReason>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ExecutionPlan {
    pub primary: PlannedExecution,
    pub fallbacks: Vec<PlannedExecution>,
}

#[derive(Debug, thiserror::Error, Eq, PartialEq)]
#[error("no compatible execution plan fits {available_memory_bytes} bytes")]
pub struct PlanError { pub available_memory_bytes: u64 }

impl PlanError {
    pub const fn code(&self) -> &'static str { "planner.no_compatible_plan" }
}
```

Implement the exact filtering and sorting algorithm:

```rust
pub fn rank_candidates(
    request: &PlanRequest,
    inventory: &HardwareInventory,
    candidates: &[ExecutionCandidate],
) -> Result<ExecutionPlan, PlanError> {
    let mut compatible = candidates
        .iter()
        .filter(|item| item.os == inventory.os && item.arch == inventory.arch)
        .filter(|item| item.required_memory_bytes <= inventory.usable_memory_bytes)
        .filter(|item| match item.model_relation {
            ModelRelation::Requested => item.model_id == request.model_id,
            ModelRelation::Smaller => {
                item.model_id != request.model_id
                    && request.selection == ModelSelection::AllowSmaller
            }
        })
        .cloned()
        .collect::<Vec<_>>();

    compatible.sort_by(|left, right| {
        let left_substitution = left.model_relation == ModelRelation::Smaller;
        let right_substitution = right.model_relation == ModelRelation::Smaller;
        left_substitution
            .cmp(&right_substitution)
            .then(left.preference_rank.cmp(&right.preference_rank))
            .then(left.runtime_id.cmp(&right.runtime_id))
    });

    let Some(first) = compatible.first() else {
        return Err(PlanError {
            available_memory_bytes: inventory.usable_memory_bytes,
        });
    };
    let primary_device = first.device;
    let mut planned = compatible.into_iter().enumerate().map(|(index, item)| {
        let reason = if index == 0 {
            None
        } else if item.model_relation == ModelRelation::Smaller {
            Some(FallbackReason::SmallerModelAllowed)
        } else if item.device == DeviceClass::Cpu && primary_device != DeviceClass::Cpu {
            Some(FallbackReason::CpuFallback)
        } else {
            Some(FallbackReason::AlternateBackend)
        };
        PlannedExecution {
            model_id: item.model_id,
            runtime_id: item.runtime_id,
            backend: item.backend,
            device: item.device,
            required_memory_bytes: item.required_memory_bytes,
            reason,
        }
    });
    let primary = planned.next().ok_or(PlanError {
        available_memory_bytes: inventory.usable_memory_bytes,
    })?;
    Ok(ExecutionPlan { primary, fallbacks: planned.collect() })
}
```

- [ ] **Step 4: Run the focused test and verify GREEN**

Run `cargo test -p nativeinfer-core --test planner_contract`.

Expected: PASS.

- [ ] **Step 5: Add the boundary and ordering tests first, then make them pass**

Add separate tests proving:

```rust
assert!(exact_plan.entries().all(|entry| entry.model_id == "qwen3-asr-1.7b"));
assert_eq!(no_memory_error.code(), "planner.no_compatible_plan");
assert_eq!(wrong_platform_error.code(), "planner.no_compatible_plan");
assert_eq!(allowed_plan.fallbacks.last().and_then(|entry| entry.reason), Some(FallbackReason::SmallerModelAllowed));
assert_eq!(equal_rank_plan.primary.runtime_id, "a-runtime");
```

Also prove a candidate labeled `Requested` with a different model ID and a candidate
labeled `Smaller` with the requested model ID are both filtered as inconsistent
resolver facts.

Add the single iterator accessor used above:

```rust
impl ExecutionPlan {
    pub fn entries(&self) -> impl Iterator<Item = &PlannedExecution> {
        std::iter::once(&self.primary).chain(self.fallbacks.iter())
    }
}
```

Observe the new test failure before adding the accessor or any missing behavior. Then
run:

```sh
cargo test -p nativeinfer-core
cargo fmt --all -- --check
cargo clippy -p nativeinfer-core --all-targets -- -D warnings
```

Expected: all commands PASS.

- [ ] **Step 6: Commit Task 2**

```sh
git add crates/nativeinfer-core/src crates/nativeinfer-core/tests/planner_contract.rs
git commit -m "feat(core): add deterministic execution planning"
```

Independent acceptance checks exact-model semantics, deterministic ordering, CPU
fallback visibility, and absence of hardware/backend IO before Task 3 begins.

---

### Task 3: Launcher-Safe CLI, Readiness, Doctor, and Health

**Files:**
- Modify: `crates/nativeinfer-service/Cargo.toml`
- Replace: `crates/nativeinfer-service/src/lib.rs`
- Create: `crates/nativeinfer-service/src/cli.rs`
- Create: `crates/nativeinfer-service/src/http.rs`
- Create: `crates/nativeinfer-service/src/server.rs`
- Create: `crates/nativeinfer-service/src/main.rs`
- Create: `crates/nativeinfer-service/tests/process_contract.rs`

**Interfaces:**
- Consumes: operating-system process launch, loopback TCP, explicit data directory, and compile-target facts.
- Produces: `nativeinfer serve`, `nativeinfer doctor --format json`, readiness protocol `1`, `GET /nativeinfer/v1/health`, and stable `config.non_loopback_bind`/`service.*` error codes.

- [ ] **Step 1: Write failing router and CLI boundary tests**

Replace the service manifest with:

```toml
[package]
name = "nativeinfer-service"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish = false

[[bin]]
name = "nativeinfer"
path = "src/main.rs"

[dependencies]
axum.workspace = true
clap.workspace = true
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
tokio.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true

[dev-dependencies]
http-body-util.workspace = true
tempfile.workspace = true
tower.workspace = true
```

Add this test in `http.rs` before the router exists:

```rust
#[tokio::test]
async fn health_is_versioned_and_ready() {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt as _;
    use tower::ServiceExt as _;

    let response = router()
        .oneshot(
            Request::builder()
                .uri("/nativeinfer/v1/health")
                .body(Body::empty())
                .expect("test request is valid"),
        )
        .await
        .expect("router responds");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body reads").to_bytes();
    let health: HealthResponse = serde_json::from_slice(&bytes).expect("health is JSON");
    assert_eq!(health.api_version, "v1-preview");
    assert_eq!(health.status, HealthStatus::Ready);
}
```

Add these tests in `cli.rs` before bind validation exists:

```rust
#[test]
fn rejects_non_loopback_bind() {
    let address = "0.0.0.0:0".parse().expect("test address is valid");
    let error = validate_bind(address).expect_err("wildcard bind must fail closed");
    assert_eq!(error.code(), "config.non_loopback_bind");
}

#[test]
fn accepts_ipv4_and_ipv6_loopback_ranges() {
    let ipv4 = "127.42.0.9:0".parse().expect("IPv4 test address is valid");
    let ipv6 = "[::1]:0".parse().expect("IPv6 test address is valid");
    assert_eq!(validate_bind(ipv4).expect("127/8 is loopback"), ipv4);
    assert_eq!(validate_bind(ipv6).expect("IPv6 loopback is accepted"), ipv6);
}
```

- [ ] **Step 2: Run library tests and record RED**

Run `cargo test -p nativeinfer-service --lib`.

Expected: FAIL because the router, response types, and bind validator do not exist.

- [ ] **Step 3: Implement the HTTP and CLI contracts minimally**

In `http.rs`, implement:

```rust
pub const API_VERSION: &str = "v1-preview";

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus { Ready }

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct HealthResponse {
    pub api_version: String,
    pub service_version: String,
    pub status: HealthStatus,
}

async fn health() -> axum::Json<HealthResponse> {
    axum::Json(HealthResponse {
        api_version: API_VERSION.into(),
        service_version: env!("CARGO_PKG_VERSION").into(),
        status: HealthStatus::Ready,
    })
}

pub fn router() -> axum::Router {
    axum::Router::new().route(
        "/nativeinfer/v1/health",
        axum::routing::get(health),
    )
}
```

In `cli.rs`, implement:

```rust
#[derive(clap::Parser, Debug)]
#[command(name = "nativeinfer", version, about = "Local inference control plane")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(clap::Subcommand, Debug)]
pub enum Command { Serve(ServeArgs), Doctor(DoctorArgs) }

#[derive(clap::Args, Clone, Debug)]
pub struct ServeArgs {
    #[arg(long, default_value = "127.0.0.1:0")]
    pub bind: std::net::SocketAddr,
    #[arg(long)]
    pub data_dir: std::path::PathBuf,
}

#[derive(clap::Args, Clone, Debug)]
pub struct DoctorArgs {
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    pub format: OutputFormat,
}

#[derive(clap::ValueEnum, Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputFormat { Json }
```

Define the complete service error contract in `lib.rs`. Its fixed display text never
includes a source, path, address, or argument value:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("command-line arguments are invalid")]
    InvalidArguments,
    #[error("listener address must be loopback")]
    NonLoopbackBind,
    #[error("data directory is unavailable")]
    DataDirUnavailable { #[source] source: std::io::Error },
    #[error("loopback listener could not be started")]
    BindFailed { #[source] source: std::io::Error },
    #[error("readiness event could not be written")]
    ReadinessWriteFailed,
    #[error("diagnostic output could not be written")]
    DiagnosticWriteFailed,
    #[error("service runtime stopped unexpectedly")]
    RuntimeFailed { #[source] source: std::io::Error },
}

impl ServiceError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidArguments => "config.invalid_arguments",
            Self::NonLoopbackBind => "config.non_loopback_bind",
            Self::DataDirUnavailable { .. } => "service.data_dir_unavailable",
            Self::BindFailed { .. } => "service.bind_failed",
            Self::ReadinessWriteFailed => "service.readiness_write_failed",
            Self::DiagnosticWriteFailed => "service.diagnostic_write_failed",
            Self::RuntimeFailed { .. } => "service.runtime_failed",
        }
    }

    pub fn public_message(&self) -> &'static str {
        match self {
            Self::InvalidArguments => "command-line arguments are invalid",
            Self::NonLoopbackBind => "listener address must be loopback",
            Self::DataDirUnavailable { .. } => "data directory is unavailable",
            Self::BindFailed { .. } => "loopback listener could not be started",
            Self::ReadinessWriteFailed => "readiness event could not be written",
            Self::DiagnosticWriteFailed => "diagnostic output could not be written",
            Self::RuntimeFailed { .. } => "service runtime stopped unexpectedly",
        }
    }
}
```

`validate_bind` returns the address only when `address.ip().is_loopback()` is true;
otherwise it returns the unit `NonLoopbackBind` variant. Add a table-driven unit test
that asserts every variant's exact code, `public_message()`, and `to_string()` value.

- [ ] **Step 4: Run library tests and verify GREEN**

Run `cargo test -p nativeinfer-service --lib`.

Expected: PASS.

- [ ] **Step 5: Write the failing real-process contract tests**

Create `process_contract.rs`. Use `env!("CARGO_BIN_EXE_nativeinfer")`,
`std::process::Command`, piped stdout/stderr, and a `ChildGuard` whose `Drop` kills and
waits for the child. A stdout helper thread reads the first line, sends it through a
channel, then continues reading to EOF and sends the complete stdout through a second
channel. Both receives use `recv_timeout(Duration::from_secs(5))`; a broken readiness
contract cannot hang CI.

The positive test starts with `--bind 127.0.0.1:0`, parses the first line, and asserts:

```rust
let ready: serde_json::Value = serde_json::from_str(&ready_line)
    .expect("readiness line is JSON");
assert_eq!(ready["event"], "nativeinfer.ready");
assert_eq!(ready["protocol_version"], "1");
assert!(ready["base_url"].as_str().expect("base URL is text").starts_with("http://127."));
```

Connect to the base URL with `std::net::TcpStream`, write:

```text
GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n
```

and assert the response begins `HTTP/1.1 200` and contains `"status":"ready"`.
Terminate and wait for the child, receive the complete stdout, and assert
`stdout.lines().count() == 1` and that the one line equals `ready_line`. Drain stderr
after termination and assert it is empty. This is the automated proof that readiness
is the only normal stdout record and Foundation emits no unsolicited operational log.

Add a shared `assert_redacted_failure` helper. It asserts non-success status, empty
stdout, exactly one non-empty stderr line, exactly two JSON keys (`code`, `message`),
the expected fixed values, and absence of every supplied forbidden substring.

Use it for all four failures:

1. `serve --bind 0.0.0.0:0 --data-dir <temporary-directory>` ->
   `config.non_loopback_bind` / `listener address must be loopback`;
2. `serve --bind 127.0.0.1:0 --data-dir <file-path>/child`, where `<file-path>` is an
   existing regular file -> `service.data_dir_unavailable` / `data directory is
   unavailable`, with the temporary path forbidden in stderr;
3. bind a `std::net::TcpListener` to `127.0.0.1:0`, keep it open, then launch NativeInfer
   on its exact address -> `service.bind_failed` / `loopback listener could not be
   started`, with the address string forbidden in stderr;
4. `serve --bind not-an-address --data-dir <temporary-directory>` ->
   `config.invalid_arguments` / `command-line arguments are invalid`, with
   `not-an-address` and the temporary path forbidden in stderr.

The doctor test runs `doctor --format json`, asserts success and empty stderr, then
parses required string fields `service_version`, `os`, and `arch`.

- [ ] **Step 6: Run process tests and record RED**

Run `cargo test -p nativeinfer-service --test process_contract`.

Expected: FAIL because dispatch, redacted failure mapping, listener startup, readiness,
and doctor output are not implemented.

- [ ] **Step 7: Implement command dispatch, readiness, and graceful shutdown**

In `server.rs`, define:

```rust
pub const PROTOCOL_VERSION: &str = "1";

#[derive(Debug, serde::Serialize)]
pub struct ReadinessEvent {
    pub event: &'static str,
    pub protocol_version: &'static str,
    pub base_url: String,
}

pub async fn serve(args: ServeArgs) -> Result<(), ServiceError>;
```

`serve` validates the address, creates the data directory with
`tokio::fs::create_dir_all`, binds `tokio::net::TcpListener`, obtains `local_addr`,
serializes readiness to locked stdout, appends one newline, flushes, then runs
`axum::serve(listener, router()).with_graceful_shutdown(shutdown_signal())`.
Map directory and listener `std::io::Error` values into the matching source-carrying
variants. Map JSON/stdout failures to the unit `ReadinessWriteFailed` variant. Map the
Axum server I/O result to `RuntimeFailed`. The complete code set is:

```text
config.invalid_arguments
config.non_loopback_bind
service.data_dir_unavailable
service.bind_failed
service.readiness_write_failed
service.diagnostic_write_failed
service.runtime_failed
```

`shutdown_signal` waits for Ctrl-C everywhere and SIGTERM on Unix. Place Unix signal
imports behind `#[cfg(unix)]`, with a `#[cfg(not(unix))]` Ctrl-C-only helper so Windows
compiles.

In `lib.rs`, export `cli`, `http`, and `server`, then define:

```rust
#[derive(Debug, serde::Serialize)]
pub struct DoctorReport {
    pub service_version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
}

pub async fn run(cli: Cli) -> Result<(), ServiceError>;
```

`run` dispatches `Serve` to `server::serve`. `Doctor` serializes `DoctorReport` using
`env!("CARGO_PKG_VERSION")`, `std::env::consts::OS`, and `std::env::consts::ARCH`,
writes one JSON line to locked stdout, flushes, and returns success. Serialization,
write, or flush failure maps to `DiagnosticWriteFailed`.

Serialize errors through:

```rust
#[derive(serde::Serialize)]
pub struct ErrorEnvelope<'a> {
    pub code: &'a str,
    pub message: &'a str,
}

impl<'a> From<&'a ServiceError> for ErrorEnvelope<'a> {
    fn from(error: &'a ServiceError) -> Self {
        Self { code: error.code(), message: error.public_message() }
    }
}
```

In `main.rs`, initialize tracing with stderr as writer and use `Cli::try_parse()`.
Handle Clap's `DisplayHelp` and `DisplayVersion` kinds by printing Clap's requested
output and returning success. Convert every other parse failure to unit
`ServiceError::InvalidArguments`, discarding Clap's value-bearing message. Call `run`
only for a parsed command and return `ExitCode::SUCCESS` or `ExitCode::from(2)`.

For a runtime/configuration failure, serialize `ErrorEnvelope::from(&error)` to locked
stderr, append one newline, and flush. Do not serialize `Debug`, `source()`, the Clap
error, a path, or a bind address. If serialization or stderr writing fails, attempt to
write only this fixed fallback and still return code 2:

```json
{"code":"service.diagnostic_write_failed","message":"diagnostic output could not be written"}
```

Ignore only the final fallback write result; never panic.

- [ ] **Step 8: Run service tests and workspace checks**

Run:

```sh
cargo test -p nativeinfer-service
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
```

Expected: every command PASS. The process tests, rather than a manual-only check, prove
the one-line stdout, empty normal stderr, IPv4/IPv6 validation, redacted failures,
readiness, health, and process termination contracts.

- [ ] **Step 9: Commit Task 3**

```sh
git add Cargo.toml Cargo.lock crates/nativeinfer-service
git commit -m "feat(service): add loopback launch and health contract"
```

This task requires specification Validator, Rust Reviewer, and Security Reviewer PASS
because it introduces CLI input, a listener, a filesystem path, and a process contract.

---

### Task 4: Portable CI, Contract Documentation, and Foundation Evidence

**Files:**
- Create: `.github/workflows/ci.yml`
- Modify: `README.md`
- Modify: `docs/HANDOFF.md`
- Modify: `docs/PROJECT_CONTEXT.md`
- Modify: `docs/ROADMAP.md`

**Interfaces:**
- Consumes: the complete Tasks 1-3 workspace and actual verification output.
- Produces: reproducible three-OS CI and an accurate evidence handoff; no runtime behavior.

- [ ] **Step 1: Add the exact three-OS CI gate**

Create:

```yaml
name: ci

on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read

jobs:
  portable:
    name: portable-${{ matrix.os }}
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - name: Install pinned Rust toolchain
        run: rustup show
      - name: Build all targets
        run: cargo build --workspace --all-targets --locked
      - name: Test workspace
        run: cargo test --workspace --locked
      - name: Check formatting
        run: cargo fmt --all -- --check
      - name: Check Clippy
        run: cargo clippy --workspace --all-targets --locked -- -D warnings
```

Run `git diff --check` and inspect the workflow. Do not claim CI success until GitHub
reports all three matrix jobs green.

- [ ] **Step 2: Verify locked dependencies and contract surfaces**

Run:

```sh
cargo metadata --locked --format-version 1 --no-deps
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --all-targets --locked
git diff --check
```

Expected: all commands PASS and metadata lists exactly `nativeinfer-core` and
`nativeinfer-service` as workspace members.

- [ ] **Step 3: Update status without overstating backend support**

Make these exact state changes:

- README says the portable Foundation exists and names readiness/health, while stating
  that no inference backend or transcription flow exists.
- HANDOFF records branch commit IDs, files, tests actually run, local platform,
  unresolved license/support/backend decisions, and module review outcomes.
- PROJECT_CONTEXT marks Phase 1 locally implemented only after local commands pass.
- ROADMAP marks no milestone complete until three-OS CI is observed green.
- No document calls the project released, production-ready, externally validated, or
  cross-platform verified based only on a local macOS run.

- [ ] **Step 4: Run the complete local acceptance gate**

Run:

```sh
git status --short
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --all-targets --locked
git diff --check
```

Expected: only intended Foundation and documentation files are modified, and every
verification command PASS.

- [ ] **Step 5: Commit Task 4**

```sh
git add .github README.md docs Cargo.lock
git commit -m "ci: verify portable service foundation"
```

- [ ] **Step 6: Submit the Module Implementation Report and reviews**

Developer sends Coordinator a report populated from the execution ledger with:
objective, commits, changed files, public interfaces, observed RED tests, GREEN
commands, local platform, skipped or remote CI evidence, security properties, known
limitations, and unresolved owner decisions. It contains no credential value,
environment dump, private path outside this repository, or claim about unrun CI.

Coordinator dispatches independent specification validation and Rust review over the
complete diff. A FAIL returns to a fresh Developer task, reruns affected tests plus the
complete gate, and repeats both reviews. After all module reports PASS, Coordinator
sends Main the evidence index for integrated Foundation acceptance.

---

## Plan Self-Review

- **Spec coverage:** Tasks 1-4 cover manifests, stable errors, planner/exact-model
  semantics, CPU fallback, CLI, doctor, loopback, readiness, health, real-process
  tests, three-OS CI, and accurate handoff. Every excluded feature remains absent.
- **Type consistency:** `OperatingSystem`, `Architecture`, and `BackendKind` originate
  in Task 1 and are consumed unchanged in Task 2. Service types stay in Task 3.
  Serialized protocol fields match ADR 0001 and the design spec.
- **Scope integrity:** only two crates are created. The plan does not choose an
  inference backend, public Rust SDK, remote-auth scheme, package manager, or license.
- **Verification integrity:** local PASS and remote CI PASS remain separate evidence.

## Execution Assignment

Use Coordinator-driven Subagent-Driven Development. The unavailable Luna role is
substituted with GPT-5.6 Terra for Developer tasks, as authorized by the project
owner. Coordinator uses a fresh Developer for each task and independent Validator and
Rust Reviewer gates. Main Agent retains ADR, public-contract, milestone, and final
acceptance authority.
