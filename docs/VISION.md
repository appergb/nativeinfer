# NativeInfer Vision and Product Goals

> Status: planning document<br>
> Last researched: 2026-08-08

## The Name

**NativeInfer** combines the two promises the project must keep:

- **Native**: inference runs locally and uses the operating system's best available CPU, GPU, or NPU path.
- **Infer**: this is a model runtime, not a training framework, hosted API broker, or model vendor.

The short description is: **one local runtime for every model family and the hardware already in the machine.** The repository slug is `nativeinfer`.

## Executive Summary

NativeInfer will be an open-source, cross-platform standalone Rust service for local model inference. It gives applications one process, CLI, and loopback HTTP contract to discover, download, validate, load, run, unload, and remove models across ASR, LLM, VLM, TTS, OCR, and future modalities.

The runtime does not attempt to replace MLX, ONNX Runtime, sherpa-onnx, llama.cpp, tokenizers, or existing model implementations. It is the product and orchestration layer around them: a stable API, platform-specific runtime packaging, hardware and memory planning, model lifecycle management, process isolation, fallback, and application integration.

OpenLess is the first client, but NativeInfer must not contain OpenLess UI assumptions. OpenLess owns the launcher and client adapter; any local application can launch and connect to the same service contract. A stable in-process Rust API is not part of the first-release promise.

## The Problem

Local inference currently forces applications to understand too many moving parts:

- one model may be published as safetensors, GGUF, and ONNX, each with different loaders and quantization choices;
- Apple Silicon, Windows GPUs, Linux CUDA systems, and CPU-only machines favor different runtimes;
- ASR, text generation, vision-language input, speech synthesis, and OCR expose different lifecycle and streaming behavior;
- model weights and runtime libraries are large, version-sensitive, and licensed independently;
- a load that succeeds on one machine can exhaust unified memory or VRAM on another;
- users expect the simple flow established by local-model products: choose a model, download it, and run it.

Embedding every backend directly into an application duplicates model management, leaks platform details into UI code, increases installer size, and makes fallback behavior inconsistent. NativeInfer creates one boundary around that complexity.

## Product Vision

A client asks NativeInfer for a capability, not a backend. NativeInfer then:

1. inspects the operating system, architecture, accelerator, driver/runtime availability, free disk, and usable memory;
2. resolves a compatible model artifact and runtime package from a signed manifest;
3. explains the download size and expected memory class before transfer;
4. downloads, resumes, verifies, and atomically installs the required artifacts;
5. selects the best supported backend and a safe quantization level;
6. starts inference behind one versioned local API;
7. reports actual memory use, health, progress, and fallback decisions;
8. recovers through a defined fallback ladder when acceleration fails.

“Every model” is an architectural direction, not a claim that every checkpoint works on day one. A model is supported when a maintained adapter, manifest, compatibility test, and documented quality/performance envelope exist.

## Engineering Principle: Integration First

If a mature implementation exists, NativeInfer should call or package it. Rewriting upstream code under a new name is explicitly out of scope.

Preferred integration order:

1. official prebuilt library or executable;
2. maintained Rust crate or safe binding;
3. build-time integration of the official source;
4. a small, documented downstream patch only when platform integration requires it.

NativeInfer should write only the smallest missing layer: stable contracts, backend selection, package assembly, model metadata, resource policy, supervision, and client integration. Forks must have a concrete reason, an upstreaming plan, and a tracked divergence cost.

## Product Goals

### Cross-platform runtime packages

- Support macOS, Windows, and Linux from one Rust control plane.
- Keep the application installer small by downloading backend runtime bundles only when local inference is enabled.
- Package each operating system, architecture, backend, and version combination independently.
- Make upgrades transactional and retain a known-good version for rollback.

### Hardware-aware execution

- Prefer platform acceleration when it is installed, compatible, and likely to fit.
- Preserve a complete CPU path for unsupported devices, driver failures, and memory pressure.
- Estimate memory before download and load, then replace estimates with measured runtime data.
- Apply a visible fallback ladder: lower quantization or smaller model, alternate backend, then CPU.

### One model lifecycle

- Give all modalities the same discovery, install, list, load, health, unload, update, and remove operations.
- Track model revision, file hashes, license, format, quantization, supported modalities, context or audio limits, and backend compatibility.
- Share downloaded files safely when multiple backends can use the same artifact.

### Stable client contract

- Provide OpenAI-compatible inference routes where semantics genuinely match.
- Add a small NativeInfer management API for downloads, hardware plans, package state, and detailed health.
- Provide a versioned CLI, machine-readable readiness event, and loopback HTTP API over one application behavior model.
- Keep internal Rust crates reusable without treating them as a stable public embedding SDK.

### Extensible model families

- Deliver ASR first with Qwen3-ASR 0.6B and 1.7B.
- Add LLM, VLM, TTS, and OCR through the same adapter and manifest contracts.
- Add NPU paths only after the relevant ecosystem exposes stable, testable runtimes.

## Non-goals

NativeInfer will not initially:

- train, fine-tune, or evaluate foundation models;
- implement matrix kernels, quantization formats, tokenizers, or safetensors/GGUF/ONNX parsers from scratch;
- operate a hosted inference service or create a proprietary model distribution network;
- silently download executable code from untrusted model repositories;
- promise identical performance or bit-for-bit output across different backends;
- bundle every runtime and model in the OpenLess installer.

## First Release Experience

The first vertical slice is ASR. A user chooses Qwen3-ASR 0.6B or 1.7B. NativeInfer shows download size, estimated working memory, likely backend, and a smaller recommendation when the requested model is unsafe. It downloads the runtime and weight package, verifies both, transcribes through `POST /v1/audio/transcriptions`, exposes progress and cancellation, and falls back predictably if acceleration fails.

The old OpenLess local ASR integrations remain a comparison and transition path until the new flow meets quality, latency, stability, and recovery criteria. The application integration should then be rewritten against NativeInfer rather than preserving parallel backend logic indefinitely.

OpenLess starts NativeInfer as a child process, reads its machine-readable readiness event, verifies `GET /nativeinfer/v1/health`, and owns app-level restart and shutdown. NativeInfer initially rejects non-loopback listeners.

## Success Criteria

NativeInfer succeeds when:

- OpenLess contains no model-format or accelerator-specific decision logic;
- a fresh supported machine can move from no runtime to a verified transcription through one user action;
- the same client request works across each separately approved and verified platform
  and fallback path;
- memory and compatibility failures return actionable explanations instead of crashes;
- runtime and model updates can fail without corrupting the last working installation;
- adding a model family requires an adapter and manifests, not a new application architecture;
- third-party code, patches, artifacts, and licenses remain traceable.

## Governance Decisions Still Required

Before implementation distribution begins, the selected Apache-2.0/DCO 1.1/no-CLA
policy in [ADR 0006](adr/0006-license-contribution-policy.md) must receive factual
rights confirmation and operational activation; it is not a current license grant or
distribution approval. The project must also apply the target tier in
[ADR 0002](adr/0002-launch-support-tiers.md) and the planning minimum OS baseline in
[ADR 0003](adr/0003-initial-minimum-os-baseline.md), define certification devices,
publish a dependency license policy, and decide whether official releases will be
signed with GitHub artifact attestations, Sigstore, or another verifiable mechanism.
