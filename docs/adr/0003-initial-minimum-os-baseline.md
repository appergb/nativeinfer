# ADR 0003: Record Initial Minimum-OS Planning Baseline

- Status: Accepted
- Date: 2026-08-08
- Decision owners: Project owner and Main Agent

## Context

[ADR 0002](0002-launch-support-tiers.md) records Matrix A: macOS arm64 and Windows
x86_64 are formal launch targets, while Linux is CI/experimental. The project owner
has selected the initial minimum-OS pair from the decision packet. This records that
choice without changing Matrix A or turning planning intent into implementation,
backend, hardware, certification, or release evidence.

## Decision

The initial planning minimum OS baseline is:

- `macOS 15.0+ on arm64`
- `Windows 11 24H2 (build 26100)+ on x86_64`

Linux remains CI/experimental under [ADR 0002](0002-launch-support-tiers.md).

**This is a planning minimum OS baseline only.** It is not verified platform
support, hardware or device certification, selected backend evidence, CPU-only
evidence, remote-CI evidence, or release readiness. The bounded CPU-only policy is
recorded separately in [ADR 0004](0004-cpu-only-support-policy.md); that policy does
not change this planning-only OS baseline.

The future Balanced certification coverage shape in
[ADR 0005](0005-certification-hardware-coverage.md) also does not change this OS
baseline or establish certification, support, or release readiness.

## Consequences

- Planning documents can use one owner-approved OS floor while preserving Matrix A.
- Future compatibility, maintenance, and release claims require separate evidence
  and decisions; this ADR does not authorize them.
- The standalone local-service boundary in [ADR 0001](0001-standalone-service-boundary.md)
  is unchanged.

## Deferred

- Windows edition and servicing/security-update policy.
- Exact certification devices, memory classes, drivers, declaration records, and
  acceptance thresholds.
- Backend choice, including the Windows WinML-versus-ONNX Runtime decision.
- Remote CI results.
- Activation of the selected Apache-2.0/DCO 1.1/no-CLA policy in
  [ADR 0006](0006-license-contribution-policy.md), plus model/runtime redistribution
  approval.
- Artifact distribution, signing/attestation ownership, and release withdrawal
  authority.
- ASR quality, latency, streaming, and real-time-factor thresholds.
