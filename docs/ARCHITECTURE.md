# Initial Architecture

> This is a hypothesis to validate through the ASR vertical slice, not a frozen design.

## System Boundary

NativeInfer is a standalone local service that separates its Rust control plane from backend-specific inference. OpenLess or another client owns process launch and client adaptation. Backends may be Rust crates, C/C++ libraries, or supervised executables, provided they implement the same lifecycle and inference contracts.

```mermaid
flowchart LR
    Client["OpenLess launcher or another client"] --> Process["nativeinfer process"]
    Process --> API["CLI and loopback HTTP adapters"]
    API --> Registry["Model registry and resolver"]
    API --> Planner["Hardware and memory planner"]
    Registry --> Packages["Package manager"]
    Planner --> Supervisor["Runtime supervisor"]
    Packages --> Supervisor
    Supervisor --> MLX["MLX / OminiX"]
    Supervisor --> ORT["ONNX Runtime / WinML"]
    Supervisor --> Sherpa["sherpa-onnx"]
    Supervisor --> Llama["llama.cpp"]
    MLX --> Hardware["CPU / GPU / NPU"]
    ORT --> Hardware
    Sherpa --> Hardware
    Llama --> Hardware
```

## Core Components

### API gateway

Owns request validation, streaming transport, cancellation, error normalization, and API-version negotiation. OpenAI-compatible routes are compatibility surfaces, not an excuse to hide capabilities that do not map cleanly.

The initial launcher starts `nativeinfer serve --bind 127.0.0.1:0 --data-dir <path>`. NativeInfer emits one versioned JSON readiness event to stdout only after binding; logs go to stderr. The launcher then polls `GET /nativeinfer/v1/health`. Process shutdown uses the operating-system process handle rather than an unauthenticated HTTP shutdown route.

Initial inference routes:

- `GET /v1/models`
- `POST /v1/audio/transcriptions`
- later: `/v1/responses`, `/v1/chat/completions`, `/v1/embeddings`, and `/v1/audio/speech`

Native management routes should live under `/nativeinfer/v1/` and cover catalog search, install plans, download progress, load/unload, package health, hardware inventory, and removal. Destructive operations must identify the exact model revision and shared files affected.

### Model registry and resolver

Resolves a capability request into an immutable model artifact plus compatible backend package. A manifest should include:

- stable model ID, upstream repository, revision, and license;
- modality, architecture, format, quantization, languages, and limits;
- file sizes and cryptographic hashes;
- compatible operating systems, architectures, backends, and minimum versions;
- expected memory class and optional measured profiles;
- required tokenizer, projector, vocabulary, or preprocessing assets.

Manifests should be reviewable text committed to a release repository. Runtime code must not trust arbitrary executable hooks from model repositories.

### Package manager

Downloads runtime bundles and model snapshots with resume, progress, cancellation, verification, and atomic activation. It should use a content-addressed store internally so identical files are not duplicated, while presenting human-readable installed-model records.

An installation writes to a staging directory, validates every file, then switches a small active-version pointer. Failed updates leave the previous active package untouched. Removal uses reference counts so shared artifacts are not deleted prematurely.

### Hardware and memory planner

Hardware discovery records OS and architecture, CPU features, system and available memory, accelerator identities, driver/runtime versions, and free disk. Planning is conservative because model-file size is not total working memory: caches, temporary buffers, audio features, context, and backend overhead matter.

Each backend should return a ranked plan with a confidence level and reasons. After load, NativeInfer records actual peak and steady-state memory by hardware fingerprint. These measurements improve later recommendations but never replace hard safety checks.

Suggested fallback order:

1. requested model and preferred accelerator;
2. lower-memory quantization of the same model;
3. smaller model in the same family;
4. alternate compatible backend;
5. CPU backend;
6. fail with required-versus-available memory and a concrete next action.

Fallback must never silently change a model when the caller requires an exact model ID.

### Runtime supervisor

Backends can fail through native-library crashes, incompatible drivers, corrupt artifacts, or out-of-memory termination. The NativeInfer service already isolates OpenLess from those failures. Running selected high-risk backends in additional child processes may create a second recoverable boundary and permit independent upgrades; the spike must decide which adapters justify it.

The supervisor owns startup deadlines, readiness checks, request cancellation, graceful unload, crash reporting, restart budgets, and version rollback. It must distinguish a backend crash from a model-quality error or invalid request.

## Backend Strategy

