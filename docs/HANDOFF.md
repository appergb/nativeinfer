# NativeInfer Project Handoff

> Purpose: restore nearly all material project and conversation context after a Compact operation or a new agent handoff.<br>
> Snapshot date: 2026-08-15, Asia/Shanghai.<br>
> Repository status: the backend-neutral Foundation and Phase 2 evidence-contract
> Tasks 1-4 are implemented on `feature/nativeinfer-foundation`. Task 4 remains a
> crate-private canonical JSON/SHA-256 savepoint; Task 5 is the next planned unit.
> This is not a usable ASR or inference implementation. Evidence is local
> macOS/arm64 only; the locked three-OS GitHub Actions gate has not been observed
> green.

## 1. Resume Here

NativeInfer is the selected name for a planned cross-platform Rust runtime and source
project that gives applications one local interface for ASR, LLM, VLM, TTS, OCR, and
future model families. OpenLess is its first client, but the engine must remain
independently useful and must not contain OpenLess UI assumptions. Public visibility
does not currently grant reuse rights; see [ADR 0006](adr/0006-license-contribution-policy.md).

The central engineering decision is **integration first**. NativeInfer is the control, packaging, lifecycle, and compatibility layer around mature projects such as MLX, OminiX-MLX, ONNX Runtime, sherpa-onnx, and llama.cpp. It must not reimplement their tensor kernels, model forward passes, quantization, tokenizers, or weight parsers under new names.

The first complete vertical slice is Qwen3-ASR 0.6B and 1.7B. The intended launch paths are MLX/OminiX on Apple Silicon, a current ONNX/Windows path selected after comparing WinML with explicit execution providers, and a continuously tested portable CPU fallback. The end-to-end scope includes discovery, hardware planning, download, verification, atomic installation, load, transcription, cancellation, health reporting, fallback, update, rollback, and removal.

From the repository root, run:

```sh
git status -sb
git log --oneline --decorate -5
git remote -v
```

Then read this file, `AGENTS.md`, `docs/VISION.md`, `docs/ARCHITECTURE.md`, `docs/RESEARCH.md`, and `docs/ROADMAP.md` in that order.

## 2. User Communication Preference

The user explicitly permits reasoning, research, and implementation work in English or whichever language produces the strongest result. **All final summaries must be in Chinese.** Commentary should also normally be Chinese so the work remains easy to follow. Repository planning documents are currently English by design.

## 2.1 Current Foundation Execution State

Tasks 1-4 and the current CI/docs hardening are implemented on branch
`feature/nativeinfer-foundation`:

- `33adcb7` / `2b8fc0b`: immutable manifest contracts and validation;
- `adb8d69` / `a5e81fc`: deterministic execution planning and its contract notes;
- `8abb443`, `794ad0d`, `aae2d00`, and `f0f32cd`: loopback service, bounded drain,
  signal behavior, and bounded HTTP header reads.
- `4d63ec7`: portable deterministic core contracts; `e1a546d`: readiness gating and
  the active-stream limit; `0113614` and `bd0c103`: startup-task cleanup and preserved
  registration errors; `81bb086`: immutable checkout and no persisted credentials in
  the portable CI definition.
- `93cf903`: Service readiness/shutdown serialization; `622d48b`: portable artifact
  identities; `bb67687`: server-first simultaneous-ready handling and untracking the
  internal report. These are final corrective commits; the earlier evidence commits
  above remain relevant.

The current public Foundation surface has `nativeinfer-core` and
`nativeinfer-service`. It is a backend-neutral local process foundation, not an
inference implementation: there is
no backend, transcription endpoint, public Rust SDK, quality fixture, hardware matrix,
OpenLess integration, an activated source license, or external DeepSeek V4 Flash 0731
validation.
Core planner selection has a total deterministic ordering, and the manifest package
contract requires portable filenames.

The launcher contract is loopback-only. Successful `serve` emits one versioned
readiness JSON record as its only normal stdout record, but only after the
signal-registration barrier completes and the maintained server is actually listening
and active; the launcher then immediately confirms health. A pre-ready shutdown emits no
readiness. Normal service logs and errors use stderr. Its HTTP/1-only listener has
only the versioned health route, with a two-second header/idle deadline and a
two-second post-signal drain deadline. `MAX_ACTIVE_CONNECTIONS = 32` is a hard
accepted-stream cap: it obtains a permit before `accept`, and dropping the stream
releases its permit; it does not prioritize health traffic. Startup registration or listening errors
uniformly shut down, abort, and await started tasks, release the listener, and retain
the in-process root error source. `axum-server 0.8.0` and `hyper-util 0.1.20` were
adopted during Task 3 security reverification as maintained connection-lifecycle
adapters. Final local verification reports 51 workspace tests: 20 core contracts
(12 manifest + 8 planner), 19 service library tests, and 12 real-process contract
tests. Earlier evidence commits `4d63ec7`, `e1a546d`, `0113614`, and `bd0c103` remain
relevant. Final corrective commits are `93cf903` (Service readiness/shutdown
serialization), `622d48b` (portable artifact identities), and `bb67687`
(server-first simultaneous-ready handling and untracking the internal report). This
reuses the final reviewer's 51/51 local evidence. Windows runtime signal behavior was
not executed locally.

