# NativeInfer Project Context

> Context baseline: 2026-08-09<br>
> Status: approved for local foundation implementation; no inference backend has
> been selected or implemented.

## Source-of-Truth Order

When sources disagree, use this order:

1. explicit project-owner decisions;
2. accepted ADRs in `docs/adr/`;
3. `engine-vision.md` in the parent workspace for product scope;
4. `docs/VISION.md`, `docs/ARCHITECTURE.md`, and `docs/ROADMAP.md`;
5. dated ecosystem facts in `docs/RESEARCH.md`;
6. recovery detail in `docs/HANDOFF.md`.

Ecosystem facts must retain their research date and be rechecked before dependency
or backend selection. Product intent must not be inferred from upstream marketing.

## Project Goal

NativeInfer is a cross-platform Rust control plane for private local inference. It
provides a stable local process boundary for model discovery, planning, download,
verification, loading, inference, health, update, rollback, unload, and removal.
It delegates actual inference to maintained upstream engines such as MLX/OminiX,
ONNX Runtime/WinML, sherpa-onnx, and llama.cpp.

The first complete product slice is Qwen3-ASR 0.6B and 1.7B. Long-term modality
order is ASR, then LLM/embeddings, VLM, TTS, OCR, and finally mature NPU paths.
"Every model" is an extensibility direction, not a day-one support claim.

## Confirmed Product Boundary

- NativeInfer is a standalone service process launched by OpenLess or another local
  client.
- The supported client surfaces are a CLI, loopback HTTP API, and a versioned
  startup/readiness contract.
- OpenLess owns its NativeInfer client adapter and process-launch integration.
- NativeInfer owns backend selection, model/runtime lifecycle, resource planning,
  supervision, and normalized errors.
- A public embeddable Rust API is not a first-release commitment.
- The default and only initial listener scope is loopback.

See [ADR 0001](adr/0001-standalone-service-boundary.md).

## Current State

- The locally implemented Foundation has `nativeinfer-core` and
  `nativeinfer-service`. Core manifest validation enforces portable filenames,
  and its planner has a total deterministic ordering. The service is a loopback-only
  CLI process with versioned readiness and the HTTP/1-only
  `GET /nativeinfer/v1/health` route.
- `axum-server 0.8.0` and `hyper-util 0.1.20` are the Task 3 security-reverification
  connection-lifecycle adapters. The listener has a two-second header/idle deadline,
  a two-second post-signal graceful-drain deadline, and
  `MAX_ACTIVE_CONNECTIONS = 32` as a hard accepted-stream cap: it acquires a permit
  before `accept`; dropping the stream releases its permit. This is not a
  health-priority mechanism.
- Readiness is emitted only after the signal-registration barrier has completed and the
  maintained server is actually listening and active; the launcher then immediately
  confirms health. A pre-ready shutdown emits no readiness. Startup registration or
  listening errors uniformly shut down, abort, and await started tasks, release the
  listener, and preserve the in-process root error source.
- Final local verification reports 51 workspace tests: 20 core contracts
  (12 manifest + 8 planner), 19 service library tests, and 12 real-process contract
  tests. Earlier evidence commits `4d63ec7`, `e1a546d`, `0113614`, and `bd0c103`
  remain relevant; final corrective commits are `93cf903` (Service readiness/shutdown
  serialization), `622d48b` (portable artifact identities), and `bb67687`
  (server-first simultaneous-ready handling and untracking the internal report).
  This reuses the final reviewer's 51/51 local evidence. Windows runtime signal
  behavior was not executed locally.
- This is local macOS/arm64 evidence only. The locked three-OS CI definition exists,
  but no Linux, macOS, and Windows matrix run has been observed green; Phase 1 and no
  roadmap milestone are therefore not complete or cross-platform verified.
  The three-OS CI gate has not been observed green.
- Local Cargo verification uses external `/tmp/nativeinfer-integrated-fix-*` target
  directories because the parent workspace path contains `:`, which can break Cargo runtime-loader
  lookup when artifacts are placed below this repository.
- There is no inference backend, transcription endpoint, public Rust SDK, runtime
  bundle, benchmark, quality fixture, hardware matrix, OpenLess integration, or
  external DeepSeek V4 Flash 0731 validation.
