# NativeInfer Long-Term Development Plan

> Plan baseline: 2026-08-08<br>
> Delivery rule: no phase exits without its stated evidence and acceptance gate.

## Phase 0: Governance and Service Boundary

- **Development objective:** make local implementation possible without implying
  release, legal, security, or compatibility commitments that have not been made.
- **Module scope:** ADR process, standalone service boundary, license/contribution
  gate, support tiers, API evolution rules, threat model, external-validation policy.
- **Dependencies:** explicit project-owner decisions and the existing planning corpus.
- **Implementation:** accept ADR 0001 and [ADR 0006](adr/0006-license-contribution-policy.md);
  keep local crates non-publishable until the selected policy's factual rights
  confirmation and tracked-policy activation prerequisites are met; define Agent
  reports and evidence gates.
- **API changes:** establish CLI + loopback HTTP + readiness as the first public
  boundary; defer a public embeddable Rust API and all remote listeners.
- **Data changes:** define versioned readiness and health payloads; define required
  provenance/security metadata conceptually without freezing full manifest encoding.
- **Tests:** planning coverage review, negative security review of loopback/listener
  assumptions, and traceability from every unresolved decision to a gate.
- **Acceptance:** Main and independent planning Validator PASS; no release or external
  implementation contribution occurs before the selected policy is activated and
  trust ownership is resolved.

## Phase 1: Executable Portable Foundation

- **Development objective:** create the smallest real program that enforces contracts
  shared by every backend spike.
- **Module scope:** one portable core crate and one service binary crate; manifest
  types/validation; hardware inventory; execution-plan/fallback facts; CLI startup;
  readiness event; health route; CI and fixtures.
- **Dependencies:** Phase 0 boundary; Rust toolchain; no native inference SDK.
- **Implementation:** build a root Cargo workspace; implement typed errors, immutable
  model/runtime references, SHA-256 metadata validation, platform selectors, exact
  model semantics, deterministic ranked plans, `serve`, `doctor`, and health.
- **API changes:** introduce preview `nativeinfer` CLI, readiness protocol v1, and
  `GET /nativeinfer/v1/health`. Do not add inference routes that return fake success.
- **Data changes:** add valid and invalid JSON fixtures for model/runtime manifests,
  hardware inventory, execution candidates, and normalized errors.
- **Tests:** unit and integration tests written first; invalid revision/hash/license,
  incompatible platform, exact-model fallback, loopback rejection, readiness, and
  health; macOS/Windows/Linux build-test-fmt-clippy CI.
- **Acceptance:** all portable checks pass on CI; the binary starts on an ephemeral
  loopback port, emits parseable readiness, answers health, and stops via its process
  handle; invalid facts produce stable actionable error codes.

## Phase 2: Isolated Backend Spikes

- **Development objective:** choose production paths from reproducible NativeInfer
  evidence rather than upstream claims.
- **Module scope:** four disposable spike runners and one shared benchmark/evidence
  schema: MLX/OminiX, WinML versus explicit ONNX Runtime providers, sherpa-onnx, and
  llama.cpp Qwen3-ASR audio.
- **Dependencies:** Phase 1 contracts, fixed ASR audio/expected-output fixtures,
  immutable upstream revisions, representative hardware, preliminary license review.
- **Implementation:** implement only probe, validate, load, infer/stream, cancel,
  metrics, and unload seams. Keep spike downloads and native integration outside the
  production package manager.
- **API changes:** no public API promise; experimental adapter interfaces are allowed
  to change until the decision gate.
- **Data changes:** record hardware, OS, driver, upstream revision, build command,
  artifact size, cold start, peak/steady memory, real-time factor, output quality,
  cancellation, long-audio, unload, and crash behavior.
- **Tests:** fixed input/output tolerance; clean build; repeated load/unload; cancel;
  corrupt model; OOM; crash; CPU fallback. Hardware tests are explicitly gated and
  cannot be replaced by portable CI.
- **Acceptance:** one primary path per launch platform and one continuously testable
  CPU fallback have evidence; experimental Linux MLX or llama audio cannot be called
  production-ready without passing the same suite.

## Phase 3: Evidence-Driven Architecture and v1-preview Freeze

- **Development objective:** turn spike facts into production dependency, process,
  protocol, package, and compatibility decisions.
- **Module scope:** crate boundaries, backend ports, runtime supervision, manifest
  trust, package layout, API/error/event schemas, fallback and cancellation semantics.
- **Dependencies:** complete Phase 2 evidence and accepted backend-selection ADRs.
- **Implementation:** select Windows and CPU paths; decide which adapters need child
  processes; define composition root, backend protocol, CAS/staging/active-pointer
  rules, schema migration/rejection, and conformance harness.
- **API changes:** freeze v1-preview semantics for `GET /v1/models`,
  `POST /v1/audio/transcriptions`, and required `/nativeinfer/v1/` lifecycle routes.
- **Data changes:** version model/runtime manifests, install records, execution plans,
  health/events, content references, known-good pointers, and normalized errors.
- **Tests:** every selected adapter runs the same conformance suite; HTTP and internal
  application behavior match; schema forward/unknown-field and rejection tests pass.
- **Acceptance:** no production ASR task depends on an unresolved backend, isolation,
  trust, storage, fallback, cancellation, or error-contract question.

## Phase 4: Qwen3-ASR Complete Vertical Slice