All Foundation evidence remains local macOS/arm64 evidence. The locked Linux/macOS/
Windows GitHub Actions gate is defined but has not been pushed and no remote matrix
result has been observed; do not mark the roadmap or Foundation cross-platform verified
or complete. Local Cargo commands must use an external
`/tmp/nativeinfer-integrated-fix-*` `CARGO_TARGET_DIR`, because
the parent workspace path contains `:` and can break Cargo runtime-loader lookup when
artifacts live under the repository path. The former `/tmp/nativeinfer-task4-*` path
is historical Task 4 evidence only. The current integrated evidence uses the
`nativeinfer-integrated-fix-*` prefix.
The three-OS CI gate has not been observed green.

### 2.2 Current Phase 2 Evidence-Contract State

Branch `feature/nativeinfer-foundation` also contains the private
`nativeinfer-spike-contract` crate used to freeze the ASR spike evidence contract
before any backend or public API is added:

- Task 1 (`2d1a096`) records the tracked Phase 2 design and execution plan;
- Task 2 (`3eef2ac`) adds the private typed evidence document contract and acceptance
  tests;
- Task 3 (`dfb7c8f`, `e120756`, `a6d55d4`) adds the bounded strict wire parser and
  corrective boundary evidence;
- Task 4 adds a fallible, resource-bounded canonical JSON writer, exact canonical-byte
  comparison, deterministic collection ordering, and SHA-256 hashing. Its entrypoints
  intentionally remain crate-private until Task 5 can supply opaque locally validated
  values.

The Task 4 dependency review resolved `sha2 = 0.11.0` from the crates.io registry at
checksum `446ba717509524cb3f22f17ecc096f10f4822d76ab5c0b9822c5f9c284e825f4`.
Its manifest declares `MIT OR Apache-2.0`, Rust 1.85, and the RustCrypto hashes
repository; that MSRV is compatible with the pinned workspace Rust 1.96 toolchain.
The locked transitive tree is limited to `cfg-if`, `cpufeatures`/`libc`, and
`digest` with `block-buffer`, `crypto-common`, `hybrid-array`, and `typenum`; it adds
no backend, native SDK, HTTP, or async dependency.

Task 5 is the next implementation unit. Do not expose Task 4 entrypoints directly and
do not describe Phase 2 as complete: Tasks 5-14, the actual Qwen3-ASR backend spike,
fixture evidence, public service routes, OpenLess integration, and cross-platform
runtime validation remain outstanding. The exhaustive Task 4 proof harness is very
large and slow; treat its future modularization as a maintenance follow-up without
weakening its independent-oracle coverage.

## 3. How This Repository Was Created

The conversation proceeded in these stages:

1. The initial workspace contained only a Chinese planning document, `engine-vision.md`, and was not a Git repository.
2. The user requested an `AGENTS.md` contributor guide. A concise guide was created in the parent workspace after confirming there was no build system or Git history.
3. The user then requested a detailed English translation, web research for initial background, a memorable project name, a new folder, and a GitHub repository.
4. Current primary sources were researched for MLX, OminiX-MLX, ONNX Runtime, DirectML/WinML, sherpa-onnx, llama.cpp, Hugging Face Hub, Qwen3-ASR, Ollama, LM Studio, and the OpenAI-compatible transcription surface.
5. Multiple names were screened. **NativeInfer** was selected, the `nativeinfer/` folder was created, and the Chinese source was expanded into separate vision, architecture, research, roadmap, README, and contributor documents.
6. A Git repository was initialized on `main`, the initial documentation was committed as `ce0dea3` (`docs: establish NativeInfer planning repository`), and a public GitHub repository was created at `https://github.com/appergb/nativeinfer`.
7. Local and remote commit hashes were verified to match, and the public repository was verified to use `main` as its default branch.
8. The user then requested that final summaries always be Chinese and asked for this nearly complete Compact-ready handoff.

The original Chinese `engine-vision.md` remains untouched outside this Git repository
in the parent workspace; its location is environment-specific.

The parent directory also contains its own contributor guide. The parent directory is not a Git repository. Do not accidentally move or commit those parent files into NativeInfer unless the user explicitly asks.

## 4. Name Decision

**NativeInfer** was chosen because:

- `Native` communicates local execution and platform-native CPU/GPU/NPU acceleration.
- `Infer` states the product function without implying training, hosting, or a model marketplace.
- It is short, pronounceable, easy to type, and works as the lowercase repository slug `nativeinfer`.
- The project line is: **One local runtime for every model family and the hardware already in the machine.**