| Target | Preferred path | Supporting path | Current planning note |
|---|---|---|---|
| Apple Silicon | MLX through maintained Rust bindings and OminiX model crates | llama.cpp or CPU | Validate prebuilt versus source-built MLX packages, unified-memory reporting, and OS compatibility. |
| Windows | ONNX Runtime through WinML or selected execution providers | sherpa-onnx, llama.cpp, CPU | DirectML remains supported but is in sustained engineering; compare WinML before committing to a packaging contract. |
| Linux | ONNX Runtime, llama.cpp, CUDA-capable packages where justified | CPU | MLX now advertises Linux CPU and CUDA packages, but NativeInfer should benchmark maturity before choosing it as a primary path. |
| Speech-specific | sherpa-onnx | MLX/OminiX, llama.cpp | Strong portability and language bindings make it useful for ASR/TTS and fallback. |
| Portable GGUF | llama.cpp | CPU or platform GPU offload | Snapshot [`69bf6437914596fbbc4caf09a7ac16f2acdd1a94`](https://github.com/ggml-org/llama.cpp/blob/69bf6437914596fbbc4caf09a7ac16f2acdd1a94/docs/multimodal.md) lists Qwen3-ASR models; [`libmtmd`](https://github.com/ggml-org/llama.cpp/blob/69bf6437914596fbbc4caf09a7ac16f2acdd1a94/tools/mtmd/README.md) remains in heavy development with expected breaking changes. |

Backends implement a narrow trait family: capability probe, model validation, load, infer/stream, cancel, metrics, and unload. NativeInfer should not force unlike modalities into one giant request structure; common lifecycle contracts can coexist with modality-specific inference types.

## Proposed Cargo Workspace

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

The exact crate split should follow dependency boundaries discovered during the spike. Avoid creating empty crates before a real interface needs isolation.

## Runtime Bundle Contract

A runtime bundle should be immutable and identified by backend, version, platform, architecture, accelerator variant, and build provenance. It contains only redistributable artifacts plus:

- a machine-readable manifest and checksums;
- license and notice files;
- minimum OS/driver/runtime requirements;
- a backend protocol version;
- a health-check command;
- build source revisions and patch references.

The OpenLess app downloads bundles from NativeInfer releases or a configured mirror. It should not need a compiler, Python environment, CUDA toolkit, or administrator access for the normal supported path.

## Security and Privacy

- Accept only loopback listeners in the first release and reject non-loopback configuration.
- Require a future security ADR and authentication design before enabling any LAN or remote listener.
- Treat model metadata and archives as untrusted input; prevent path traversal, decompression bombs, and manifest substitution.
- Verify hashes before activation and record provenance for every executable artifact.
- Never execute model-repository Python code or `trust_remote_code` implicitly.
- Redact tokens, prompts, audio paths, and personal content from default logs.
- Apply download quotas and disk-space reservations before starting large transfers.

## Observability

Expose structured events for planning, download, verification, load, warmup, inference, cancellation, fallback, and unload. Useful measurements include time to ready, time to first token or transcript segment, throughput, real-time factor, peak memory, backend/device selected, queue time, and fallback reason. Performance claims must retain the device, OS, runtime revision, model revision, quantization, input shape, and benchmark command.

## Architecture Questions for the Spike

1. Can OminiX model crates be reused without coupling the control plane to MLX-only assumptions? API reuse is unverified because snapshot [`31854a53f3e19a407f17b6f6825654449860b7e6`](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/Cargo.toml) contains no `ominix-api` source/member.
2. Is a process boundary required for every backend, or only native runtimes with crash risk?
3. Should Windows use WinML's dynamic provider selection or package explicit ONNX Runtime execution-provider variants?
4. How accurately can preflight memory be estimated before backend load?
5. Which ASR path can provide genuine low-latency streaming, not only chunked non-streaming transcription? [OminiX's observed Qwen3-ASR path](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/qwen3-asr-mlx/src/model.rs) is offline and chunks audio longer than 30 seconds; sherpa's observed Qwen3-ASR `OfflineRecognizer` [VAD example](https://github.com/k2-fsa/sherpa-onnx/blob/142807252687d81b40d6315f23470a1512a00de3/rust-api-examples/examples/qwen3_asr_simulate_streaming_microphone.rs) simulates streaming by repeated offline recognition, so neither is proven genuine streaming.
6. Which artifacts can legally be redistributed in prebuilt runtime bundles?
