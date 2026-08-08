# ADR 0002: Record Initial Launch Support Tiers

- Status: Accepted
- Date: 2026-08-08
- Decision owners: Project owner and Main Agent

## Context

NativeInfer needs a discoverable initial target tier without treating planning intent
as implementation, backend, hardware, or release evidence. The portable Foundation
is evidenced locally only on macOS/arm64. The locked three-OS CI workflow has not
been pushed or observed green, and no inference backend or real-hardware
certification has been established.

OpenLess remains NativeInfer's first client and owns process launch and client
adaptation under [ADR 0001](0001-standalone-service-boundary.md). This decision
changes neither that boundary nor any runtime or backend implementation.

## Decision

The owner-approved initial target/support tier is: macOS arm64 and Windows x86_64
are the intended formal launch platforms; Linux is CI/experimental.

This is a planning target, not completed cross-platform certification, release
readiness, or evidence of backend or hardware functionality. Linux's CI/experimental
designation is not an assertion of release certification.

The initial minimum OS planning baseline is recorded separately in
[ADR 0003](0003-initial-minimum-os-baseline.md). It does not change Matrix A or
establish verified platform support.

The bounded CPU-only support policy is recorded separately in
[ADR 0004](0004-cpu-only-support-policy.md). It does not change Matrix A, select a
backend, or establish current support or release readiness.

The future Balanced certification coverage shape is recorded separately in
[ADR 0005](0005-certification-hardware-coverage.md). It leaves Matrix A unchanged
and does not establish hardware certification, current support, or release readiness.

## Consequences

- Planning and release work can refer to one recorded target tier without duplicating
  a platform matrix.
- Current local macOS/arm64 evidence and the unobserved three-OS CI result retain
  their existing limits.
- OpenLess continues to use the standalone local-service contract; it does not gain
  an embeddable SDK, remote listener, or platform-specific API from this decision.

## Deferred

- Exact certification devices, memory classes, drivers, declaration records, and
  acceptance thresholds.
- Backend selection, including the Windows WinML-versus-ONNX Runtime decision.
- Remote CI results.
- Activation of the selected Apache-2.0/DCO 1.1/no-CLA policy in
  [ADR 0006](0006-license-contribution-policy.md), plus model/runtime redistribution
  approval.
- Artifact distribution, signing/attestation ownership, and release withdrawal
  authority.
- ASR quality, latency, streaming, and real-time-factor thresholds.
- Telemetry policy, consent, and retention.