- No backend choice has passed a NativeInfer-owned reproducible spike.
- [ADR 0006](adr/0006-license-contribution-policy.md) selects Apache-2.0 with DCO
  1.1, inbound = outbound, and no CLA for a future activation, but no grant exists
  yet: the root has no `LICENSE`, `DCO.md`, `CONTRIBUTING.md`, or `NOTICE`. Until the
  actual rights holder or an authorized subject records the factual authorization
  basis, external implementation contributions must not be accepted or merged and
  crates remain `publish = false`. This does not authorize binary, runtime, model, or
  conversion-artifact distribution.
- The owner-approved initial support tier and planning minimum OS baseline are
  recorded in [ADR 0002](adr/0002-launch-support-tiers.md) and
  [ADR 0003](adr/0003-initial-minimum-os-baseline.md). The baseline is not verified
  platform support; ASR latency/quality targets, artifact signing ownership, and the
  official distribution channel remain unresolved product decisions.
- Under the narrow delegation recorded below, Main selected policy C in
  [ADR 0004](adr/0004-cpu-only-support-policy.md): within Matrix A, CPU-only formal
  support is limited to an exact CPU-only support declaration binding
  an immutable model revision, artifact format, relevant quantization,
  Matrix A OS/architecture,
  compatible runtime package identity, and
  manifest-declared file-or-batch support envelope. Every declaration must pass its
  own evidence gates; evidence cannot be extrapolated across those dimensions. This
  does not establish current support,
  release readiness, streaming, partial-result, real-time-caption, or
  timestamp-experience support.
- [ADR 0005](adr/0005-certification-hardware-coverage.md) records Balanced only as
  a future certification coverage shape: an M1-era 8 GB macOS 15+ boundary, an
  M4/16 GB representative, independent CPU fallback, and Windows CPU-only plus
  exact iGPU, NPU, and dGPU declarations. It does not select a backend or establish
  certification, current support, or release readiness. Exact device, memory,
  driver, declaration, and threshold locks remain required before certification or
  a release decision.

## Core Modules and Dependency Rules

```mermaid
flowchart LR
    Client["OpenLess launcher / other local client"] --> Process["nativeinfer CLI process"]
    Process --> HTTP["Loopback HTTP adapter"]
    HTTP --> App["Application services"]
    Process --> App
    App --> Registry["Registry / resolver"]
    App --> Planner["Hardware / memory planner"]
    App --> Packages["Package manager"]
    App --> Supervisor["Runtime supervisor"]
    Supervisor --> Ports["Backend ports"]
    Ports --> MLX["MLX / OminiX adapter"]
    Ports --> ORT["ONNX Runtime / WinML adapter"]
    Ports --> Sherpa["sherpa-onnx adapter"]
    Ports --> Llama["llama.cpp adapter"]
```

Dependency rules:

- Domain types and application services cannot depend on HTTP, OpenLess, OS SDKs,
  or a concrete inference engine.
- CLI and HTTP are inbound adapters over the same application services.
- Platform SDK, FFI, and upstream model types remain inside backend adapters.
- Registry, planner, package manager, and supervisor communicate through explicit
  typed contracts; they do not form hidden cross-module calls.
- Model artifacts and executable runtime bundles are versioned and verified
  independently.
- Exact model requests never silently change model identity. A smaller-model
  fallback requires caller permission. CPU remains a continuously tested path.
- Crates are split only at proven dependency or failure boundaries; do not create a
  crate for every box in the diagram before a real interface exists.

## Initial Public Contracts

The first contract-bearing executable is `nativeinfer`:

- `nativeinfer serve --bind <loopback-address> --data-dir <path>` starts the service;
- `nativeinfer doctor --format json` exposes local diagnostic facts without
  modifying system state;
- successful `serve` readiness is one JSON line to stdout, while service logs and
  errors go to stderr;
- `GET /nativeinfer/v1/health` is the sole current HTTP route and is HTTP/1-only;
- `GET /v1/models` and `POST /v1/audio/transcriptions` remain absent until the ASR
  vertical slice, rather than becoming empty success stubs.

Native management routes will remain under `/nativeinfer/v1/`. OpenAI-compatible
routes are used only where their semantics match. Error codes, fallback decisions,
and exact model identity are contract data, not log-only information.

## Long-Term Delivery Shape

1. **Governance and boundary:** record licensing, contribution, support, trust, API,
   and external-validation gates.
2. **Executable foundation:** build the minimal portable workspace, manifest
   validation, hardware/execution plan types, CLI launch contract, health route,
   fixtures, and three-OS CI.
