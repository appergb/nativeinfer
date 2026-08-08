# ADR 0005: Record Balanced Certification Hardware Coverage

- Status: Accepted
- Date: 2026-08-09
- Decision owners: Project owner and Main Agent

## Context

[ADR 0002](0002-launch-support-tiers.md) records Matrix A: macOS arm64 and Windows
x86_64 are the formal launch targets, while Linux is CI/experimental. [ADR 0003](0003-initial-minimum-os-baseline.md)
records the planning OS floor of macOS 15.0+ on arm64 and Windows 11 24H2 (build
26100)+ on x86_64. Neither decision establishes hardware certification or release
readiness.

NativeInfer needs a future real-hardware certification coverage shape that tests the
lower macOS planning boundary, a current-generation macOS representative, an
independent CPU fallback, and distinct Windows hardware classes. The project has no
selected backend, hardware inventory, device result, model/runtime bundle, or
acceptance threshold. A coverage shape must therefore not imply present support,
certification, or a release decision.

[ADR 0004](0004-cpu-only-support-policy.md) separately limits any CPU-only formal
support claim to an exact CPU-only declaration and its evidence gates. This ADR does
not widen that policy.

## Decision

Matrix A is unchanged. Select **Balanced** as the future certification coverage
shape only.

The required macOS arm64 lanes are:

- an M1-era, 8 GB, macOS 15+ boundary lane;
- an M4/16 GB current-generation representative lane; and
- an independently tested CPU-fallback lane.

The M4/16 GB lane is a representative, not the macOS minimum. Evidence for one
macOS lane does not transfer to another lane or to the independent CPU fallback.

The required Windows x86_64 categories are CPU-only, plus at least one exact
integrated-GPU declaration, at least one exact NPU declaration, and at least one
exact discrete-GPU declaration. An accelerator declaration binds its vendor,
device/family, accelerator class, driver, provider/runtime, OS/build, installed
memory, model/format/relevant quantization, declared lifecycle/fallback envelope,
and exact invocation. It cannot be extrapolated across lanes, including vendors,
device families, classes, drivers, providers/runtimes, or any other declaration
identity component.

A named Windows vendor is supported only by its exact passing declaration. This ADR
makes no generic Windows acceleration claim.

Balanced does not select a backend, approve a hardware purchase, define a numeric
threshold, or assign ownership. It does not establish testing, certification,
current support, or release readiness. No certification may be executed, and no
release may be allowed or blocked, until a later controlled ADR and certification
inventory lock every required lane's exact device, memory, driver, declaration
identity, and acceptance threshold.

## Consequences

- Future certification planning retains the M1-era 8 GB macOS 15+ boundary while
  exercising a distinct M4/16 GB representative and CPU fallback.
- Future Windows evidence must retain exact CPU-only, iGPU, NPU, and dGPU lane
  identities rather than treating a result for one accelerator as evidence for
  another.
- Portable CI remains separate from real-hardware evidence and does not substitute
  for the required declarations.

## Non-Changes and Deferred Decisions

This ADR does not alter Matrix A, the planning OS baseline, or the CPU-only
declaration contract. It does not choose MLX, WinML, ONNX Runtime, DirectML,
OpenVINO, sherpa-onnx, llama.cpp, or another backend/runtime.

The exact certification-device inventory, memory classes, driver and Windows
servicing policy, declaration records, evidence retention, and acceptance thresholds
remain deferred to controlled later decisions. So do backend selection, purchase
approval, ownership, certification execution, and release decisions.
