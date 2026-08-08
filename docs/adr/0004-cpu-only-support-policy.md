# ADR 0004: Record CPU-Only Support Policy C

- Status: Accepted
- Date: 2026-08-09
- Decision owners: Project owner and Main Agent

## Context

NativeInfer requires a complete, continuously tested CPU path for unsupported
devices, accelerator failures, and memory pressure. That fallback contract is not
the same as a formal support promise for CPU-only machines. The Foundation has no
inference backend, runtime bundle, model lifecycle, ASR endpoint, quality fixture,
or NativeInfer performance evidence, so it cannot establish a current support or
release claim.

[ADR 0002](0002-launch-support-tiers.md) records Matrix A: macOS arm64 and Windows
x86_64 are formal launch targets, while Linux is CI/experimental. [ADR 0003](0003-initial-minimum-os-baseline.md)
records the planning minimum OS baseline.
Neither decision selects a backend or supplies CPU-only evidence.

## CPU-Only Support Declaration Identity

A CPU-only support declaration is one immutable, auditable scope that binds all of
the following:

- immutable model revision;
- artifact format and any quantization that affects compatibility, quality,
  resources, or behavior;
- one Matrix A OS/architecture target;
- exact compatible runtime package identity; and
- the support envelope explicitly declared in the immutable manifest, including the
  file or batch transcription capabilities, input and operating limits, and lifecycle
  operations for which support is claimed.

Requiring a future declaration to identify its compatible runtime package does not
select a project backend in this ADR.

## Decision

1. Within existing Matrix A, CPU-only machines may receive formal support only for
   the file or batch transcription lifecycle identified by an exact CPU-only support
   declaration, and only after that declaration passes every evidence gate in this
   ADR.
2. CPU-only streaming, partial-result, real-time-caption, and timestamp-experience
   claims require a separate evidence gate. This ADR does not authorize any of
   those claims.
3. The complete, continuously tested CPU path remains required for unsupported
   devices, accelerator failures, and memory pressure. Exact-model requests must
   preserve model identity; a smaller-model fallback requires caller permission.
4. Evidence for one CPU-only support declaration must not be extrapolated across
   artifact formats, relevant quantizations, runtime package identities, Matrix A
   OS/architecture targets, or beyond its manifest-declared support envelope.

## Evidence Gates

Each exact CPU-only support declaration must have all of the following before its
manifest-declared file-or-batch lifecycle can be called formally supported:

1. immutable manifest, provenance, license/notices, integrity, and redistributable
   runtime/artifact evidence;
2. end-to-end lifecycle evidence for install, load, transcription, unload,
   update, repair, rollback, and removal;
3. owner-approved quality, resource, performance, and reliability thresholds with
   reproducible actual-hardware evidence;
4. fixtures and failure/recovery evidence for declared languages, silence, invalid
   media, long audio, cancellation, out-of-memory conditions, interrupted or corrupt
   downloads, and crashes;
5. exact-model, fallback, error, and API conformance evidence, including actionable
   behavior when CPU cannot safely meet the declaration's manifest-declared support
   envelope; and
6. continuous CPU regression coverage plus governance and release gates.

Portable CI is necessary but cannot replace actual-hardware evidence. Any later
CPU-only streaming, partial-result, real-time-caption, or timestamp-experience
claim must additionally pass its own end-to-end semantic, cancellation, long-audio,
and user-experience evidence gate.

## Consequences

- A CPU-only formal support claim is bounded to the exact CPU-only support declaration
  identity and its manifest-declared file-or-batch support envelope that passed these
  gates. Evidence cannot be carried to a different format, relevant quantization,
  runtime package identity, Matrix A OS/architecture target, or support envelope.
- The policy does not prove that any current model, backend, machine, or release is
  supported or ready.
- Certification hardware, memory classes, backend choice, and numeric acceptance
  thresholds remain separate decisions and evidence work.

## Non-Changes

This ADR does not select a backend, certification hardware, memory class, or numeric
threshold. It does not change Matrix A or ADR 0003, and it does not prove current
support or release readiness.

The future Balanced certification coverage shape in
[ADR 0005](0005-certification-hardware-coverage.md) preserves this declaration
contract; it does not widen CPU-only formal support or establish certification,
current support, or release readiness.