3. **Disposable backend spikes:** measure MLX/OminiX, WinML versus explicit ONNX
   Runtime, sherpa-onnx, and llama.cpp with one evidence schema.
4. **Evidence-driven contract freeze:** decide backend paths, process isolation,
   package layout, error/event schema, and v1-preview compatibility rules.
5. **Qwen3-ASR vertical slice:** implement the full plan-to-transcript lifecycle,
   including package integrity, fallback, cancellation, repair, update, and rollback.
6. **OpenLess integration:** OpenLess launches and consumes NativeInfer without
   carrying model/backend logic; the legacy path remains only as a measured rollback
   bridge until acceptance thresholds pass.
7. **Release engineering:** build immutable platform bundles, SBOMs, notices,
   attestations, staged channels, withdrawal, and known-good rollback.
8. **Additional families:** expand only after ASR proves the contracts.

The detailed goals, dependencies, API/data changes, tests, and exit evidence are in
`docs/LONG_TERM_PLAN.md`.

## Principal Risks

| Risk | Control |
|---|---|
| Scope explosion from "all models" | ASR is a hard gate for every later modality. |
| Premature generic architecture | Build a thin contract core, run isolated spikes, then freeze. |
| Native crashes or ABI conflicts | Standalone service boundary plus supervised backend processes where evidence requires them. |
| Incorrect memory prediction | Conservative limits, measured profiles, visible fallback, and actionable errors. |
| Supply-chain compromise | Immutable revisions, hashes, staging, archive defenses, provenance, SBOM, and rollback. |
| Silent semantic fallback | Preserve exact model identity; require explicit permission for smaller models. |
| Upstream churn and redistribution gaps | Pin revisions, record licenses/build provenance, and gate release artifacts independently. |
| Agent contract drift | Main owns public contracts and ADRs; every module uses an independent Validator and evidence report. |
| False cross-platform confidence | Portable CI is separate from real-hardware certification evidence. |
| External-validation leakage | Use only sanitized read-only snapshots and never include credentials or private local data. |

## Agent-Team Execution Contract

Each module flows through:

```text
Main contract
  -> Coordinator task brief
  -> Developer implementation report
  -> independent Validator acceptance report (PASS or FAIL)
  -> Coordinator evidence summary
  -> Main decision
```

A FAIL returns to a Developer and repeats validation. Milestones additionally require
Main integrated acceptance. Only after that PASS may a sanitized snapshot go to the
required external model. External findings re-enter the same Developer/Validator
loop and invalidate prior integrated acceptance until retested.

Every task brief must contain objective, background, affected modules,
implementation requirements, allowed modification scope, test requirements, and
acceptance criteria. Every report must list changed files, tests actually run,
results, unresolved risks, and evidence paths.

## Narrow Owner Delegation

When explicit A/B/C alternatives have been presented, Main may select an alternative
based on whole-platform end-to-end effect, evidence strength, maintainability, and
reversibility. This narrowly bounded delegation does not authorize push, release,
external model or API calls, credentials, irreversible external actions, or
unenumerated decisions. All other owner decisions remain unresolved unless the owner
records them explicitly.

## Unresolved Owner Decisions

The following must not be silently invented by an Agent:

- factual rights-holder or authorization evidence needed to activate the selected
  Apache-2.0/DCO 1.1/no-CLA policy in [ADR 0006](adr/0006-license-contribution-policy.md);
- Windows edition and servicing/security-update policy, plus exact certification
  devices, memory classes, drivers, declaration records, and thresholds;
- ASR quality, latency, streaming, and real-time-factor thresholds;
- signing/attestation key ownership and release withdrawal authority;
- official artifact distribution and mirror policy;
- any external telemetry and its consent/retention policy;
- owner confirmation of rotated credentials and an authorized official provider
  route for any future external validation.

The dated public evidence in `docs/RESEARCH.md` resolves the hosted selector
identity: `deepseek-v4-flash` currently maps to DeepSeek-V4-Flash-0731. It does
not establish this machine's provider/endpoint, credential source or rotation,
the fields of an actual request, or project acceptance. No credential value or
local secret archive may enter a report, commit, prompt bundle, or validation
snapshot, and no external validation has run.

The historical compatibility names `deepseek-chat` and `deepseek-reasoner` are not
acceptable as exact identity or selection for this gate. A future run must use
explicit `deepseek-v4-flash`; this does not infer or claim what either legacy name
currently resolves to.
