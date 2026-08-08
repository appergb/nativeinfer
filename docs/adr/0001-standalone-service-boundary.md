# ADR 0001: Run NativeInfer as a Standalone Local Service

- Status: Accepted
- Date: 2026-08-08
- Decision owners: Project owner and Main Agent

## Context

OpenLess is NativeInfer's first client, but the two projects have different release
cycles and platform responsibilities. Embedding every NativeInfer backend directly
inside OpenLess would couple the app to backend crashes, native dependency loading,
runtime upgrades, and model lifecycle state. It would also force NativeInfer to
stabilize an in-process Rust API before the backend spikes have established the
correct failure and dependency boundaries.

The project owner has decided that the OpenLess side will adapt to NativeInfer.
NativeInfer only needs to expose a CLI or API and will be launched as a separate
service by an embedded OpenLess service component.

## Decision

1. NativeInfer's first supported deployment form is a standalone child process.
2. OpenLess owns process launch, restart policy at the application level, and the
   client-side mapping from NativeInfer state into UI state.
3. NativeInfer exposes:
   - a `nativeinfer` CLI for service startup and diagnostics;
   - a versioned loopback HTTP API for inference and lifecycle operations; and
   - a machine-readable startup/readiness event for process launchers.
4. NativeInfer contains no OpenLess-specific UI, state-store, or backend-selection
   logic. OpenLess contains no model-format or accelerator-selection logic.
5. Internal Rust crates are implementation boundaries, not a stable embeddable SDK.
   A public in-process Rust API may be reconsidered after the backend spikes and is
   explicitly outside the first-release compatibility promise.
6. `nativeinfer serve` binds to loopback only in the first release. A non-loopback
   address is rejected instead of being silently exposed. Remote access and its
   authentication design require a future ADR.
7. The launcher contract is:
   - OpenLess starts `nativeinfer serve --bind 127.0.0.1:0` (or an explicit loopback
     port) and passes an explicit data directory;
   - NativeInfer sends exactly one JSON readiness event to stdout after the listener
     is active, including the protocol version and selected base URL;
   - operational logs go to stderr, never stdout;
   - the launcher confirms readiness with `GET /nativeinfer/v1/health`; and
   - the launcher stops NativeInfer through the operating-system process handle.
     A privileged HTTP shutdown route is not part of the initial contract.
8. The readiness event and health response are additive, versioned contracts.
   Unknown fields must be ignored. Removing or changing field meaning requires a
   protocol-major change.

## Initial Contract Shape

Readiness event:

```json
{
  "event": "nativeinfer.ready",
  "protocol_version": "1",
  "base_url": "http://127.0.0.1:43127"
}
```

Health response:

```json
{
  "api_version": "v1-preview",
  "service_version": "0.1.0",
  "status": "ready"
}
```

The process must not emit the readiness event before the listener can answer the
health request. Startup or configuration failures exit non-zero and write a
structured, redacted diagnostic to stderr.

## Consequences

### Positive

- Native backend crashes and native dependency conflicts do not directly terminate
  OpenLess.
- Runtime bundles can be upgraded and rolled back independently of the application.
- Other local clients can use the same protocol without linking Rust code.
- Public compatibility work is concentrated on CLI and HTTP contracts.

### Costs

- Process launch, readiness, cancellation, and crash recovery require explicit
  cross-platform tests.
- Loopback transport adds serialization and local IPC overhead.
- OpenLess must maintain a small process/client adapter.

### Deferred

- Stable public Rust embedding API.
- Remote/LAN binding and authentication.
- Service discovery outside the parent-process readiness event.
- Operating-system background daemon installation.

