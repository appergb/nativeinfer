# Repository Guidelines

## Project Structure & Module Organization

NativeInfer is currently a planning repository. `README.md` is the entry point. Read `docs/HANDOFF.md` first when resuming from compacted or incomplete context; it records current state, decisions, and the next execution order. `docs/VISION.md` defines product scope, `docs/ARCHITECTURE.md` describes the proposed system, `docs/RESEARCH.md` records dated external evidence, and `docs/ROADMAP.md` contains milestones and exit criteria.

When implementation begins, use a root Cargo workspace. Put reusable components in `crates/<crate-name>/src/`, crate integration tests in `crates/<crate-name>/tests/`, and shared fixtures in `tests/fixtures/`. Keep API, model registry, package management, hardware planning, and backend adapters separate. Never commit model weights, downloaded runtimes, credentials, or build output.

## Build, Test, and Development Commands

There is no executable workspace yet. Once `Cargo.toml` exists, keep these root commands working:

```sh
cargo build --workspace --all-targets
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Document platform prerequisites and backend-specific test commands next to the affected crate. Do not present hardware benchmarks without the device, OS, model revision, quantization, and command used.

## Coding Style & Naming Conventions

Use `rustfmt` defaults and treat Clippy warnings as errors. Use `snake_case` for modules, files, functions, and tests; `PascalCase` for types and traits; and `SCREAMING_SNAKE_CASE` for constants. Name backend crates by capability, such as `nativeinfer-backend-mlx`. Keep adapters thin: call upstream kernels, tokenizers, parsers, and model implementations instead of copying them.

## Testing Guidelines

Place unit tests beside implementation and behavior-level tests in each crate's `tests/` directory. Prefer names such as `falls_back_to_cpu_when_gpu_load_fails`. Every bug fix needs regression coverage. Gate accelerator tests explicitly with platform or feature flags, while keeping portable contract tests runnable in CI. No coverage percentage is mandated yet; prioritize API compatibility, package integrity, model lifecycle, cancellation, memory fallback, and error paths.

## Commit & Pull Request Guidelines

Use Conventional Commit subjects, for example `feat(mlx): add capability probe` or `docs: record WinML decision`. Keep commits atomic.

Pull requests must explain the outcome, affected platforms and backends, checks performed, and any dependency or license change. Link relevant issues. Include reproducible benchmark evidence for performance or memory claims and API examples when contracts change.

## Security & Dependency Hygiene

Pin upstream revisions, verify artifact checksums and signatures when available, generate a dependency license inventory, and document third-party patches. Never log access tokens or user model paths at an unsafe verbosity.