- **Development objective:** deliver the full journey from an empty supported machine
  to a verified transcript and safe lifecycle operations.
- **Module scope:** resolver, planner, package manager, supervisor, selected adapters,
  ASR API, events, diagnostics, and local persistence.
- **Dependencies:** Phase 3 frozen preview contracts, redistributable runtime/model
  artifacts, security model, reference devices, and quality thresholds.
- **Implementation:** Qwen3-ASR 0.6B/1.7B planning, resumable download, cancellation,
  hash verification, safe extraction, atomic install, load/warmup, transcription,
  update, repair, rollback, unload, removal, and visible fallback.
- **API changes:** implement the two declared OpenAI-compatible routes plus only the
  management operations necessary for plan, progress, hardware, load, health,
  repair, update, rollback, and removal.
- **Data changes:** add staging state, content-addressed artifacts, active/known-good
  pointers, installed records, shared references, hardware profiles, and audit-safe
  lifecycle events.
- **Tests:** languages and silence; malformed/unsupported audio; long audio; cancel;
  OOM; interrupted/corrupt download; archive traversal/bomb limits; crash/restart;
  repeated lifecycle; shared removal; repair/rollback; privacy log redaction.
- **Acceptance:** a clean supported machine needs no compiler, Python, CUDA toolkit,
  or administrator rights; failures preserve the last known-good state; acceleration
  failures yield an allowed tested fallback or an actionable error.

## Phase 5: OpenLess Client Integration

- **Development objective:** move OpenLess local-model orchestration behind the
  standalone NativeInfer process boundary.
- **Module scope:** owned by OpenLess: launcher, readiness parser, typed client, UI
  state mapping, migration flag, process restart/stop. NativeInfer supplies contracts
  and conformance fixtures only.
- **Dependencies:** Phase 4 acceptance and measurable parity/advantage thresholds.
- **Implementation:** OpenLess renders NativeInfer plans/progress and sends intent;
  it does not inspect model formats or select backends. Preserve legacy ASR solely as
  a temporary comparison and rollback path.
- **API changes:** OpenLess consumes frozen preview contracts; no OpenLess-specific
  fields enter NativeInfer.
- **Data changes:** map any existing app model state to NativeInfer installed records
  through a reversible migration after inspecting actual OpenLess data.
- **Tests:** fresh install; app-only and service-only restart; offline restart;
  update failure; cancellation; shared-file removal; migration rollback; legacy/new
  quality and latency comparison; process output and log privacy.
- **Acceptance:** OpenLess launches/stops NativeInfer reliably, its installer remains
  small, and removing the migration flag does not remove the tested CPU fallback.

## Phase 6: Release Engineering

- **Development objective:** make every distributed runtime traceable, withdrawable,
  and rollback-safe.
- **Module scope:** cross-platform builders, release manifests, channels, checksums,
  notices, SBOMs, signing/attestation, staged rollout, compatibility and retention.
- **Dependencies:** owner decisions for license, distribution, signing keys,
  withdrawal authority, and supported matrix.
- **Implementation:** emit immutable OS/architecture/backend bundles with build
  provenance; retain known-good versions; support staged channel promotion and
  signed withdrawal.
- **API changes:** expose provenance, compatibility, channel, health, and withdrawal
  state without changing inference semantics.
- **Data changes:** release manifests, channel pointers, withdrawal records, SBOMs,
  attestations, license notices, and retention policy.
- **Tests:** clean machines; signature/hash failure; withdrawal; downgrade; old-client
  compatibility; runtime rollback without deleting model data.
- **Acceptance:** a bad release can be blocked and rolled back without an OpenLess
  update, user-model deletion, or unverifiable executable artifact.

## Phase 7: Additional Model Families

- **Development objective:** prove extension through adapters and manifests rather
  than client rewrites.
- **Module scope:** LLM/embeddings, VLM, TTS, OCR, then ecosystem-mature NPU adapters.
- **Dependencies:** stable ASR contracts, production evidence, release pipeline, and
  per-family upstream/license review.
- **Implementation:** add one family at a time with modality-specific inference types,
  resource profiles, fixtures, adapter evidence, and documented limitations.
- **API changes:** add `/v1/responses`, `/v1/chat/completions`, `/v1/embeddings`, and
  `/v1/audio/speech` only with their corresponding accepted vertical slice.
- **Data changes:** add modality-specific manifest capabilities additively; preserve
  existing ASR schema meaning.
- **Tests:** per-family golden outputs, conformance, lifecycle, resource, failure,
  security, and real-hardware certification.
- **Acceptance:** each supported model satisfies the full definition: maintained
  adapter, immutable manifest, tested fallback, API conformance, resource profile,
  license/provenance record, quality envelope, and published limitations.

## Milestone Acceptance Loop

1. All module Validators report PASS.
2. Coordinator supplies a complete evidence index and unresolved-risk list.
3. Main Agent performs integrated architecture, API, behavior, and test acceptance.
4. Only after Main PASS, create a fresh sanitized read-only validation snapshot.
5. Run the required external validator with the exact approved Flash revision and
   maximum reasoning; the Pro preview model is prohibited.
6. Any external finding returns to Developer -> Validator -> Coordinator -> Main,
   after which external validation is repeated on a fresh snapshot.

The project is complete only when all planning goals are implemented, every module
and integrated gate passes, critical APIs and flows are tested, maintenance evidence
exists, and the exact external-validation requirement is independently proven.
