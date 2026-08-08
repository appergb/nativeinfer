# Initial Research Background

> Research snapshot: 2026-08-08. Upstream projects move quickly; verify versions and redistribution terms before implementation or release.

## What the Current Ecosystem Shows

Local inference already has strong kernels and model implementations. The missing layer for OpenLess is a controlled, cross-platform product boundary around them.

- [MLX](https://github.com/ml-explore/mlx) provides lazy computation, dynamic graphs, CPU/GPU execution, and unified memory. Its current installation guidance also lists Linux CPU and CUDA packages, so it is no longer useful to describe MLX as strictly macOS-only. Apple Silicon remains its clearest first target for NativeInfer.
- [ONNX Runtime execution providers](https://onnxruntime.ai/docs/execution-providers/) give one API over CPU, CUDA, TensorRT, DirectML, OpenVINO, QNN, and other accelerators. Provider priority and partial graph assignment fit NativeInfer's fallback model.
- Microsoft's [DirectML provider documentation](https://onnxruntime.ai/docs/execution-providers/DirectML-ExecutionProvider.html) now says DirectML is in sustained engineering and points new Windows development toward WinML. The Windows spike must compare WinML with a directly packaged DirectML provider rather than treating the older choice as settled.
- [llama.cpp](https://github.com/ggml-org/llama.cpp) provides portable quantized CPU/GPU inference, prebuilt binaries, direct Hugging Face downloads, and an OpenAI-compatible server. Snapshot [`69bf6437914596fbbc4caf09a7ac16f2acdd1a94`](https://github.com/ggml-org/llama.cpp/blob/69bf6437914596fbbc4caf09a7ac16f2acdd1a94/docs/multimodal.md) lists Qwen3-ASR models; its [`libmtmd` documentation](https://github.com/ggml-org/llama.cpp/blob/69bf6437914596fbbc4caf09a7ac16f2acdd1a94/tools/mtmd/README.md) says `libmtmd` remains in heavy development with expected breaking changes. That is the observed stability boundary, not a NativeInfer support claim.
- [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) snapshot [`142807252687d81b40d6315f23470a1512a00de3`](https://github.com/k2-fsa/sherpa-onnx/blob/142807252687d81b40d6315f23470a1512a00de3/rust-api-examples/examples/qwen3_asr.rs), observed as `v1.13.4`, covers offline speech tasks on desktop, mobile, embedded, and NPU targets. Its Qwen3-ASR Rust example uses `OfflineRecognizer`; the [VAD example](https://github.com/k2-fsa/sherpa-onnx/blob/142807252687d81b40d6315f23470a1512a00de3/rust-api-examples/examples/qwen3_asr_simulate_streaming_microphone.rs) simulates streaming by repeated offline recognition. It is a candidate, not a proven genuine streaming path.
- [OminiX-MLX](https://github.com/OminiX-ai/OminiX-MLX) snapshot [`31854a53f3e19a407f17b6f6825654449860b7e6`](https://github.com/OminiX-ai/OminiX-MLX/tree/31854a53f3e19a407f17b6f6825654449860b7e6) contains `qwen3-asr-mlx` 1.0.0 and reports `MIT OR Apache-2.0`. Its [root Cargo workspace](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/Cargo.toml) does not contain the README-claimed `ominix-api` source/member, so API reuse is unverified. Its [model implementation](https://github.com/OminiX-ai/OminiX-MLX/blob/31854a53f3e19a407f17b6f6825654449860b7e6/qwen3-asr-mlx/src/model.rs) performs offline transcription and independently chunks audio longer than 30 seconds; no incremental partial/timestamp API was verified.

Performance numbers in upstream READMEs are leads for reproduction, not NativeInfer claims. Benchmark the exact revision, machine, model, input, and quantization before using any result in product decisions.

## Product Patterns Worth Reusing

[Ollama's API](https://docs.ollama.com/api/introduction) demonstrates a stable local service plus explicit model pull, list, running-process, and delete operations. [LM Studio's OpenAI-compatible endpoints](https://lmstudio.ai/docs/developer/openai-compat) show how existing clients can switch only the base URL, while its server exposes separate download, load, unload, and status operations. These products set the expected experience, but NativeInfer differs through its launcher-friendly standalone process contract, Rust control plane, multimodal scope, and deliberate composition from several backend families.

The [OpenAI transcription API](https://developers.openai.com/api/reference/resources/audio/subresources/transcriptions/methods/create) is a useful compatibility contract for file-based ASR. NativeInfer still needs native management and progress APIs because the OpenAI surface does not describe downloads, hardware plans, runtime packages, or fallback.

[Hugging Face Hub downloads](https://huggingface.co/docs/huggingface_hub/en/guides/download) support revision-pinned snapshots, local directories, caching, and dry-run size inspection. Its [cache design](https://huggingface.co/docs/huggingface_hub/guides/manage-cache) also shows how content can be shared across revisions. NativeInfer should reuse a maintained Hub client or compatible protocol rather than inventing a model distribution service.

## Upstream Integration Candidates

| Project | NativeInfer use | Preferred integration | License reported by GitHub |
|---|---|---|---|
| [OminiX-MLX](https://github.com/OminiX-ai/OminiX-MLX) | MLX model families; API reuse is unverified at the dated snapshot | Direct crate dependency; do not assume an API source/member exists | MIT OR Apache-2.0 |
| [mlx-rs](https://github.com/oxiglade/mlx-rs) | Safe Rust MLX bindings | Direct crate dependency | Apache-2.0 (repository also documents dual licensing) |
| [MLX](https://github.com/ml-explore/mlx) | Apple Silicon kernels and runtime | Official/prebuilt library, then source build if required | MIT |
| [MLX C API](https://github.com/ml-explore/mlx-c) | Binding layer used by MLX integrations | Build-time dependency or official artifact | MIT |
| [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) | Cross-platform ASR/TTS and CPU/NPU paths | Library/crate plus verified binaries | Apache-2.0 |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | GGUF model families and portable server | Official binary/library or maintained Rust binding | MIT |
| [Qwen3-ASR](https://github.com/QwenLM/Qwen3-ASR) | Initial model family and format reference | Model weights/specification only | Apache-2.0 |
| [qwen3_asr_rs](https://github.com/second-state/qwen3_asr_rs) | Comparative Rust implementation | Benchmark/reference, not initial default | Apache-2.0 |
| [Ollama](https://github.com/ollama/ollama) | Model-management UX and API reference | Design reference only | MIT |

License labels above are discovery data, not a completed redistribution review. Every selected version and bundled binary needs its own notice and compatibility check.

## Initial Model Set

The first validation targets are:

- `mlx-community/Qwen3-ASR-0.6B-8bit` for the smaller Apple Silicon package;
- `mlx-community/Qwen3-ASR-1.7B-8bit` for the higher-capacity Apple Silicon package;
- [k2 Qwen3-ASR ONNX packages](https://k2-fsa.github.io/sherpa/onnx/qwen3-asr/pretrained.html) for sherpa validation, treated as derived conversion artifacts rather than an official Qwen model distribution; each artifact needs provenance, license, and hash review;
- official or ggml-org Qwen3-ASR GGUF artifacts for the llama.cpp comparison path.

The [Qwen3-ASR project](https://github.com/QwenLM/Qwen3-ASR) claims 52 languages/dialects. This is an upstream claim requiring NativeInfer fixtures; it is not NativeInfer language support. Language behavior, timestamp behavior, and long-audio quality need NativeInfer-owned test fixtures before they become release claims.

## Changes Since the Original Draft

The Chinese source document named MLX v0.30.1 and sherpa-onnx v1.13.2. At this research date, upstream release pages show [MLX v0.32.0](https://github.com/ml-explore/mlx/releases), while the rechecked sherpa-onnx snapshot is `v1.13.4` at [`142807252687d81b40d6315f23470a1512a00de3`](https://github.com/k2-fsa/sherpa-onnx/tree/142807252687d81b40d6315f23470a1512a00de3). These are dated evidence of upstream churn, not automatic pin recommendations.

The original draft's API-server claim cannot be carried forward: the rechecked OminiX tree contains no `ominix-api` source/member in its root workspace. API reuse is unverified and must be rechecked at the exact selected revision.

## DeepSeek External-Validation Public Evidence (2026-08-08)

This is dated, public, read-only evidence for a future explicitly authorized
external validation. It is not an external validation result, a provider/endpoint
check, or a claim that any request has run.

- DeepSeek's [2026-07-31 change log](https://api-docs.deepseek.com/updates/) says
  that setting the hosted API selector `deepseek-v4-flash` uses the latest Flash
  version, identified there as **DeepSeek-V4-Flash-0731**. The same notice calls
  the API availability a **public beta**; it must not be described as a stable
  release.
- The current official [Models & Pricing table](https://api-docs.deepseek.com/quick_start/pricing/)
  independently maps `deepseek-v4-flash` to `DeepSeek-V4-Flash-0731`.
  `deepseek-v4-flash` is therefore the documented hosted API selector, not a
  checkpoint ID.
- The official [Thinking Mode guide](https://api-docs.deepseek.com/guides/thinking_mode/)
  documents thinking enabled with `reasoning_effort`; its Flash mapping shows
  a requested `max` has actual effort `max`. The [Chat Completions reference](https://api-docs.deepseek.com/api/create-chat-completion/)
  documents `deepseek-v4-flash` and the relevant thinking parameters.
- The versioned public checkpoint repository is
  [`deepseek-ai/DeepSeek-V4-Flash-0731`](https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash-0731).
  It is distinct from the hosted selector and must be pinned to a revision before
  reproducible local-weight work. The unversioned
  [`deepseek-ai/DeepSeek-V4-Flash`](https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash)
  repository is the preview and is not a substitute for 0731.
- Static inspection reports DeepSeek TUI 0.8.24 with a version/short-commit value
  matching public tag [`v0.8.24`](https://github.com/Hmbown/DeepSeek-TUI/tree/v0.8.24),
  and shows an `exec --model` override surface plus support for
  `reasoning_effort = "max"` in its configuration reference. This establishes only
  a local static command/config surface; it does not establish a release-asset
  checksum or binary supply-chain identity, credential selection, provider or
  endpoint, emitted request fields, model resolution, or a successful request.

The project still forbids DeepSeek V4-Pro/preview as a substitute. Any future
external validation remains gated on owner-confirmed credential rotation, an
authorized official provider route, all project acceptance gates, and a fresh
secret-scanned read-only snapshot.

The historical compatibility names `deepseek-chat` and `deepseek-reasoner` are not
acceptable as exact identity or selection for this gate. A future run must use
explicit `deepseek-v4-flash`; this does not infer or claim what either legacy name
currently resolves to.

## Name Decision

**NativeInfer** was selected because it is short, pronounceable, and directly describes local, platform-native inference. Candidate screening included GitHub repository search, crates.io, PyPI, npm, and general web search. No exact project or package was found on 2026-08-08. This is a practical collision screen, not legal trademark clearance.

## Research Conclusions

1. Build orchestration and lifecycle management, not another tensor engine.
2. Treat backend choice as a runtime plan rather than a compile-time product decision.
3. Make CPU a continuously tested provider in every package family.
4. Separate model artifacts from executable runtime bundles and verify both.
5. Validate Windows around current WinML direction before locking packaging.
6. Evaluate OminiX model crates at an immutable revision; treat API reuse as unverified and keep NativeInfer contracts backend-neutral.
7. Ship ASR as a complete vertical slice before generalizing to every modality.