The screen included GitHub, crates.io, PyPI, npm, and general web search. No exact project or package collision was found on 2026-08-08. This was a practical naming check, not formal legal or trademark clearance.

Rejected or weaker candidates included:

- `InferMux`: an existing inference-routing repository used the exact name.
- `ModelMux`: already crowded with API proxy and routing projects.
- `InferPort`: an existing organization/name footprint was present.
- `OmniInfer`: already used by an edge-inference project.
- `AnyInfer`: already used by an API platform and another inference product.
- `RunFuse`: had an active software-related trademark application and unrelated prior uses.
- `InferDock`: had a live AI-related domain/product footprint.
- `ModelRail`, `ModelSpan`, `ModelNest`, and similar options were either occupied or less immediately clear.

If the project moves toward a commercial release, repeat the name search and obtain proper trademark advice before investing in branding.

## 5. Product Definition

### What NativeInfer owns

- a stable, versioned CLI, loopback HTTP API, and process-readiness interface;
- model catalog and immutable compatibility manifests;
- platform and accelerator discovery;
- preflight disk, RAM, unified-memory, and VRAM planning;
- backend selection and an explicit fallback policy;
- on-demand runtime and model download;
- resumable transfer, verification, atomic activation, repair, update, and rollback;
- runtime process supervision, health, cancellation, crash recovery, and metrics;
- backend-neutral integration for OpenLess and other clients;
- dependency provenance, license notices, checksums, and release attestations.

### What NativeInfer deliberately does not own

- training or fine-tuning foundation models;
- matrix multiplication, Metal/CUDA kernels, or NPU operators;
- new quantization algorithms or model-file formats;
- tokenizer, safetensors, GGUF, or ONNX parsers when maintained implementations exist;
- rewritten Qwen encoder/decoder model code;
- a proprietary weight-hosting network;
- a cloud inference brokerage service;
- silent execution of arbitrary model-repository code such as unreviewed `trust_remote_code` hooks.

“Support every model” is a direction for the adapter architecture, not a day-one compatibility claim. A model becomes supported only when it has a reviewed manifest, immutable revision, working adapter, tested fallback, API conformance coverage, resource profile, license record, and documented limitations.

## 6. Engineering Rules That Must Survive Compaction

1. Prefer official binaries or libraries, then maintained bindings/crates, then official source builds. Carry a downstream patch only for a narrow, documented platform need.
2. Do not copy upstream source into NativeInfer merely to rename it. Forks require a reason, divergence budget, and upstreaming plan.
3. Keep the OpenLess installer light. Download runtime bundles only when local inference is enabled.
4. Keep model artifacts separate from executable runtime bundles. Version and verify both.
5. CPU is a first-class backend that must remain complete and continuously tested.
6. Never silently choose a different model when the caller requires an exact model ID. Smaller-model fallback requires caller/user permission.
7. Treat memory planning, artifact integrity, licensing, rollback, and actionable errors as product behavior, not release cleanup.
8. Do not publish upstream README benchmark numbers as NativeInfer performance claims. Reproduce them on exact revisions with hardware, OS, model, quantization, input, and command recorded.
9. Accept only loopback HTTP listeners in the first release. Remote access requires a future security ADR and authentication design.
10. Do not add implementation crates merely to make the tree look complete. Split crates along proven dependency and failure boundaries.

## 7. Architecture at a Glance

NativeInfer separates a cross-platform Rust control plane from replaceable inference backends.

```mermaid
flowchart LR
    Client["OpenLess launcher or another client"] --> Process["nativeinfer process"]
    Process --> API["CLI and loopback HTTP adapters"]
    API --> Registry["Registry and resolver"]
    API --> Planner["Hardware and memory planner"]
    Registry --> Packages["Package manager"]
    Planner --> Supervisor["Runtime supervisor"]
    Packages --> Supervisor
    Supervisor --> Adapters["Backend adapters"]
    Adapters --> MLX["MLX / OminiX"]
    Adapters --> ONNX["ONNX Runtime / WinML"]
    Adapters --> Sherpa["sherpa-onnx"]
    Adapters --> Llama["llama.cpp"]
    MLX --> Device["CPU / GPU / NPU"]
    ONNX --> Device
    Sherpa --> Device
    Llama --> Device
```

### CLI and loopback API adapters

Own request validation, OpenAI-compatible request/response mapping, streaming transport, cancellation, error normalization, startup readiness, and protocol-version negotiation. They call the same internal application services. Internal Rust crates are not a stable public embedding SDK in the first release.

Initial compatibility routes:

- `GET /v1/models`
- `POST /v1/audio/transcriptions`
- later: `/v1/responses`, `/v1/chat/completions`, `/v1/embeddings`, and `/v1/audio/speech`

Native management routes belong under `/nativeinfer/v1/` and should expose catalog search, install planning, hardware inventory, download progress, package state, load/unload, health, repair, update, rollback, and removal. The OpenAI surface cannot represent those lifecycle operations.

### Registry and resolver

