# Delivery Roadmap

The roadmap is milestone-driven. Dates should be added only after the initial backend spikes establish build, packaging, and benchmark cost.

## Milestone 0: Repository and Contracts

Deliver the minimal Cargo workspace, CI matrix, formatting and lint policy, dependency and license inventory, threat model, model-manifest schema, execution-plan contracts, error taxonomy, standalone CLI process, readiness handshake, health route, and versioned local protocol.

**Status: in progress, not complete.** The portable Foundation and locked three-OS CI
definition are locally implemented, but the Linux/macOS/Windows matrix has not yet
been observed green. The selected Apache-2.0/DCO 1.1/no-CLA policy remains inactive
pending factual rights confirmation; a dependency/license inventory and a threat model
remain owner work. This roadmap must not treat local macOS/arm64 verification as
cross-platform or release evidence.

Exit criteria:

- macOS, Windows, and Linux CI build the portable control-plane crates;
- a fixture manifest can be parsed, validated, and rejected on bad hashes or incompatible platforms;
- API and backend contracts have executable conformance tests;
- the binary starts on loopback, emits parseable readiness, answers health, and rejects non-loopback binding;
- the selected policy in [ADR 0006](adr/0006-license-contribution-policy.md) has its
  rights-confirmation and operational activation prerequisites independently met.

Until every criterion is evidenced, including an observed green three-OS CI matrix,
Milestone 0 remains incomplete. No later milestone is complete.

## Milestone 1: Backend Spikes

Build minimal, disposable Qwen3-ASR runners for:

1. OminiX/MLX on Apple Silicon;
2. ONNX Runtime via WinML or selected execution providers on Windows;
3. sherpa-onnx on Windows and CPU;
4. llama.cpp GGUF as a portable comparison.

Measure clean build time, redistributable package size, cold start, peak memory, real-time factor, long-audio behavior, cancellation, and failure recovery. Compare source builds with official prebuilt artifacts. Record the exact revision and build provenance.

Exit criteria: choose one primary path per launch platform and one tested CPU fallback using reproduced evidence.

## Milestone 2: ASR Vertical Slice

Implement the end-to-end lifecycle for Qwen3-ASR 0.6B and 1.7B:

- catalog and compatibility resolution;
- preflight disk and memory plan;
- resumable download with progress and cancellation;
- checksum verification and atomic install;
- load, warmup, transcription, unload, update, and removal;
- OpenAI-compatible `POST /v1/audio/transcriptions`;
- structured health, error, metrics, and fallback events.

Exit criteria:

- a clean supported machine completes download-to-transcript without developer tools;
- corrupt or interrupted downloads never become active;
- an accelerator-load failure reaches a documented fallback or actionable error;
- repeated load/unload cycles do not show unbounded memory growth;
- test fixtures cover supported languages, silence, invalid media, long audio, cancellation, and out-of-memory simulation.

## Milestone 3: OpenLess Integration

Replace application-owned model and backend decisions with an OpenLess-owned NativeInfer launcher/client adapter. OpenLess should start and stop the standalone process, render plans and progress, and never infer backend state itself. Keep the old local ASR path behind a temporary migration flag until comparison tests pass.

Exit criteria:

- the normal app installer does not contain large backend runtimes;
- model download, update, repair, and removal work from the UI;
- application restart and engine restart recover installed state;
- privacy-sensitive logs are redacted by default;
- the migration flag can be removed without losing a supported fallback.

## Milestone 4: Release Engineering

Automate per-platform runtime bundles, checksums, license notices, software bills of materials, signing/attestation, staged channels, rollback, and compatibility tests against supported OS versions.

Exit criteria: a failed or withdrawn release can be blocked remotely and rolled back without deleting user models or requiring an app update.

## Milestone 5: Additional Model Families

Add families in this order only after ASR proves the contracts:

1. LLM generation and embeddings;
2. VLM image input;
3. TTS, including streaming where upstream support is mature;
4. OCR and document-oriented models;
5. additional NPU backends based on stable platform APIs.

Each family needs manifest metadata, a maintained backend adapter, API conformance tests, representative quality fixtures, resource profiles, and documented limitations.

## Acceptance Matrix

| Area | Required evidence |
|---|---|
| Compatibility | OS, architecture, accelerator, backend, model format, and quantization matrix |
| Correctness | Golden fixtures and backend comparison with documented tolerances |
| Performance | Reproducible cold start, throughput/real-time factor, and memory results |
| Reliability | Interrupted download, corrupt archive, crash, timeout, cancellation, and rollback tests |
| Security | Hash verification, archive traversal tests, loopback defaults, auth for remote binding, secret redaction |
| Licensing | Source revision, binary provenance, license/notice bundle, redistribution approval |
| UX | Accurate size/resource plan, progress, cancellation, repair, removal, and actionable errors |

## Risks and Required Decisions

| Risk or decision | Why it matters | Next action |
|---|---|---|
| WinML versus DirectML packaging | DirectML is maintained but no longer Microsoft's primary new-development path | Benchmark and package both in Milestone 1; record an ADR. |
| OminiX API reuse | Snapshot [`31854a53f3e19a407f17b6f6825654449860b7e6`](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/Cargo.toml) has no `ominix-api` source/member, so API reuse is unverified | Inspect the exact selected tree; adopt only backend-neutral pieces if an API source is verified. |
| True streaming ASR | [OminiX](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/qwen3-asr-mlx/src/model.rs) chunks offline transcription and the observed sherpa Qwen3 `OfflineRecognizer` [VAD example](https://github.com/k2-fsa/sherpa-onnx/blob/142807252687d81b40d6315f23470a1512a00de3/rust-api-examples/examples/qwen3_asr_simulate_streaming_microphone.rs) simulates streaming by repeated offline recognition | Define latency targets and compare a verified genuine-streaming implementation with chunked/offline paths and the legacy engine. |
| Memory prediction | File size alone underestimates caches and temporary buffers | Start conservative, measure actual peaks, and maintain per-device profiles. |
| Native dependency crashes | A library crash can terminate the host app | Validate process isolation and restart budgets. |
| Runtime bundle size | CUDA and execution-provider variants can be very large | Split bundles by hardware and download on demand. |
| Upstream churn | MLX, OminiX, sherpa-onnx, and llama.cpp change quickly | Pin revisions, run scheduled compatibility tests, and budget upgrade work. |
| Redistribution rights | Source licenses do not automatically settle every binary/model asset | Review each release artifact and ship complete notices/SBOMs. |
| Model quality drift | Different formats and quantizations can change output | Maintain cross-backend fixtures and explicit quality tolerances. |

## Definition of Done for a Supported Model

A model is supported only when its immutable manifest is published, downloads are verified, at least one accelerated plan and the declared fallback are tested, API behavior has conformance coverage, resource requirements are documented, licenses and notices are complete, and known limitations appear in user-facing metadata. A successful local experiment alone is not support.
