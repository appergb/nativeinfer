# NativeInfer

**One local runtime for every model family and the hardware already in the machine.**

NativeInfer is a planned open-source, standalone Rust service for local AI inference. It will present one stable CLI and loopback HTTP API for model discovery, download, loading, inference, and removal while delegating computation to mature backends such as MLX, ONNX Runtime, sherpa-onnx, and llama.cpp.

The first consumer is the OpenLess desktop app. OpenLess launches NativeInfer as a child service and adapts to its client contract. The service remains useful to any local client that needs private, offline-capable ASR, LLM, VLM, TTS, or OCR inference.

> **Status:** foundation implementation is starting. No inference backend is implemented or selected yet.

## Why NativeInfer

Local AI is fragmented by model format, modality, operating system, and accelerator. NativeInfer owns the stable product layer—API contracts, hardware selection, runtime packages, model lifecycle, memory-aware fallback, and app integration—while reusing upstream inference kernels and model implementations.

## Planning Documents

- [Project Handoff and Compact Recovery](docs/HANDOFF.md)
- [Project Context](docs/PROJECT_CONTEXT.md)
- [Long-Term Development Plan](docs/LONG_TERM_PLAN.md)
- [Vision and Product Goals](docs/VISION.md)
- [Initial Architecture](docs/ARCHITECTURE.md)
- [Accepted Architecture Decisions](docs/adr/)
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

No project license has been selected yet. Add one before accepting or distributing implementation contributions.
