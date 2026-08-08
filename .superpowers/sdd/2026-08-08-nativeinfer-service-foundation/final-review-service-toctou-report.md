# Service readiness/shutdown TOCTOU final-review report

Base: `6a2f2e12c6fa268d36a1976e1d56b81ca01324eb`

## Root cause and correction

`serve_started` previously accepted an active listener, performed `shutdown.try_recv()`,
and then invoked the readiness callback. A signal that arrived after `Empty` but before
the callback could therefore emit a false ready record.

The fix adds a private, shared `ReadinessShutdownCoordinator`, backed by one
`Mutex<ReadinessShutdownState>`. The real Ctrl-C/SIGTERM task performs the transition
before sending its shutdown notification or requesting the maintained handle's graceful
shutdown. The readiness path uses the same mutex for its commit: the callback's JSON
write, newline, and flush execute wholly inside that critical section. There is no
second `try_recv`, polling loop, timer, or sleep workaround.

State transitions are `Pending -> ReadyCommitted -> Shutdown` for a ready winner, or
`Pending -> ShutdownReserved -> Shutdown` for a signal winner. Reservation is itself
mutex-protected; it records a queued transition, so a readiness commit that has not
entered the critical section skips the callback. If readiness owns the mutex first,
the full write/newline/flush callback completes before shutdown can transition.
No mutex guard crosses an `.await`.

The post-ready wait is a single `tokio::select!` between the maintained server and the
shutdown receiver. A received signal waits for the already-requested graceful server
shutdown; a closed signal task performs cleanup and returns the stable internal
`RuntimeFailed` path. Mutex poison on the actual signal path still sends the shutdown
notification and asks the handle to shut down, providing safe cleanup without panic or
leaking lock internals. Readiness poison maps to `RuntimeFailed`; readiness write errors
are returned unchanged after cleanup.

## TDD evidence

RED, actually run:

```text
CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-red cargo test -p nativeinfer-service --lib shutdown_after_the_old_empty_poll_must_not_invoke_readiness_callback --locked
FAILED: callback count left 1, right 0
```

This captured the mutation “shutdown after the old `Empty` poll still invokes the
readiness callback.”

The replacement deterministic test uses the production coordinator's reservation,
transition, and commit methods. It holds the real coordination point, queues the
shutdown completion, releases it, and verifies callback count `0`. The symmetric test
uses a barrier and the same coordinator to prove shutdown cannot complete before the
write/newline/flush closure finishes.

A second RED/GREEN covered a signal task closing after readiness:

```text
CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-red-closed cargo test -p nativeinfer-service --lib closed_signal_task_after_readiness_returns_runtime_failure_and_cleans_up --locked
FAILED: elapsed after 1 second

CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-green-closed cargo test -p nativeinfer-service --lib closed_signal_task_after_readiness_returns_runtime_failure_and_cleans_up --locked
PASS: 1 passed
```

## Verification

- Focused coordinator GREEN tests: `1/1` each.
- Service library: `18/18` passed with `CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-lib-final`.
- Service process contracts: `12/12` passed with `CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-process-final`, including immediate SIGTERM.
- `cargo fmt --all -- --check`: passed.
- `CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-workspace-final cargo test --workspace --locked`: passed.
- `CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-clippy-workspace-final cargo clippy --workspace --all-targets --locked -- -D warnings`: passed after grouping the receiver and coordinator into private `ShutdownSignal`.
- `CARGO_TARGET_DIR=/tmp/nativeinfer-final-review-service-build-final cargo build --workspace --all-targets --locked`: passed.
- `git diff --check`: passed.

No public API, readiness wire format, error code, route, listener limit, or platform
configuration changed. The actual SIGTERM process path was verified locally on macOS;
Windows runtime signal delivery was not executable in this environment and remains the
existing platform limitation.

## Scope and self-review

Owned production/test change: `crates/nativeinfer-service/src/server.rs`. This report
is the requested final-review artifact. Concurrent uncommitted core and design changes
were observed and intentionally not staged or modified. Manual review confirmed one
mutex-protected state machine, no `unsafe`, and no production `unwrap`/`expect`.

Suggested commit: `fix(service): serialize readiness and shutdown`.
