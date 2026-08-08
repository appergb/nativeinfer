# NativeInfer

**One local runtime for every model family and the hardware already in the machine.**

NativeInfer is a backend-neutral, standalone Rust service foundation for local AI
inference. The locally implemented Foundation provides a CLI, a versioned loopback
readiness handshake, and `GET /nativeinfer/v1/health`; future work will add model
discovery, download, loading, inference, and removal through maintained backends such
as MLX, ONNX Runtime, sherpa-onnx, and llama.cpp.

The first consumer is the OpenLess desktop app. OpenLess launches NativeInfer as a child service and adapts to its client contract. The service remains useful to any local client that needs private, offline-capable ASR, LLM, VLM, TTS, or OCR inference.

> **Status:** the portable Foundation is locally implemented and locally verified on
> macOS/arm64. It is not yet cross-platform verified: the three-OS CI gate has not
> been observed green. No inference backend, transcription flow, public Rust SDK, or
> OpenLess integration is implemented or selected.

## Foundation Service Contract

`nativeinfer serve --bind <loopback-address> --data-dir <path>` accepts loopback
addresses only. On successful startup it emits exactly one versioned readiness JSON
record to stdout only after its signal-registration barrier completes and the maintained
server is actually listening and active; the launcher then immediately confirms health.
Pre-ready shutdown emits no readiness. Normal service logs and errors use stderr.
The initial HTTP/1-only listener exposes only `GET /nativeinfer/v1/health`, which
returns its versioned ready status. The listener applies a two-second HTTP header/idle
deadline and a two-second post-signal graceful-draining deadline.
`MAX_ACTIVE_CONNECTIONS = 32` is a hard accepted-stream cap: a permit is acquired
before `accept`, and dropping the stream releases it; it does not give health traffic
priority. Startup registration or listening failures uniformly shut down, abort, and
await started tasks, release the listener, and retain the in-process root error source.

The core planner has a total deterministic ordering and the manifest package contract
requires portable filenames. Final local verification reports 51 workspace tests:
20 core contracts (12 manifest + 8 planner), 19 service library tests, and 12
real-process contract tests. Earlier evidence commits `4d63ec7`, `e1a546d`,
`0113614`, and `bd0c103` remain relevant; final corrective commits are `93cf903`
(Service readiness/shutdown serialization), `622d48b` (portable artifact identities),
and `bb67687` (server-first simultaneous-ready handling and untracking the internal
report). This reuses the final reviewer's 51/51 local evidence. Windows runtime signal
behavior was not executed locally.

The repository contains a locked three-OS GitHub Actions gate for Linux, macOS, and
Windows, but it has not been pushed and no remote run is claimed here. Local macOS/arm64
verification uses an external `/tmp/nativeinfer-integrated-fix-*` Cargo target directory
because this workspace's parent path
contains `:`, which can break Cargo runtime-loader lookup when build artifacts live
under the repository path.
The three-OS CI gate has not been observed green.

## Why NativeInfer

Local AI is fragmented by model format, modality, operating system, and accelerator. NativeInfer owns the stable product layer—API contracts, hardware selection, runtime packages, model lifecycle, memory-aware fallback, and app integration—while reusing upstream inference kernels and model implementations.

## Planning Documents

- [Project Handoff and Compact Recovery](docs/HANDOFF.md)
- [Project Context](docs/PROJECT_CONTEXT.md)
- [Long-Term Development Plan](docs/LONG_TERM_PLAN.md)
- [Vision and Product Goals](docs/VISION.md)
- [Initial Architecture](docs/ARCHITECTURE.md)
- [Accepted Architecture Decisions](docs/adr/)
- [License and Contribution Policy](docs/adr/0006-license-contribution-policy.md)
- [Initial Launch Support Tiers](docs/adr/0002-launch-support-tiers.md)
- [Research Background](docs/RESEARCH.md)
- [Delivery Roadmap](docs/ROADMAP.md)
- [Contributor Guidelines](AGENTS.md)

## Engineering Principles

1. Integrate proven upstream projects; do not rename and rewrite them.
2. Keep CPU execution complete and testable, not a neglected emergency path.
3. Download runtime bundles only when a user enables local inference.
4. Keep public APIs independent of model format and hardware backend.
5. Treat memory limits, artifact integrity, licensing, and rollback as product requirements.
6. Keep OpenLess integration on the client side; NativeInfer exposes a standalone process contract.

## Planned First Vertical Slice

The first end-to-end release targets Qwen3-ASR 0.6B and 1.7B: MLX on Apple Silicon, ONNX Runtime or WinML on Windows, a portable CPU fallback, model download and verification, memory-aware selection, and an OpenAI-compatible transcription endpoint.

Apache-2.0 with DCO 1.1, inbound = outbound, and no CLA is selected in
[ADR 0006](docs/adr/0006-license-contribution-policy.md), but it is not activated:
the root has no `LICENSE`, `DCO.md`, `CONTRIBUTING.md`, or `NOTICE`, and no source
license grant exists yet. Until the actual rights holder or an authorized subject
records the factual authorization basis and activates that policy, do not accept or
merge external implementation contributions. Model weights, runtimes, and converted
artifacts remain subject to independent review.