Turns a requested capability or exact model ID into a model artifact, a compatible runtime bundle, and a ranked execution plan. The resolver consumes immutable manifests rather than scraping current model pages during normal operation.

A model manifest needs at least:

- stable ID, upstream repository, immutable revision, and license;
- modality, architecture, file format, quantization, languages, and input limits;
- file list, byte sizes, hashes, and optional signature/attestation;
- supported OS, architecture, backend, and minimum runtime versions;
- required tokenizer, vocabulary, projector, preprocessing, or aligner assets;
- estimated memory class and measured hardware profiles when available;
- known limitations and quality-validation status.

### Hardware and memory planner

Collects OS, architecture, CPU features, installed/available memory, accelerator identity, driver/runtime version, free disk, and backend probes. Model file size is not working memory; planners must include caches, temporary buffers, audio features, context, and runtime overhead.

The planner returns ranked plans with reasons and confidence. After a successful load, measured peak and steady-state memory should be stored against a hardware fingerprint to improve later recommendations without weakening hard safety checks.

The default fallback ladder is:

1. requested model on the preferred accelerator;
2. a lower-memory quantization of the same model;
3. a smaller model in the family, only when allowed;
4. an alternate compatible backend;
5. CPU;
6. an actionable error that reports required versus available resources.

### Package manager

Downloads into staging with progress, resume, cancellation, disk reservation, and rate/error reporting. It validates hashes, archive paths, manifests, platform compatibility, and license metadata before atomically switching a small active-version pointer. Failed updates must leave the last known-good package usable.

A content-addressed internal store can deduplicate identical files across models and revisions. Removal must use reference tracking so deleting one installed model does not destroy shared artifacts.

### Runtime supervisor

Native libraries can crash through driver incompatibility, out-of-memory failures, corrupt artifacts, or upstream bugs. NativeInfer's standalone process protects OpenLess. The remaining architecture hypothesis is whether selected risky backends also need their own child processes; the spike decides this from crash, OOM, cancellation, and restart evidence.

The supervisor owns readiness deadlines, warmup, request cancellation, graceful unload, crash attribution, restart budgets, health probes, metrics, and runtime-version rollback. Process-boundary policy remains an explicit spike decision, not a settled fact.

### Backend adapters

Adapters should remain narrow. The common lifecycle is capability probe, artifact validation, load, infer or stream, cancel, metrics, and unload. Modality-specific request/response types should remain distinct instead of forcing ASR, text generation, VLM input, and TTS into one oversized structure.

## 8. Critical Flows

### Install flow

1. The client selects a capability/model and optional quality preference.
2. The hardware planner probes the machine.
3. The resolver returns one or more compatible model/runtime plans.
4. NativeInfer reports download size, expected memory class, backend, and alternatives.
5. After approval, the package manager reserves disk and downloads into staging.
6. Files, manifests, hashes, platform metadata, and licenses are validated.
7. The installation is atomically activated; failed staging data is never treated as installed.

### Inference flow

1. Validate the request and resolve an exact installed model revision.
2. Reuse a healthy loaded backend or request a load from the supervisor.
3. Confirm the selected plan still fits current resources.
4. Execute through the backend adapter while forwarding cancellation and structured events.
5. Normalize output into the compatibility or native response contract.
6. Record latency, throughput/real-time factor, memory, backend/device, and fallback reason without logging private content by default.

### Update and rollback flow

1. Resolve a new immutable manifest revision.
2. Stage and verify it without modifying the active version.
3. Run package/backend health checks.
4. Switch activation atomically.
5. Keep a bounded known-good version for rollback.
6. Remove old unreferenced content only after the new version remains healthy.

## 9. Backend Strategy and Current Research Corrections

### Apple Silicon

Primary hypothesis: OminiX model crates over MLX through maintained Rust bindings. Compare source-built and prebuilt MLX packages, verify unified-memory reporting, and test the exact macOS support range. llama.cpp or another CPU-capable path remains supporting fallback.

### Windows

The original Chinese draft assumed ONNX Runtime with DirectML. Current Microsoft documentation says DirectML remains supported but is in sustained engineering and directs new development toward WinML. Do not lock the bundle design to old DirectML assumptions. The first spike must compare WinML dynamic provider selection with explicitly packaged ONNX Runtime provider variants, while sherpa-onnx and llama.cpp remain candidates.

### Linux

Initial candidates are ONNX Runtime and llama.cpp with CPU and justified CUDA variants. Current MLX documentation also advertises Linux CPU and CUDA packages, which corrects the older “MLX equals macOS only” assumption. Benchmark maturity before making MLX a Linux primary path.

### Speech-specific path

