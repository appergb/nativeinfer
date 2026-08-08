# Initial Research Background

> Research snapshot: 2026-08-08. Upstream projects move quickly; verify versions and redistribution terms before implementation or release.

## What the Current Ecosystem Shows

Local inference already has strong kernels and model implementations. The missing layer for OpenLess is a controlled, cross-platform product boundary around them.

- [MLX](https://github.com/ml-explore/mlx) provides lazy computation, dynamic graphs, CPU/GPU execution, and unified memory. Its current installation guidance also lists Linux CPU and CUDA packages, so it is no longer useful to describe MLX as strictly macOS-only. Apple Silicon remains its clearest first target for NativeInfer.
- [ONNX Runtime execution providers](https://onnxruntime.ai/docs/execution-providers/) give one API over CPU, CUDA, TensorRT, DirectML, OpenVINO, QNN, and other accelerators. Provider priority and partial graph assignment fit NativeInfer's fallback model.
- Microsoft's [DirectML provider documentation](https://onnxruntime.ai/docs/execution-providers/DirectML-ExecutionProvider.html) now says DirectML is in sustained engineering and points new Windows development toward WinML. The Windows spike must compare WinML with a directly packaged DirectML provider rather than treating the older choice as settled.
- [llama.cpp](https://github.com/ggml-org/llama.cpp) provides portable quantized CPU/GPU inference, prebuilt binaries, direct Hugging Face downloads, and an OpenAI-compatible server. Its [multimodal documentation](https://github.com/ggml-org/llama.cpp/blob/master/docs/multimodal.md) lists Qwen3-ASR GGUF models while warning that audio support is experimental.
- [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) covers offline speech tasks on desktop, mobile, embedded, and NPU targets. Its releases now include Qwen3-ASR support and Rust examples, making it both a Windows candidate and a portable speech fallback.
- [OminiX-MLX](https://github.com/OminiX-ai/OminiX-MLX) offers Rust crates for LLM, VLM, ASR, TTS, and OCR on MLX. Contrary to the older Chinese draft, its current repository also documents an `ominix-api` server with OpenAI-compatible ASR and TTS routes. Reuse that server where its contracts fit; do not assume NativeInfer must recreate every endpoint.

Performance numbers in upstream READMEs are leads for reproduction, not NativeInfer claims. Benchmark the exact revision, machine, model, input, and quantization before using any result in product decisions.

## Product Patterns Worth Reusing

[Ollama's API](https://docs.ollama.com/api/introduction) demonstrates a stable local service plus explicit model pull, list, running-process, and delete operations. [LM Studio's OpenAI-compatible endpoints](https://lmstudio.ai/docs/developer/openai-compat) show how existing clients can switch only the base URL, while its server exposes separate download, load, unload, and status operations. These products set the expected experience, but NativeInfer differs through its launcher-friendly standalone process contract, Rust control plane, multimodal scope, and deliberate composition from several backend families.

The [OpenAI transcription API](https://developers.openai.com/api/reference/resources/audio/subresources/transcriptions/methods/create) is a useful compatibility contract for file-based ASR. NativeInfer still needs native management and progress APIs because the OpenAI surface does not describe downloads, hardware plans, runtime packages, or fallback.

[Hugging Face Hub downloads](https://huggingface.co/docs/huggingface_hub/en/guides/download) support revision-pinned snapshots, local directories, caching, and dry-run size inspection. Its [cache design](https://huggingface.co/docs/huggingface_hub/guides/manage-cache) also shows how content can be shared across revisions. NativeInfer should reuse a maintained Hub client or compatible protocol rather than inventing a model distribution service.

## Upstream Integration Candidates

| Project | NativeInfer use | Preferred integration | License reported by GitHub |
|---|---|---|---|
| [OminiX-MLX](https://github.com/OminiX-ai/OminiX-MLX) | MLX model families and possibly API code | Direct crate dependency; evaluate server reuse | Apache-2.0 |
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
- official `k2-fsa` Qwen3-ASR INT8 release artifacts for ONNX/sherpa validation;
- official or ggml-org Qwen3-ASR GGUF artifacts for the llama.cpp comparison path.

The [Qwen3-ASR documentation](https://huggingface.co/docs/transformers/main/model_doc/qwen3_asr) lists 30 supported languages for the 0.6B and 1.7B families and a separate forced-aligner model. Language support, timestamp behavior, and long-audio quality need NativeInfer-owned test fixtures before they become release claims.

## Changes Since the Original Draft

The Chinese source document named MLX v0.30.1 and sherpa-onnx v1.13.2. At this research date, upstream release pages show [MLX v0.32.0](https://github.com/ml-explore/mlx/releases) and [sherpa-onnx v1.13.3](https://github.com/k2-fsa/sherpa-onnx/releases). These are evidence that the integration surface is moving, not automatic pin recommendations.

The original draft also said OminiX lacked its documented API server; the current repository now shows the server and its routes. The implementation spike must inspect the actual crate and history instead of carrying that gap forward.

## Name Decision

**NativeInfer** was selected because it is short, pronounceable, and directly describes local, platform-native inference. Candidate screening included GitHub repository search, crates.io, PyPI, npm, and general web search. No exact project or package was found on 2026-08-08. This is a practical collision screen, not legal trademark clearance.

## Research Conclusions

1. Build orchestration and lifecycle management, not another tensor engine.
2. Treat backend choice as a runtime plan rather than a compile-time product decision.
3. Make CPU a continuously tested provider in every package family.
4. Separate model artifacts from executable runtime bundles and verify both.
5. Validate Windows around current WinML direction before locking packaging.
6. Reuse OminiX's now-present API implementation where possible, but keep NativeInfer contracts backend-neutral.
7. Ship ASR as a complete vertical slice before generalizing to every modality.