sherpa-onnx snapshot [`142807252687d81b40d6315f23470a1512a00de3`](https://github.com/k2-fsa/sherpa-onnx/blob/142807252687d81b40d6315f23470a1512a00de3/rust-api-examples/examples/qwen3_asr.rs), observed as `v1.13.4`, spans desktop, mobile, embedded, and several accelerator targets and includes Qwen3-ASR Rust examples. Its Qwen3-ASR path uses `OfflineRecognizer`; the [VAD example](https://github.com/k2-fsa/sherpa-onnx/blob/142807252687d81b40d6315f23470a1512a00de3/rust-api-examples/examples/qwen3_asr_simulate_streaming_microphone.rs) simulates streaming by repeated offline recognition. It is a Windows or CPU candidate, not a proven genuine streaming path.

### GGUF path

llama.cpp offers broad GGUF and quantized CPU/GPU support, prebuilt distribution, and an OpenAI-compatible server. Snapshot [`69bf6437914596fbbc4caf09a7ac16f2acdd1a94`](https://github.com/ggml-org/llama.cpp/blob/69bf6437914596fbbc4caf09a7ac16f2acdd1a94/docs/multimodal.md) lists Qwen3-ASR models, but [`libmtmd`](https://github.com/ggml-org/llama.cpp/blob/69bf6437914596fbbc4caf09a7ac16f2acdd1a94/tools/mtmd/README.md) remains in heavy development with expected breaking changes. Treat it as a comparison and portable path until quality and stability are reproduced.

### OminiX correction

OminiX snapshot [`31854a53f3e19a407f17b6f6825654449860b7e6`](https://github.com/OminiX-ai/OminiX-MLX/tree/31854a53f3e19a407f17b6f6825654449860b7e6) contains `qwen3-asr-mlx` 1.0.0 and is `MIT OR Apache-2.0`, but its [root Cargo workspace](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/Cargo.toml) has no README-claimed `ominix-api` source/member. API reuse is unverified. Its [Qwen3-ASR implementation](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/qwen3-asr-mlx/src/model.rs) performs offline transcription and independently chunks audio longer than 30 seconds; no incremental partial/timestamp API was verified. Do not let any MLX-specific assumption define NativeInfer's public architecture.

### Version correction

The Chinese source cited MLX v0.30.1 and sherpa-onnx v1.13.2. The 2026-08-08 research snapshot found MLX v0.32.0 and sherpa-onnx `v1.13.4` at `142807252687d81b40d6315f23470a1512a00de3`. These are evidence of upstream churn, not automatic dependency selections. Recheck before implementation.

## 10. Upstream Projects Already Identified

| Project | Intended role | Initial integration direction |
|---|---|---|
| `OminiX-ai/OminiX-MLX` | Rust MLX model families; API reuse unverified | Direct crate dependency; inspect immutable crate/API boundaries |
| `oxiglade/mlx-rs` | Safe Rust bindings for MLX | Direct dependency |
| `ml-explore/mlx` | MLX kernels/runtime | Official/prebuilt library first; source build when required |
| `ml-explore/mlx-c` | C API used by binding layers | Build-time or official artifact |
| `k2-fsa/sherpa-onnx` | Portable ASR/TTS, ONNX and NPU paths | Library/crate plus verified binary packages |
| `ggml-org/llama.cpp` | GGUF and portable quantized inference | Official library/executable or maintained binding |
| `QwenLM/Qwen3-ASR` | Initial model specification and weights | Upstream reference and immutable model revisions |
| `second-state/qwen3_asr_rs` | Alternative Rust ASR implementation | Comparison/benchmark only at first |
| `ollama/ollama` | Local model-management product pattern | Design reference only |

The original draft states that OminiX-MLX had already been cloned under an OpenLess app vendor path (`1-app/openless-all/app/src-tauri/vendor/ominix-mlx`). That path was not available or independently verified in the current NativeInfer workspace. Re-locate it before assuming the checkout still exists.

Initial model artifacts named in the source are:

- `mlx-community/Qwen3-ASR-0.6B-8bit`;
- `mlx-community/Qwen3-ASR-1.7B-8bit`;
- [k2 Qwen3-ASR ONNX packages](https://k2-fsa.github.io/sherpa/onnx/qwen3-asr/pretrained.html), treated as derived conversion artifacts requiring per-artifact provenance, license, and hash review rather than as an official Qwen model distribution;
- Qwen3-ASR GGUF artifacts for the llama.cpp comparison.

Upstream size and performance numbers are documented in `docs/RESEARCH.md` only as investigation leads. NativeInfer has not reproduced them.

## 11. Proposed Cargo Workspace

```text
nativeinfer/
├── Cargo.toml
├── crates/
│   ├── nativeinfer-api/
│   ├── nativeinfer-core/
│   ├── nativeinfer-hardware/
│   ├── nativeinfer-registry/
│   ├── nativeinfer-packages/
│   ├── nativeinfer-supervisor/
│   ├── nativeinfer-backend-mlx/
│   ├── nativeinfer-backend-onnx/
│   ├── nativeinfer-backend-sherpa/
│   └── nativeinfer-backend-llama/
├── manifests/
├── tests/fixtures/
└── docs/
```

This is a target dependency map, not authorization to scaffold ten empty crates. The
portable core for model/runtime manifest validation and deterministic planning now
exists; future crate splits remain conditional on backend-spike evidence proving their
dependency and failure boundaries.

## 12. Milestone Sequence

### Milestone 0: foundation and contracts

Complete the selected policy's rights-confirmation and activation prerequisites in
[ADR 0006](adr/0006-license-contribution-policy.md). Establish the Cargo workspace,
CI matrix, formatting/lint rules, threat model, dependency/license inventory, manifest
schemas, backend trait prototype, error taxonomy, versioned local protocol, and
executable conformance fixtures.

### Milestone 1: disposable backend spikes

Build minimal Qwen3-ASR runners for OminiX/MLX on Apple Silicon, WinML or selected ONNX providers on Windows, sherpa-onnx on Windows/CPU, and llama.cpp GGUF. Measure clean build time, redistributable bundle size, cold start, peak memory, real-time factor, long-audio behavior, cancellation, and crash recovery.

Exit only after evidence selects one primary path per launch platform and a tested CPU fallback.

### Milestone 2: ASR vertical slice

Build the complete lifecycle for Qwen3-ASR 0.6B and 1.7B, including plans, downloads, verification, atomic install, load/warmup, transcription, cancellation, update, unload/removal, structured health, and fallback. A clean supported machine must reach a verified transcript without developer tools.

### Milestone 3: OpenLess integration

Rewrite application-side local-model logic against NativeInfer. OpenLess renders plans and progress but no longer decides model formats or platform backends. Keep legacy ASR only as a temporary comparison/migration flag until measurable quality, latency, stability, and recovery requirements pass.

### Milestone 4: release engineering

Produce platform runtime bundles, checksums, notices, SBOMs, signing/attestation, staged channels, compatibility testing, withdrawal, and rollback.

### Milestone 5: additional families

Expand only after ASR validates the contracts: LLM generation/embeddings, VLM, TTS, OCR, then stable NPU integrations.

## 13. Decisions Already Made

- Project name: NativeInfer; repository slug: `nativeinfer`.
- Repository: public `appergb/nativeinfer`, default branch `main`.
- Implementation language for the control plane: Rust.
- First client: OpenLess; architecture remains client-independent.
- Deployment boundary: OpenLess launches NativeInfer as a standalone child service and owns the client adapter.
- First public surfaces: CLI, loopback HTTP API, and versioned readiness/health protocol; a stable embeddable Rust SDK is deferred.
- First model family: ASR, specifically Qwen3-ASR 0.6B and 1.7B.
- Core approach: integrate upstream engines, do not build a new tensor engine.
- App packaging: runtime bundles are downloaded on demand, not included in the normal installer.
- Model lifecycle and runtime lifecycle are unified at the control plane but independently versioned as artifacts.
- CPU fallback is mandatory and must be tested.
- Public inference routes should be OpenAI-compatible when semantics match; NativeInfer-specific lifecycle routes are separate.
- Downloads and updates must verify immutable artifacts and activate atomically.
- Existing OpenLess backends remain transition/comparison paths until the new ASR slice passes.
- [ADR 0006](adr/0006-license-contribution-policy.md) selects Apache-2.0 with complete,
  unmodified DCO 1.1, inbound = outbound, and no CLA, but activation is pending factual
  rights confirmation; it is not a current license grant.
- Planning documents and source comments can be English; final user summaries must be Chinese.

## 14. Decisions Not Yet Made

Do not silently choose these in a future implementation:

1. **Policy activation and rights confirmation.** [ADR 0006](adr/0006-license-contribution-policy.md)
   selects Apache-2.0/DCO 1.1/no CLA, but the root still has no `LICENSE`, `DCO.md`,
   `CONTRIBUTING.md`, or `NOTICE`; no source license grant exists. The actual rights
   holder or an authorized subject must record the factual authorization basis before
   those policy files can be activated. Do not accept or merge external implementation
   contributions before then.
2. **Repository ownership.** It currently lives under the personal account `appergb`; no organization destination has been selected.
3. **Formal trademark clearance.** Only a practical collision screen was performed.
4. **Launch certification scope.** The owner-approved target tier and planning minimum OS
   baseline are recorded in [ADR 0002](adr/0002-launch-support-tiers.md) and
   [ADR 0003](adr/0003-initial-minimum-os-baseline.md). Under the narrow delegation
   below, Main selected policy C in [ADR 0004](adr/0004-cpu-only-support-policy.md):
   within Matrix A, CPU-only formal support is limited to
   an exact CPU-only support declaration binding an immutable model revision,
   artifact format, relevant quantization, Matrix A OS/architecture, compatible
   runtime package identity, and
   manifest-declared file-or-batch support envelope. Every declaration must pass its
   own evidence gates; evidence cannot be extrapolated across those dimensions.
   [ADR 0005](adr/0005-certification-hardware-coverage.md) records Balanced only as
   a future coverage shape: M1-era 8 GB macOS 15+ boundary, M4/16 GB representative,
   independent CPU fallback, and Windows CPU-only plus exact iGPU, NPU, and dGPU
   declarations. Exact certification devices, memory classes, drivers, declaration
   records, and thresholds remain unresolved, so it cannot execute certification or
   allow, block, or determine a release decision. The baseline is not verified
   platform support or release readiness, and ADR 0004 does not authorize CPU-only
   streaming, partial-result, real-time-caption, or timestamp-experience claims.
5. **Windows primary runtime.** WinML versus explicit ONNX Runtime providers requires benchmarking and an ADR.
6. **Backend isolation.** Which adapters must run out-of-process remains a spike decision.
7. **Streaming ASR.** OminiX chunking and the observed sherpa Qwen3 offline-recognition simulation may not satisfy live-caption latency; compare a verified genuine-streaming path and the legacy C engine.
8. **Memory model.** Preflight coefficients and safety margins require measured data.
9. **Distribution and mirrors.** GitHub Releases, a separate manifest service, and regional mirrors have not been chosen.
10. **Artifact trust.** Signing/attestation technology and key ownership remain undecided.
11. **Exact inference and lifecycle API versioning and error schema.** The readiness and health baseline is decided, but the broader route families and errors remain proposals until the spike gate.
12. **Dependency pins.** Research versions are snapshots, not selections.
13. **Redistribution approval.** Source licenses do not automatically settle every model or prebuilt binary asset.
14. **Telemetry policy.** Local structured metrics are planned; any external reporting requires explicit privacy design and opt-in.

### Narrow owner delegation

When explicit A/B/C alternatives have been presented, Main may select an alternative
based on whole-platform end-to-end effect, evidence strength, maintainability, and
reversibility. This delegation does not authorize push, release, external model or
API calls, credentials, irreversible external actions, or unenumerated decisions.

## 15. Recommended Immediate Next Work

The historical portable-core acceptance has been satisfied locally: the workspace,
manifest validation, deterministic planner, and Foundation process contracts now exist.
They are not current implementation work. The evidence-based next sequence is:

1. Obtain factual rights-holder or authorization evidence needed to activate the selected
   Apache-2.0/DCO 1.1/no-CLA policy. Keep local crates marked `publish = false`; do not
   distribute or accept/merge external implementation contributions before activation.
2. Push for review and observe the locked Linux/macOS/Windows CI matrix. Fix actual
   cross-platform failures if they occur; Milestone 0 remains incomplete until a green
   matrix is observed.
3. Complete remaining Milestone 0 evidence without treating it as implemented: a
   dependency/license inventory, threat model, supported platform matrix, and the
   outstanding lifecycle/inference API decisions.
4. Define ASR quality and performance fixtures plus a reproducible backend-spike
   measurement protocol before comparing implementations.
5. Run disposable Qwen3-ASR spikes for MLX/OminiX on Apple Silicon, Windows WinML and
   ONNX Runtime options, sherpa-onnx on CPU/Windows, and a llama.cpp comparison. Keep
   spike work isolated from the production package manager and ASR vertical slice.
6. Record the measured primary and fallback choice, backend-isolation, artifact-trust,
   and API decisions in ADRs before starting a production package manager or ASR
   vertical slice. Do not infer benchmark results until the spikes produce evidence.

### DeepSeek external-validation recovery evidence (2026-08-08)

Public evidence resolves the exact hosted API identity without authorizing a
request: the official [2026-07-31 change log](https://api-docs.deepseek.com/updates/)
and [Models & Pricing table](https://api-docs.deepseek.com/quick_start/pricing/)
map API selector `deepseek-v4-flash` to **DeepSeek-V4-Flash-0731**. This is a
public beta, not a stable release. The official [Thinking Mode guide](https://api-docs.deepseek.com/guides/thinking_mode/)
shows Flash `reasoning_effort=max` has actual effort `max` when thinking is
enabled. The selector is not a checkpoint identifier: the versioned public
checkpoint is [`deepseek-ai/DeepSeek-V4-Flash-0731`](https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash-0731),
which must be revision-pinned for reproducible local-weight work; the unversioned
repository is preview and cannot substitute.

Static local TUI evidence is limited to capability surface: it reports version
0.8.24 with a short commit matching public
[`v0.8.24`](https://github.com/Hmbown/DeepSeek-TUI/tree/v0.8.24), whose static
help/config evidence supports an explicit `exec --model` override and
`reasoning_effort = "max"`. It does not prove a release-asset checksum or binary
supply-chain identity, the selected provider or endpoint, credential
rotation/source, precedence against inherited environment, actual request fields,
model resolution, or a successful request.

Do not start external validation. First require owner-confirmed rotated
credentials and an authorized official provider route; then satisfy every
Validator and Main acceptance gate, create a fresh secret-scanned read-only
snapshot, keep the model selection explicit, verify no automatic or Pro route,
and record only non-secret effective evidence. DeepSeek V4-Pro/preview remains
prohibited. Remote CI also remains unobserved; the three-OS workflow has not
been pushed or observed green.

The historical compatibility names `deepseek-chat` and `deepseek-reasoner` are not
acceptable as exact identity or selection for this gate. A future run must use
explicit `deepseek-v4-flash`; this does not infer or claim what either legacy name
currently resolves to.

## 16. Verification Already Performed

For the initial repository creation:

- every required documentation file existed and was non-empty;
- the generated repository documents contained no untranslated Chinese text;
- `git diff --cached --check` passed after fixing one Markdown trailing-space issue;
- the staged diff was scanned for credential-assignment patterns;
- the initial commit completed successfully;
- the local and remote commit hashes matched exactly;
- GitHub reported the repository as public with `main` as default;
- the remote root contained `.gitignore`, `AGENTS.md`, `README.md`, and `docs/`;
- the working tree was clean after publishing.

At the time of this initial-repository verification, no Rust build, test, lint, or
benchmark was run because the Cargo workspace and implementation did not yet exist.
That historical result does not describe the current Foundation. The current local
evidence is summarized in Section 2.1: locked Cargo verification using the external
target directory reports 51 workspace tests: 20 core contracts (12 manifest + 8
planner), 19 service library tests, and 12 real-process contract tests. It reuses the
final reviewer's 51/51 local evidence for the earlier and final corrective commits
listed there. Ignored local developer reports are working evidence, not durable
repository artifacts. The current evidence remains local macOS/arm64 only; do not
claim a GitHub three-OS green result, cross-platform verification, release readiness,
or external validation.

## 17. Current Repository Files

- `README.md`: public entry point and short product statement.
- `AGENTS.md`: repository-specific contribution, testing, Git, and security rules.
- `docs/HANDOFF.md`: this Compact and agent recovery document.
- `docs/VISION.md`: detailed product purpose, goals, non-goals, principles, and success criteria.
- `docs/ARCHITECTURE.md`: initial component model, APIs, manifests, packaging, backend strategy, security, and open architecture questions.
- `docs/RESEARCH.md`: dated web research, primary sources, ecosystem corrections, upstream integration table, and naming result.
- `docs/ROADMAP.md`: milestone sequence, acceptance evidence, risk table, and definition of model support.
- `docs/adr/0006-license-contribution-policy.md`: selected future Apache-2.0/DCO 1.1/no-CLA
  policy and its rights-confirmation, non-grant, contribution, publishing, notice, and
  artifact-review boundaries.
- `.gitignore`: excludes Rust output, local secrets/logs, downloaded models/runtimes, common model formats, and editor state.

## 18. Compact-Core Summary

If only one section survives the next compression, preserve this:

- Build **NativeInfer**, a Rust control plane for local multimodal inference; do not build new inference kernels.
- OpenLess is the first client and launches NativeInfer as a standalone service; the CLI/API remain client-independent, while a public embeddable Rust SDK is deferred.
- The repository is public at `https://github.com/appergb/nativeinfer`; run Git commands from the repository root.
- The original Chinese source remains in the parent workspace outside this Git repository.
- The first vertical slice is Qwen3-ASR 0.6B/1.7B with Apple Silicon MLX/OminiX, a Windows path selected after WinML/ONNX comparison, and a real CPU fallback.
- Core components are API facade, registry/resolver, hardware-memory planner, package manager, runtime supervisor, and thin backend adapters.
- Model artifacts and executable runtime bundles are independently versioned, verified, staged, atomically activated, and rollback-capable.
- OpenAI-compatible inference routes coexist with `/nativeinfer/v1/` lifecycle and hardware-management routes.
- Current research corrects the original draft: the OminiX snapshot has no `ominix-api` source/member, so API reuse is unverified; MLX now advertises Linux CPU/CUDA packages; DirectML is in sustained engineering and WinML must be evaluated.
- llama.cpp's observed `libmtmd` boundary is heavy development with expected breaking changes; sherpa Qwen3-ASR is an offline path whose VAD example simulates streaming by repeated offline recognition.
- Never treat upstream performance numbers as verified NativeInfer results.
- Apache-2.0/DCO 1.1/no CLA is selected by ADR 0006 but not activated. The root has no
  policy files and no source license grant: public visibility alone does not make reuse
  legally open-source, and external implementation contributions must not be accepted
  or merged pending factual rights confirmation.
- Other open decisions include repository ownership, Windows runtime, process isolation, streaming, memory coefficients, signing, distribution, API schema, telemetry, dependency pins, and redistribution rights.
- Next: obtain the factual rights confirmation required to activate the selected policy;
  push and observe the locked Linux/macOS/Windows CI matrix, keeping Milestone 0
  incomplete until it is green; then run isolated Qwen3-ASR backend spikes before a
  production package manager or ASR vertical slice.
- The user permits English reasoning and repository docs but requires every final summary in Chinese.
