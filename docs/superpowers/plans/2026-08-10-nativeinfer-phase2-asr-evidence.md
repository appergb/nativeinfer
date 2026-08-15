# NativeInfer Phase 2 ASR Evidence Contract Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use
> `superpowers:subagent-driven-development` (recommended) or
> `superpowers:executing-plans` to execute this plan task-by-task with
> Coordinator-driven Agent Teams. Every task uses checkbox (`- [ ]`) tracking and
> must complete the observed RED -> minimal GREEN -> refactor -> module-report ->
> independent Validator -> independent Rust Reviewer -> independent Security Reviewer
> loop before the next task begins. The tracked plan remains executable even when a
> fresh-clone executor must install that orchestration skill separately; no ignored
> skill file or local packet is an implementation input.

**Goal:** Implement a private, backend-neutral Phase 2 contract that strictly validates,
canonically serializes, hashes, cross-links, and safely handles threshold-free ASR spike
evidence without making a backend, hardware-support, export, or release claim.

**Normative design:**
[NativeInfer Phase 2 ASR Evidence Contract Design](../specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md).
The tracked design is the only implementation authority. No task may require
`.superpowers/`, a local design packet, or any other ignored file to exist.
For audit provenance only, that tracked design was transcribed from the internally
accepted design candidate whose SHA-256 was
`96655d6bf9ad6909ae7736b99fc3dfb155cd4479469293d620f2375a3d91582c`;
the candidate is not an implementation input or fresh-clone prerequisite.

**Architecture:** Add one `publish = false` crate,
`nativeinfer-spike-contract`, depending one-way on `nativeinfer-core`. Extract the
existing portable-path algorithm into an additive core module, then layer bounded
wire parsing, private typed documents, canonical bytes and hashes, S9/S11/S12
validation, and opaque S14 typestates. Storage behavior is exercised only through
sealed contract abstractions and deterministic test adapters. There is no production
filesystem adapter and no production positive publication or content-commit capability
constructor in this phase.

**Tech stack:** existing Rust 1.96.0 / edition 2024 / Cargo resolver 3 workspace;
existing pinned `serde`, `serde_json 1.0.151`, and `thiserror`; one reviewed
`sha2 0.11.0` RustCrypto dependency after the Task 4 license/MSRV gate;
standard-library deterministic generators for property tests so no property-test
runtime dependency is required.

## Non-Negotiable Entry Gate

No production implementation task may begin until Main records one Gate 0 PASS against
the tracked design. A missing or ambiguous clause returns to design review; a Developer
must not guess.

- [ ] **Gate 0.1: Confirm the tracked authority exists and is self-contained**

Run:

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-gate-00-target"
export NATIVEINFER_PHASE2_TARGET
SPEC=docs/superpowers/specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md
PLAN=docs/superpowers/plans/2026-08-10-nativeinfer-phase2-asr-evidence.md
EXPECTED_SPEC_SHA256="7269b9396a3fac0c29f301366f156974ecb943a50f5f21e201da9e054adaa501"
EXPECTED_PLAN_NORMALIZED_SHA256="39ac228ae3d7e86d45111c316452ddec40117dfdc9c65f163e6d938e9d79f7fb"

test -f "$SPEC"
test -f "$PLAN"
git ls-files --error-unmatch "$SPEC"
git ls-files --error-unmatch "$PLAN"
git check-ignore --no-index -q "$SPEC" && exit 1 || true
git check-ignore --no-index -q "$PLAN" && exit 1 || true
git diff --quiet -- "$SPEC" "$PLAN"
git diff --cached --quiet -- "$SPEC" "$PLAN"
git cat-file -e "HEAD:$SPEC"
git cat-file -e "HEAD:$PLAN"

ACTUAL_SPEC_SHA256="$(shasum -a 256 "$SPEC" | awk '{print $1}')"
ACTUAL_PLAN_NORMALIZED_SHA256="$({
  awk '
    /^EXPECTED_PLAN_NORMALIZED_SHA256=/ {
      print "EXPECTED_PLAN_NORMALIZED_SHA256=\"__FINAL_TRACKED_PLAN_NORMALIZED_SHA256__\""
      next
    }
    { print }
  ' "$PLAN"
} | shasum -a 256 | awk '{print $1}')"
test "$ACTUAL_SPEC_SHA256" = "$EXPECTED_SPEC_SHA256"
test "$ACTUAL_PLAN_NORMALIZED_SHA256" = "$EXPECTED_PLAN_NORMALIZED_SHA256"

awk '
  /^### Normative invariant registry$/ { in_registry = 1; next }
  in_registry && /^## / { in_registry = 0 }
  in_registry && /^\| `[A-Z0-9-]+` \|/ {
    original = $0
    pipe_count = gsub(/\|/, "", original)
    split($0, cell, "|")
    invariant_id = cell[2]
    stable_code = cell[5]
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", invariant_id)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", stable_code)
    rows += 1
    if (pipe_count != 7 || ++ids[invariant_id] != 1) bad = 1
    codes[stable_code] = 1
  }
  END {
    for (code in codes) code_count += 1
    printf "registry_rows=%d registry_codes=%d\n", rows, code_count
    if (rows != 75 || code_count != 34 || bad) exit 1
  }
' "$SPEC"
```

Expected: both planning documents exist in `HEAD`, are tracked, are not ignored, have
no staged or unstaged drift, and match their frozen digests. The spec uses its ordinary
file SHA-256. Because a file cannot contain and equal its own ordinary hash, the plan's
fixed digest is computed after replacing only the
`EXPECTED_PLAN_NORMALIZED_SHA256=...` line with the literal placeholder shown above;
the final planning savepoint records both actual algorithms and values. Reviewers must
be able to execute this plan from a fresh clone without `.superpowers/`; the script
prints exactly
`registry_rows=75 registry_codes=34`. The sibling spec itself must contain the complete
six-cell registry, all fixed summaries/pointers/ranks, and the complete S11/S14
state/error tables; a condensed narrative or reference to an ignored packet fails this
gate. The block prints only the registry counts; it verifies but does not print either
SHA. Main records the literal expected spec SHA and normalized-plan SHA plus the
successful equality checks with the Gate 0 reviews. Later drift invalidates the gate
and restarts design review. The normalized-plan placeholder is a blocker: Main replaces
it only after the final spec/plan wording is frozen, recomputes both digests, and reruns
this complete block.

- [ ] **Gate 0.2: Freeze the `IDENTITY-CONFLICT` same-owner tie**

The tracked spec must state that when two `IDENTITY-CONFLICT` candidates have the same
canonical owner coordinate, the registered same-owner second-occurrence child rank is
exactly `0`. It remains after `registry_row_rank` in `OrdinaryErrorKey`; immutable-key
bytes and pointer text never break the tie. Add an exact expected triple and a generated
same-owner permutation case to the acceptance catalog before implementation.

- [ ] **Gate 0.3: Freeze zero-residual abort as capability qualification**

The tracked spec must require every abort, explicit failure, and early `Drop` path of a
transactional destination to finish with zero committed, visible, addressable,
retained, or cleanup-pending evidence bytes and no live staging handle. If an adapter
cannot prove synchronous zero-residual abort for every pre-commit path, it cannot
construct `ArtifactCommitCapability`; it fails qualification as
`evidence.storage_unsupported` at `/$storage`. An adapter-internal orphan or deferred
cleanup promise does not satisfy this gate. Bounded quarantine is not a Phase 2
alternative.

- [ ] **Gate 0.4: Obtain independent entry reviews**

The design Validator checks exact ranking; the Rust Reviewer checks that the required
typestates are implementable without `unsafe`; the Security Reviewer checks the
zero-residual guarantee and absence of a bypass constructor. Main records all three
PASS results before Task 1. These two clarifications are hard prerequisites, not Minor
follow-ups that may be postponed into implementation.

- [ ] **Gate 0.5: Create and verify the planning savepoint**

After both document owners stop editing, Gate 0.1's normalized-plan placeholder has its
final value, and both SHA values are frozen, Main creates one documentation-only
planning savepoint containing the tracked spec and plan. Main then runs Gate 0.1 from a
clean checkout of that savepoint and records the commit plus both digest values. Task 1
is forbidden before this commit.
This instruction does not claim the documents were already tracked or committed while
the plan was authored, and it does not authorize the plan author to stage or commit
them.

## Global Constraints

- ADR 0001 remains binding: NativeInfer is a standalone child service and OpenLess owns
  launch/client adaptation. A future OpenLess integration may consume only a
  standalone NativeInfer CLI/API surface; it must never link to or depend on the
  private contract crate. `nativeinfer-service` must not depend on
  `nativeinfer-spike-contract`; this phase adds no CLI or HTTP route.
- Keep `nativeinfer-core -> nativeinfer-spike-contract` forbidden and allow only
  `nativeinfer-spike-contract -> nativeinfer-core`.
- Every public evidence type/function/method in the tracked API is reachable at its
  one canonical crate-root path `nativeinfer_spike_contract::<Item>`. Do not add a
  module-only location, alternate public re-export path, alias, or prelude. Foundation
  portable items remain at `nativeinfer_core::portable::<Item>`.
- Keep every crate `publish = false`. ADR 0006 selects a future license/contribution
  policy but does not activate publication, binary distribution, or external reuse.
- Add no ASR backend, model weight, audio byte, runtime SDK, HTTP, async-runtime, model
  download, package-manager, hardware-probe, or OpenLess integration dependency.
- Do not use `unsafe`, `unwrap`, or `expect` in production code. Tests may use explicit
  assertions or `expect` only when the failure text is test-local and contains no
  sensitive value.
- No schema field may use unconstrained `String`. All caller bytes, typed drafts,
  collections, temporary sort views, canonical buffers, and storage-test iterators obey
  the schema-v1 resource envelope before allocation or mutation.
- The only v1 document kinds are `fixture`, `expected_policy`, `run`, and
  `index_entry`. Unknown fields, duplicate keys, floats, exponent numbers, nullable
  values, maps, untagged unions, and noncanonical byte forms fail closed.
- Preserve the normative registry shape: exactly 75 unique body rows, exactly six cells
  per row, and exactly the same 34 stable codes as the registry code set. The tracked
  spec owns exact summaries, pointers, ranks, and field/variant order.
- No wire or API may contain a verdict, support, certification, threshold, raw command,
  raw argument, environment value, raw log, transcript, prompt, free text, absolute
  path, URL, host/user/network identity, serial, or credential.
- `EvidencePublishCapability` and `EvidenceReadCapability` are sealed,
  non-interconvertible profiles. Read qualification never probes a publish primitive.
- Every S14 publication, durable-read, and recorded-read operation uses one precedence
  chain. Publication starts with the platform gate (Windows stops unsupported), then
  publish-profile/root qualification -> bounded process gate -> its verified lock
  chain/leaf -> OS lease. Publication's lock branch is create-or-reopen ->
  same-descriptor verification -> lock-file barrier -> `locks` parent barrier -> seal;
  each read branch instead classifies/reopens the required existing chain/leaf and
  seals it without create or barrier. No lock-chain/leaf observation, create, reopen,
  barrier, sealing, or lease call may precede the process gate.
- Phase 2 exposes no production positive constructor for
  `EvidencePublishCapability` or `ArtifactCommitCapability`. Windows publication is
  unconditionally `evidence.storage_unsupported` before any storage operation.
- Portable contract CI is not hardware evidence. A fake/test adapter is not a
  production filesystem adapter. Passing parser/storage-model tests does not establish
  ASR, backend, filesystem, device, Windows durability, or OpenLess compatibility.
- Every production behavior starts with a focused failing test whose expected failure
  is recorded. A test that passes before implementation is not acceptable RED evidence.
- Run Cargo with a quoted external target directory because the checkout path contains
  `:`. Every independent RED, GREEN, dependency-review, reviewer, CI, and integration
  shell block sets and exports its own target, normally
  `"${TMPDIR:-/tmp}/nativeinfer-phase2-<scope>-target"`; no block inherits a target
  variable or build state from an earlier block.
- Preserve unrelated user/agent changes. Each task owns only its listed files; if a
  concurrently changed file overlaps, stop that task and ask the Coordinator to
  re-scope rather than reverting another agent.
- Commits shown below are future implementation savepoints after Gate 0.5. They do not
  assert that either planning document is tracked in the author's current worktree;
  the plan author does not stage or commit this planning change.

## Agent-Team Gate Used by Every Task

Each task has four independent roles and one Main acceptance point:

1. **Developer** implements only the task's file scope and submits a Module
   Implementation Report.
2. **Validator** checks the complete task diff against the tracked design and the
   task's acceptance list; it does not rely on the Developer's interpretation.
3. **Rust Reviewer** checks type-state reachability, error handling, resource bounds,
   API visibility, dependency direction, and the absence of production panics/unsafe.
4. **Security Reviewer** checks untrusted-input limits, redaction, path/storage
   confinement, mutation/abort behavior, and capability-construction boundaries.
5. **Coordinator** returns any FAIL to a fresh Developer, reruns affected tests plus
   the task gate, and repeats all three reviews. Main accepts the task only with
   Validator/Rust/Security PASS.

Before Main accepts any task that touches production Rust, the Rust Reviewer also runs
the production-only panic-policy gate (tests are intentionally excluded because
test-local `expect` is permitted):

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="$(mktemp -d "${TMPDIR:-/tmp}/nativeinfer-phase2-review-XXXXXXXX")"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-core --lib --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --lib --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used
```

The applicable crate must also retain `#![forbid(unsafe_code)]`; a missing package in
Task 1's intended RED is the only time the second command is deferred until GREEN.

Every Module Implementation Report contains: objective; commit(s); exact changed
files; interfaces added/changed; observed RED command and first relevant failure;
GREEN/refactor commands and results; local OS/architecture; security and resource
properties; skipped or remote-only checks; limitations; and evidence paths. It must not
contain environment dumps, credentials, user/project/content absolute paths, raw test
inputs, or claims about unrun CI/hardware. A redacted external target template rooted
at `${TMPDIR:-/tmp}` is allowed; a report records its scope label, not a dynamic host
path.

## Planned File Map

| Path | Responsibility |
|---|---|
| `Cargo.toml` / `Cargo.lock` | Add the private contract crate and one reviewed hash dependency. |
| `crates/nativeinfer-core/src/portable.rs` | Shared validated portable path/segment types and opaque case-fold identity key. |
| `crates/nativeinfer-core/src/manifest.rs` | Reuse shared portable validation without changing legacy behavior. |
| `crates/nativeinfer-spike-contract/Cargo.toml` | Private crate metadata and dependencies. |
| `crates/nativeinfer-spike-contract/src/lib.rs` | Minimal public re-exports and crate-wide `forbid(unsafe_code)`. |
| `crates/nativeinfer-spike-contract/src/error.rs` | Stable code/summary/safe-pointer error value. |
| `crates/nativeinfer-spike-contract/src/limits.rs` | Exact schema-v1 resource constants and checked/fallible helpers. |
| `crates/nativeinfer-spike-contract/src/primitives.rs` | Validated scalar, ID, digest, reference, and storage-key newtypes. |
| `crates/nativeinfer-spike-contract/src/document.rs` | Exact public typed construction graph plus private validated v1 documents and read-only accessors. |
| `crates/nativeinfer-spike-contract/src/wire.rs` | Bounded streaming preflight, duplicate-preserving AST, S2-S8 materialization. |
| `crates/nativeinfer-spike-contract/src/canonical.rs` | Schema-ordered compact writer, exact canonical comparison, SHA-256. |
| `crates/nativeinfer-spike-contract/src/registry.rs` | Exhaustive invariant catalog, ranks, summaries, and safe pointer templates. |
| `crates/nativeinfer-spike-contract/src/semantic.rs` | S9 local/resource/graph/scenario/measurement/comparison validation. |
| `crates/nativeinfer-spike-contract/src/cross_document.rs` | S11 fixture-policy and run-catalog joins. |
| `crates/nativeinfer-spike-contract/src/publication.rs` | S12 index/source binding and publication typestates. |
| `crates/nativeinfer-spike-contract/src/storage.rs` | Sealed S14 profiles, recorder protocol, durable reopen, and transaction model. |
| `crates/nativeinfer-spike-contract/src/export.rs` | S13 reference-validated sets and negative-only approval/export boundary. |
| `crates/nativeinfer-spike-contract/tests/*.rs` | Public contract, parity, conformance, generated-property, and operation-spy tests. |
| `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/` | Standalone locked no-`cfg(test)` Cargo workspace and public-surface compile-pass/fail sources. |
| `crates/nativeinfer-spike-contract/tests/fixtures/conformance/v1/` | Synthetic canonical/noncanonical metadata-only goldens; never audio or real evidence. |
| `docs/evidence/phase2-asr-contract.md` | Exact implementation/verification ledger without raw evidence or support claims. |

---

### Task 1: Private Crate Skeleton and Dependency Boundary

**Files:**
- Modify: `Cargo.toml`
- Modify: `Cargo.lock` only through Cargo
- Create: `crates/nativeinfer-spike-contract/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/tests/crate_boundary.rs`

**Interfaces:**
- Produces a workspace-private crate named `nativeinfer-spike-contract`,
  `publish = false`, with `#![forbid(unsafe_code)]`.
- Produces no public contract item in this task; the exact tracked-spec API is added
  only when its validated implementation exists. There is no placeholder parser,
  storage capability, export, backend, CLI, or service interface.
- Depends on `nativeinfer-core`, `serde`, `serde_json`, and `thiserror`; adds no new
  runtime dependency yet.

- [ ] **Step 1: Write the crate-boundary test before the package exists**

Create only the future `crate_boundary.rs` path first. Its test reads Cargo metadata and
asserts package name, `publish = false`, the one-way dependency, and absence of a service
edge. Do not yet add the package manifest or workspace member.

- [ ] **Step 2: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-01-red-target"
export NATIVEINFER_PHASE2_TARGET
RED_LOG="$NATIVEINFER_PHASE2_TARGET/crate-boundary.log"
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test crate_boundary --locked >"$RED_LOG" 2>&1
RED_STATUS=$?
RED_FAILURES=0
test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
rg -F -q 'package ID specification `nativeinfer-spike-contract` did not match any packages' "$RED_LOG" || RED_FAILURES=$((RED_FAILURES + 1))
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because the package does not yet exist. Record the first package error;
for this structural task, package-not-found is the exact intended RED.

- [ ] **Step 3: Implement the minimal crate root and refresh the lock through Cargo**

Add the package manifest, root member, and crate docs that state experimental/private
scope; keep every contract module/item private or nonexistent. Do not create empty
backend, service, recorder-adapter, or public-SDK modules. Refresh only the workspace
package section of `Cargo.lock` through this one unlocked scaffold command, inspect the
diff, and use `--locked` thereafter:

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-01-scaffold-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo check -p nativeinfer-spike-contract --lib
```

- [ ] **Step 4: Verify GREEN and dependency direction**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-01-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test crate_boundary --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo metadata --locked --format-version 1 --no-deps
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo check --workspace --all-targets --locked
git diff --check
```

Expected: PASS; metadata lists three workspace members, the new crate depends on core,
and neither core nor service depends on the new crate.

- [ ] **Step 5: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-01-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add Cargo.toml Cargo.lock crates/nativeinfer-spike-contract
git commit -m "feat(evidence): add private contract crate"
```

- [ ] **Step 6: Submit the Task 1 report and obtain all reviews**

Validator checks scope/dependency direction; Rust checks crate visibility and no
placeholder panics; Security checks `publish = false` and absence of storage/network
surfaces. Task 2 is blocked until all three reports PASS and Main accepts the module.

---

### Task 2: Shared Portable Primitives and Validated Evidence Newtypes

**Files:**
- Create: `crates/nativeinfer-core/src/portable.rs`
- Modify: `crates/nativeinfer-core/src/lib.rs`
- Modify: `crates/nativeinfer-core/src/manifest.rs`
- Create: `crates/nativeinfer-spike-contract/src/error.rs`
- Create: `crates/nativeinfer-spike-contract/src/limits.rs`
- Create: `crates/nativeinfer-spike-contract/src/primitives.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/tests/portable_parity.rs`
- Create: `crates/nativeinfer-spike-contract/tests/primitive_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock` only through Cargo
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/src/main.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/raw_scalar.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/raw_portable_path.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/portable_value_traits.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/portable_identity_serde.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/portable_error_detail.rs`

**Interfaces:**
- Core adds exactly the existing design names below—never a `PortableRelativePath`
  rename or alias:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortablePathErrorKind {
    InvalidPortableRef,
    ResourceLimit,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PortablePathError {
    kind: PortablePathErrorKind,
}

pub struct ValidatedPortablePath {
    spelling: String,
    identity_key: PortablePathIdentityKey,
}

pub struct ValidatedPortablePathSegment {
    spelling: String,
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortablePathIdentityKey {
    folded_spelling: String,
}

impl PortablePathError {
    pub const fn kind(&self) -> PortablePathErrorKind;
}

impl ValidatedPortablePath {
    pub fn parse(input: &str) -> Result<Self, PortablePathError>;
    pub fn as_str(&self) -> &str;
    pub fn identity_key(&self) -> &PortablePathIdentityKey;
}

impl ValidatedPortablePathSegment {
    pub fn parse(input: &str) -> Result<Self, PortablePathError>;
    pub fn as_str(&self) -> &str;
}
```

  All three nominal fields are private and their derive/trait allowlists are exact.
  `ValidatedPortablePath` and `ValidatedPortablePathSegment` implement no explicit
  semantic trait and expose no inherent item beyond the written parse/accessor surface.
  `PortablePathIdentityKey` implements only
  `Eq + PartialEq + Ord + PartialOrd + Hash`; it is an owned, nonserialized value with
  no parse/constructor/string/byte accessor and no conversion back to a path. None of
  the three implements `Clone`, `Copy`, `Debug`, `Display`, Serde, `AsRef`, `Deref`,
  `From`, `TryFrom`, or another accessor/conversion; compiler auto traits do not add a
  construction or inspection surface. The two `as_str` methods are the only string
  accessors, and `identity_key()` borrows the precomputed key without allocation or
  failure. Callers move a nominal value or parse a distinct value and handle
  `PortablePathError`. Construction computes exact spelling/folded byte counts, calls
  `String::try_reserve_exact` before writing each private buffer, and never lets a push
  grow beyond the accepted reservation. No public Foundation type, function, trait
  implementation, field, or alias beyond this exact manifest is introduced.
- `PortablePathError` stores only its kind. Its exact `Display` is
  `portable path is invalid` or
  `portable path construction exceeds a resource limit`; exact `Debug` is
  `PortablePathError { kind: InvalidPortableRef }` or
  `PortablePathError { kind: ResourceLimit }`; `Error::source()` is `None`. It stores
  or exposes no input/path/segment/native error/allocation layout. Ordinary path
  rejection maps to `InvalidPortableRef`; construction or precomputed-identity-key
  allocation failure maps to `ResourceLimit`.
- Evidence adds the exact newtypes `JsonSafeU64`, `UnixMillis`, `Sha256Digest`,
  `ImmutableRevision`, `SafeToken`, `OpaqueId`, `SafeReferenceId`,
  `PortablePathSegmentId`, `PortableRelativeRef`,
  `EvidenceArtifactStorageKey`, `LanguageTag`, `AttemptNumber`, `ExitCode`, and
  `SignalNumber`.
- Primitive construction is the exact public surface below; it returns a stage-free
  error rather than claiming a registry stage or pointer:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveBuildError {
    InvalidValue,
    InvalidPortableRef,
    ResourceLimit,
}

impl JsonSafeU64     { pub fn new(value: u64) -> Result<Self, PrimitiveBuildError>; }
impl UnixMillis      { pub fn new(value: u64) -> Result<Self, PrimitiveBuildError>; }
impl AttemptNumber   { pub fn new(value: u64) -> Result<Self, PrimitiveBuildError>; }
impl ExitCode        { pub fn new(value: i64) -> Result<Self, PrimitiveBuildError>; }
impl SignalNumber    { pub fn new(value: u64) -> Result<Self, PrimitiveBuildError>; }

impl Sha256Digest               { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl ImmutableRevision          { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl SafeToken                  { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl OpaqueId                   { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl SafeReferenceId            { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl PortablePathSegmentId      { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl PortableRelativeRef        { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl EvidenceArtifactStorageKey { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl LanguageTag                { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }

impl JsonSafeU64   { pub fn get(&self) -> u64; }
impl UnixMillis    { pub fn get(&self) -> u64; }
impl AttemptNumber { pub fn get(&self) -> u64; }
impl ExitCode      { pub fn get(&self) -> i32; }
impl SignalNumber  { pub fn get(&self) -> u16; }

impl Sha256Digest               { pub fn as_str(&self) -> &str; }
impl ImmutableRevision          { pub fn as_str(&self) -> &str; }
impl SafeToken                  { pub fn as_str(&self) -> &str; }
impl OpaqueId                   { pub fn as_str(&self) -> &str; }
impl SafeReferenceId            { pub fn as_str(&self) -> &str; }
impl PortablePathSegmentId      { pub fn as_str(&self) -> &str; }
impl PortableRelativeRef        { pub fn as_str(&self) -> &str; }
impl EvidenceArtifactStorageKey { pub fn as_str(&self) -> &str; }
impl LanguageTag                { pub fn as_str(&self) -> &str; }
impl PortableRelativeRef {
    pub fn identity_key(&self) -> &PortablePathIdentityKey;
}
```

- `JsonSafeU64`, `UnixMillis`, and `AttemptNumber` expose `get() -> u64`;
  `ExitCode` exposes `get() -> i32`; `SignalNumber` exposes `get() -> u16`. The nine
  string-backed primitives expose only `as_str() -> &str`, and
  `PortableRelativeRef` additionally exposes the borrowed, nonserialized
  `identity_key() -> &PortablePathIdentityKey`. No raw-value alternate constructor,
  mutable accessor, or Serde construction path is public.
- `PrimitiveBuildError` has only the fixed `Display` messages
  `evidence primitive value is invalid`, `evidence portable reference is invalid`,
  and `evidence primitive construction exceeds a resource limit`; it implements
  `std::error::Error` with `source() == None`, exposes no caller text/path/value/custom
  message, and never converts allocation failure into a lexical failure.
- The separate closed `EvidenceError` representation begins here and is completed by
  the Task 5 registry. It exposes exactly `code() -> &'static str`,
  `summary() -> &'static str`, and `pointer() -> &str`; `Display` is exactly the
  summary, `Debug` contains only the type name and selected triple, and
  `Error::source()` is `None`. Rejected values and dependency/OS messages are never
  public.

- [ ] **Step 1: Add parity and boundary tests first**

Write one shared valid/invalid segment/path corpus and feed it through the new core API,
model manifest parser, runtime manifest parser, and evidence primitive newtypes. This
task owns the primitive half of the corpus only; Task 5 must reuse the same cases
through the public evidence document parsers before parity is complete. Add exact 96/97,
128/129, 240/241-byte and 16/17-segment boundaries; reserved Windows names including
superscript aliases; `.`/`..`; slash/backslash/colon/control/space cases; case aliases;
and reserved first storage-key segments. Prove
`EvidenceArtifactStorageKey::parse("r/x")` succeeds without a containing run, while
Task 5 owns the contextual case-folded conflict with containing run ID `r` as S9
`PATH-PORTABLE`. Prove `OpaqueId` equality is byte-exact and case-sensitive while
portable identity keys ASCII-fold.

Run the same allocation-fault cases through both core constructors, including
identity-key precomputation inside path construction, both manifest parsers, and
evidence primitives. Once parse succeeds, `identity_key()` is an infallible borrow
with no recomputation/fault site. Independently inject each exact spelling, segment,
and folded-key `String::try_reserve_exact` site and assert no write/push grows an
unreserved buffer. Core reports
`PortablePathErrorKind::ResourceLimit`; each legacy manifest parser preserves its
existing public `ManifestError::UnsafePath` mapping; evidence primitives report
`PrimitiveBuildError::ResourceLimit`. Assert exact portable error kind, both `as_str`
return types, borrowed identity-key return type, fixed `PortablePathError`
`Display`/`Debug`, `source() == None`, and absence of the rejected input across every
privacy surface.

Exercise all five numeric `new` functions and all nine string `parse` functions at
their exact valid/invalid boundaries, including every `get`, `as_str`, and
`identity_key` signature. Inject each fallible string allocation failure and assert
`ResourceLimit`; assert every path-composition/identity failure is
`InvalidPortableRef`, every other lexical/range failure is `InvalidValue`, every fixed
message is exact, and rejected input is absent from `Display`, `Debug`, and `source`.
These context-free invalid values stop at their constructor: record the exact
`PrimitiveBuildError` and shared rejected predicate, but do not fabricate a typed
draft/document candidate or claim an `EvidenceError` code/summary/pointer. Task 5 owns
the separate wire-side S7 registry mapping for the same invalid predicate.
The standalone downstream-workspace harness invokes a separate nested Cargo workspace
with its own `[workspace]`, lockfile, direct path dependencies on the normal
`nativeinfer-core` and contract library builds,
using `cargo check --locked --offline` with no test cfg. It proves `src/main.rs`
constructs all 14 evidence primitives, both exact core portable types, and parsed model
and runtime manifests through only public Rust surfaces. It pins
`ValidatedPortablePath::as_str` and `ValidatedPortablePathSegment::as_str` to `&str`,
`identity_key` to `&PortablePathIdentityKey`, and `kind` to
`PortablePathErrorKind`; obtains two independently owned paths/segments only through
two checked parse calls; moves nominal values without a clone; and uses
`Eq + PartialEq + Ord + PartialOrd + Hash` only through a borrowed identity key. It also
type-checks both error-kind variants and the exact
`Display`/`Debug`/`Error::source` error surface. Its `raw_scalar.rs`,
`raw_portable_path.rs`, `portable_value_traits.rs`,
`portable_identity_serde.rs`, and
`portable_error_detail.rs` companions must fail for raw scalar/integer substitution,
private-field construction; `Clone`/`Copy`/`Debug`/`Display`/Serde/`AsRef`/`Deref`/
`From`/`TryFrom` plus equality/ordering/hashing on path or segment;
`Clone`/`Copy`/`Debug`/`Display`/Serde/conversion or an accessor on the identity key;
coercing either borrowed identity accessor into an owned-key return; and any error
field or caller/native-source/custom-detail accessor
beyond the standard `Error::source() == None`. Each forbidden nominal/trait case has
an asserted diagnostic anchor, not merely a missing crate, unrelated name, or an
earlier error in the same source.
The harness runs cases
serially with a dedicated external target directory and never edits a checked-in
source while testing.

- [ ] **Step 2: Generate and review the nested test-workspace lockfile**

This lockfile is test scaffolding, not production behavior and not GREEN evidence.
Generate it only after the test-only nested manifest and positive/negative sources
exist. Review the complete isolated resolution before any `--locked --offline` RED:

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-02-lock-review-target"
export NATIVEINFER_PHASE2_TARGET
DOWNSTREAM_MANIFEST="crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo generate-lockfile --manifest-path "$DOWNSTREAM_MANIFEST" --offline
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo metadata --manifest-path "$DOWNSTREAM_MANIFEST" --locked --offline --format-version 1 --no-deps >"$NATIVEINFER_PHASE2_TARGET/metadata.json"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo tree --manifest-path "$DOWNSTREAM_MANIFEST" --locked --offline >"$NATIVEINFER_PHASE2_TARGET/tree.txt"
rg -F -q 'nativeinfer-core' "$NATIVEINFER_PHASE2_TARGET/tree.txt"
rg -F -q 'nativeinfer-spike-contract' "$NATIVEINFER_PHASE2_TARGET/tree.txt"
shasum -a 256 crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock
git diff --check
```

Expected: PASS for lock generation and review only. The tree contains the two intended
path dependencies and no backend/native/HTTP/async package. This step neither compiles
the missing primitive APIs nor satisfies RED/GREEN.

- [ ] **Step 3: Run and record RED without losing any observation**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-02-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
DOWNSTREAM_MANIFEST="crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red portable-parity 'unresolved import `nativeinfer_core::portable`' cargo test -p nativeinfer-spike-contract --test portable_parity --locked
assert_red primitive-contract 'unresolved import `nativeinfer_spike_contract::Sha256Digest`' cargo test -p nativeinfer-spike-contract --test primitive_contract --locked
assert_red downstream-public-surface 'unresolved import `nativeinfer_spike_contract::Sha256Digest`' cargo check --manifest-path "$DOWNSTREAM_MANIFEST" --bin downstream-public-surface --locked --offline
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because `nativeinfer_core::portable` and evidence primitive constructors
do not exist. Record the parity, primitive-runtime, and downstream compile-pass focused
failures separately. The two direct unresolved-import
diagnostics prove missing APIs; a package, manifest, lock, network, or path failure is
not accepted. Run the diagnostic-pinned negative binaries only after GREEN makes the
referenced public API exist, so missing imports cannot masquerade as privacy evidence.

- [ ] **Step 4: Extract, do not copy, the Foundation path algorithm**

Move the current manifest path/segment/device-name logic into `portable.rs`. Refactor
manifest validation and duplicate detection to call the shared parsed path and identity
key. Map both shared error kinds back to the existing `ManifestError::UnsafePath`, preserve the
second raw duplicate path, and keep all manifest codes, messages, accessors, and
serialized bytes unchanged. Build each exact private `String` only after its final
spelling/folded byte count is known and `try_reserve_exact` succeeds; the subsequent
writes must remain within that reservation.

- [ ] **Step 5: Implement evidence primitives and exact resource helpers**

Use private newtype fields and only the exact public constructors/accessors above.
Enforce JSON-safe integer ranges, fixed lowercase hashes/revisions, exact alphabets and
byte lengths, lowercase path IDs, language tags, and context-free/global-reserved
storage namespace lexical restrictions. `EvidenceArtifactStorageKey::parse` has no
containing run and therefore must not reject a first segment that could equal a future
run ID; the only such rejection is Task 5 S9 `PATH-PORTABLE`. All internal allocations
use checked length and `try_reserve`; primitive-construction allocation failure maps to
`PrimitiveBuildError::ResourceLimit`. Later byte parsing maps its corresponding
context-free registry condition to `evidence.resource_limit` and its registered safe
pointer. A direct constructor failure never enters draft promotion; only a
successfully constructed primitive can reach Task 5's field-specific draft checks.

Declare the nested downstream package's positive and negative sources as separate
explicit binaries with automatic binary discovery disabled. Generate its lockfile once
through Cargo, inspect it against the root resolution, then make every harness
invocation locked and offline; each negative binary is checked independently and its
stderr is matched to an exact stable diagnostic anchor.

- [ ] **Step 6: Verify GREEN and Foundation regression**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-02-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test portable_parity --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test primitive_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract primitive_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-core --test manifest_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-core --test planner_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy --workspace --all-targets --locked -- -D warnings
git diff --check
```

Expected: all PASS; the legacy manifest corpus remains byte-for-byte and behaviorally
unchanged, including second-raw-path errors.

- [ ] **Step 7: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-02-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-core crates/nativeinfer-spike-contract
git commit -m "feat(core): share portable evidence primitives"
```

- [ ] **Step 8: Submit the Task 2 report and obtain all reviews**

Validator compares every primitive constructor/accessor, fixed error, downstream
compile witness, boundary, and parity result to the spec. Rust checks newtype privacy,
the three exact portable nominal declarations/trait allowlists, exact return types,
and non-duplicated path logic. Security checks path identity,
context-free storage-key construction versus contextual S9 ownership, allocation
failure, and redacted errors. All three must PASS before Task 3.

---

### Task 3: Bounded Strict Wire Parser and Exact V1 Construction Catalog

**Files:**
- Create: `crates/nativeinfer-spike-contract/src/document.rs`
- Create: `crates/nativeinfer-spike-contract/src/wire.rs`
- Modify: `crates/nativeinfer-spike-contract/src/error.rs`
- Modify: `crates/nativeinfer-spike-contract/src/limits.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/src/wire/tests.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/src/main.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/document_literal.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/validated_derived_literal.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/derived_digest.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/draft_serde.rs`

**Interfaces:**
- Adds crate-private `wire::bounded_preflight(&[u8])` and duplicate-preserving audited
  AST APIs; neither symbol is re-exported.
- Defines all 57 named schema-v1 wire types in both exact tracked catalogs. The four
  validated document representations have private fields. The seven derived validated
  identifiers `SanitizedBuildRecipe`, `ExecutionArtifactIdentity`, `SubjectIdentity`,
  `Acquisition`, `ComponentAcquisitionFacts`, `SanitizedInvocation`, and
  `InvocationRecord` are also expressly excluded from public construction. Every
  remaining record/sum that the normative public Rust construction manifest lists is
  respectively a public struct or closed enum with exactly its cataloged typed
  fields/variants/payloads; and
  `Observation<T>` is exactly `Observed(T)`, `NotAttempted(NotAttemptedReason)`, or
  `Unavailable(UnavailableReason)`.
- Implements the tracked **Normative public Rust construction manifest** literally.
  Every listed scalar enum derives only `Clone, Copy, Debug, Eq, PartialEq, Hash`, has
  exactly its declared Rust variants, and has the sole inherent accessor
  `pub const fn as_str(&self) -> &'static str`; there is no `Unknown`, integer repr,
  `FromStr`, open string, `Default`, or non-exhaustive variant. Each public record has
  exactly the manifest's public fields/order and only a struct literal/direct field
  access. Each public structural sum has exactly the manifest's variants/named
  payloads and only variant construction/exhaustive matching—no inferred name,
  constructor, getter, builder, conversion, or Serde surface.
- `FixtureDraft` and `ExpectedPolicyDraft` are public-field construction structs that
  mirror their document catalogs after omitting only the fixed `schema_version` and
  `document_kind` headers. Their exact fields are:

```rust
pub struct FixtureDraft {
    pub fixture_id: PortablePathSegmentId,
    pub fixture_version: PortablePathSegmentId,
    pub fixture_kind: FixtureKind,
    pub input_identity: InputIdentity,
    pub source: FixtureSource,
    pub privacy_class: PrivacyClass,
    pub access_class: AccessClass,
    pub expected_policy_ref: PortableRelativeRef,
}

pub struct ExpectedPolicyDraft {
    pub fixture_id: PortablePathSegmentId,
    pub fixture_version: PortablePathSegmentId,
    pub fixture_content_sha256: Sha256Digest,
    pub expectation: PolicyExpectation,
    pub access_class: AccessClass,
}
```

- `RunDraft` uses exactly eight named construction types: the three digest-omitting
  leaves `SanitizedBuildRecipeDraft`, `ExecutionArtifactIdentityDraft`, and
  `InvocationRecordDraft`; the four exact carrier replacements
  `SubjectIdentityDraft`, `AcquisitionDraft`, `ComponentAcquisitionFactsDraft`, and
  `SanitizedInvocationDraft`; and top-level `RunDraft`. The exact graph is:

```rust
pub struct SanitizedBuildRecipeDraft {
    pub recipe_template_id: SafeReferenceId,
    pub recipe_template_revision: ImmutableRevision,
    pub input_artifact_content_set_sha256s: Vec<Sha256Digest>,
    pub options: Vec<BuildRecipeOption>,
    // canonical_recipe_sha256 is absent
}

pub struct ExecutionArtifactIdentityDraft {
    pub owner: ExecutionArtifactOwner,
    pub execution_format_id: SafeToken,
    pub relevant_quantization_id: SafeToken,
    pub selected_artifacts: Vec<SelectedExecutionArtifact>,
    // selected_artifact_content_set_sha256 is absent
}

pub struct SubjectIdentityDraft {
    pub subject_id: OpaqueId,
    pub logical_model: LogicalModelIdentity,
    pub model: ComponentIdentity,
    pub runtime: ComponentIdentity,
    pub conversion: ConversionIdentity,
    pub execution_artifact: ExecutionArtifactIdentityDraft,
    pub sources: Vec<SourceIdentity>,
    pub implementation_id: SafeToken,
}

pub enum AcquisitionDraft {
    SourceBuild {
        source: SourceIdentity,
        recipe: SanitizedBuildRecipeDraft,
        toolchains: Vec<SanitizedToolchainIdentity>,
        build_environment: BuildEnvironment,
        build_outcome: Observation<BuildOutcome>,
        clean_build_duration: Observation<Milliseconds>,
        bundle_size: Observation<ByteCount>,
        acquired_artifact_content_set_sha256: Observation<Sha256Digest>,
    },
    Prebuilt {
        source: SourceIdentity,
        bundle_size: Observation<ByteCount>,
        acquired_artifact_content_set_sha256: Observation<Sha256Digest>,
    },
    GeneratedConversion {
        source: SourceIdentity,
        recipe: SanitizedBuildRecipeDraft,
        toolchains: Vec<SanitizedToolchainIdentity>,
        build_environment: BuildEnvironment,
        build_outcome: Observation<BuildOutcome>,
        clean_build_duration: Observation<Milliseconds>,
        bundle_size: Observation<ByteCount>,
        acquired_artifact_content_set_sha256: Observation<Sha256Digest>,
    },
}

pub struct ComponentAcquisitionFactsDraft {
    pub component_role: ComponentRole,
    pub component_id: OpaqueId,
    pub component_revision: ImmutableRevision,
    pub component_artifact_content_set_sha256: Sha256Digest,
    pub acquisition: AcquisitionDraft,
}

pub struct SanitizedInvocationDraft {
    pub invocation_id: OpaqueId,
    pub command_template_id: SafeReferenceId,
    pub command_template_revision: ImmutableRevision,
    pub runner_artifact_content_set_sha256: Sha256Digest,
    pub subject_id: OpaqueId,
    pub logical_model: LogicalModelIdentity,
    pub runtime_artifact_content_set_sha256: Sha256Digest,
    pub conversion: InvocationConversion,
    pub execution_artifact: ExecutionArtifactIdentityDraft,
    pub target: InvocationTarget,
    pub fixture_identity: FixtureIdentity,
    pub options: Vec<InvocationOption>,
}

pub struct InvocationRecordDraft {
    pub invocation: SanitizedInvocationDraft,
    // sanitized_invocation_sha256 is absent
}

pub struct RunDraft {
    pub run_id: PortablePathSegmentId,
    pub recorded_at_unix_ms: UnixMillis,
    pub runner: ComponentIdentity,
    pub subjects: Vec<SubjectIdentityDraft>,
    pub component_acquisitions: Vec<ComponentAcquisitionFactsDraft>,
    pub environment: RedactedEnvironment,
    pub invocations: Vec<InvocationRecordDraft>,
    pub scenarios: Vec<ScenarioEvidence>,
    pub evidence_artifacts: Vec<EvidenceArtifact>,
    pub access_class: AccessClass,
}
```

  `SanitizedBuildRecipeDraft` omits only `canonical_recipe_sha256` from
  `SanitizedBuildRecipe`; `ExecutionArtifactIdentityDraft` omits only
  `selected_artifact_content_set_sha256`; `InvocationRecordDraft` omits only
  `sanitized_invocation_sha256`. Each of the four carrier drafts has the exact
  non-derived fields of its cataloged counterpart and replaces only the nested child
  with the immediately applicable named draft type. There is no generic draft alias,
  generic parameter, caller-supplied validated-child substitution, field replacement,
  or public promoted ancestor.
- Every construction collection takes owned `Vec<T>` in the cataloged field, never a
  public `SortedUnique` proof. Promotion must check that field's exact ceiling before
  any allocation, preserve input order through S9, reject duplicates, sort only
  catalog-declared sets, and privately construct the validated collection. No
  construction field is a raw string, raw JSON value, map, path string, or
  unconstrained integer.
- A typed construction value can contain only primitives that already passed their
  context-free constructor. Consequently no Draft represents a context-free invalid
  primitive and no Draft-side `EvidenceError` triple exists for that case. The schema
  catalog classifies each S7 predicate exactly once as either context-free primitive
  construction or a narrower field-specific rule evaluated during Task 5 promotion.
- Construction records/sums/drafts implement no `Serialize`/`Deserialize`, have no
  setter or alternate builder, cannot enter a document canonical writer or any
  cross-document/storage/export function, and promote only by moving a complete root
  draft into Task 5's matching `validate_*_draft` call.
- The validated derived identifiers are exactly `SanitizedBuildRecipe`,
  `ExecutionArtifactIdentity`, `SubjectIdentity`, `Acquisition`,
  `ComponentAcquisitionFacts`, `SanitizedInvocation`, and `InvocationRecord`. They are
  publicly nameable only as read-only document-accessor result types; fields,
  constructors, mutation, Serde, and generic conversions stay private.
- Does not yet expose a public document parser; structurally audited values cannot
  escape until Task 5 adds S9 and constructs opaque locally validated documents.

- [ ] **Step 1: Write S0-S8 parser tests before implementation**

Pin S0 independently for all four root parser paths, which remain crate-private until
Task 5 exposes them. Start from a smallest legal canonical document and add only
trailing JSON whitespace so the supplied input is exactly
`MAX_FIXTURE_DOCUMENT_RAW_BYTES = 1,048,576`,
`MAX_POLICY_DOCUMENT_RAW_BYTES = 1,048,576`,
`MAX_RUN_DOCUMENT_RAW_BYTES = 8,388,608`, or
`MAX_INDEX_DOCUMENT_RAW_BYTES = 65,536`. Each exact-maximum input must pass S0 and
trip a post-S0 continuation spy; Task 5 repeats it through S10 and pins only the
noncanonical-whitespace result. One additional whitespace byte must return the
`RES-DOCUMENT` triple before UTF-8, JSON, tokenizer, parser, AST, or allocation spies
fire. These raw-input constants are not canonical-writer limits or a requirement that
a naturally valid document have that canonical length. Then cover
malformed UTF-8/JSON, duplicate keys, non-object root,
missing/malformed headers, wrong kind/schema, mixed/prohibited/unknown/missing fields,
wrong JSON types, vocabulary/range/lexical failures, and private typed materialization.
Partition S7 fixtures in the generated catalog. For a context-free invalid token,
assert the internal wire candidate selects its registered S7 `EvidenceError` triple
and separately cite the exact Task 2 `PrimitiveBuildError`/predicate mapping; do not
construct or invoke a Draft. Reserve parser/Draft exact-triple parity cases for values
whose primitive constructor succeeds but whose owning field has a tighter S7 rule.
Generate a structural catalog that maps every tracked document/plain-struct/draft field
and tagged variant exactly once to its declaration order, JSON type, collection
cardinality, and S2-S8 owner; reject missing or duplicate catalog entries.
Generate a separate public-surface catalog directly from the tracked normative Rust
manifest. It must account exactly once for every constructible record/sum/scalar enum,
variant, payload, field type/order, construction form, and accessor, and map every wire
field either to that exact public input or to one expressly private derived validated
type. Missing and extra public items both fail.
Keep the Task 2 Foundation companion manifest exact while extending the evidence
catalog: path and segment retain no explicit semantic trait; the identity key remains
exactly `Eq + PartialEq + Ord + PartialOrd + Hash`; and no construction record/sum may
accidentally introduce a public `Debug`, Serde, comparison, or conversion route for a
contained portable value.
Pin the easy-to-confuse declarations explicitly: `RunDocument.run_id` uses
`PortablePathSegmentId`, `recorded_at_unix_ms` uses `UnixMillis`, and `runner` uses
`ComponentIdentity`; every index field uses its cataloged newtype;
`FixtureSource` and `ReferenceSourceIdentity` keep distinct shapes;
`FailureObservation.runner_code` is `SafeToken`; and every `ScenarioSetup` method,
revision, target, count, and sample field has its literal manifest type. The tracked
manifest, not implementation-source introspection, is the expected side of each
compile witness.
Add adjacent-stage multi-defects and same-byte priority: resource before duplicate,
duplicate before syntax. Add depth 32/33, node 131072/131073, object 256/257, generic
array 4096/4097, string 4096/4097 encoded bytes, and number-token 32/33 cases using
bounded test generators rather than huge checked-in files.

Extend the standalone downstream source so it covers all 57 catalog entries and
constructs every record/sum shape that the normative public construction manifest
actually exposes, exhaustively matches every public structural-sum variant, and
constructs/exhaustively matches all closed scalar vocabulary variants while calling
every scalar `as_str`. It must prove the seven derived validated counterparts named
above have no public construction surface and use only their exact named Draft
replacements for bottom-up promotion; then cover
`Observation<T>` variants, the complete
fixture/policy drafts, and a run draft containing the exact eight-type ancestor graph.
The run must traverse a deep `SourceBuild` recipe, subject execution artifact, and
invocation execution artifact. The catalog compiler test must fail if a type/variant
is missing, duplicated, substituted with a generic alias, or accepts a non-`Vec`
collection. Add isolated compile-fail cases for public validated-document literals,
literal/construction attempts for each of the seven publicly nameable but
constructor-private derived validated types, each of the three caller-supplied derived
digests, and draft Serde. Assert diagnostic anchors that prove the intended
privacy/trait boundary rather than an unrelated syntax or missing-name failure.

- [ ] **Step 2: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-03-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red bounded-wire 'cannot find function `bounded_preflight`' cargo test -p nativeinfer-spike-contract wire::tests --lib --locked
assert_red construction-catalog 'unresolved import `nativeinfer_spike_contract::InputIdentity`' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract construction_catalog --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL on the absent bounded wire entrypoint/schema catalog and on the missing
exact construction graph. A failure from plain `serde_json::Value` overwrite is not
accepted as parser RED; a downstream failure caused only by a missing public re-export
is not accepted as proof of a specific compile-fail boundary.

- [ ] **Step 3: Implement bounded streaming preflight**

Check raw byte maximum before UTF-8. Stream tokens with a maximum-32 container stack,
count keys and all scalar/container nodes, reject overlong string/number tokens before
decoding/allocation, and preserve the earliest decisive input byte. At every stack,
key, AST, or collection allocation use `try_reserve`; never use `read_to_end` or expose
allocator/parser wording.

- [ ] **Step 4: Implement the duplicate-preserving AST and S2-S8 catalog**

Repeat resource checks while building the retained tree, reject duplicate keys before
conversion, traverse only the finite declaration catalog, and materialize into private
validated representations only after S2-S7 pass. Keep every validated document field
private; provide only crate-private access needed by later validators. Implement the
exact public construction records/sums and eight-type run ancestor graph separately;
do not reuse a construction value as proof of any parse/validation stage and do not
synthesize a Draft from a context-free primitive rejection. Keep all
construction collections as `Vec<T>` until Task 5 promotion checks their exact limits,
deduplicates, and sorts only declared sets.

- [ ] **Step 5: Verify GREEN and bounded behavior**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-03-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract wire::tests --lib --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract construction_catalog --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: PASS with exact code/summary/pointer triples and no dynamic input in a
pointer. The no-test-cfg downstream pass constructs the entire public typed input
graph. Confirm a successful structural parse or a public draft still cannot
construct/export a `FixtureDocument`, `ExpectedPolicyDocument`, `RunDocument`, or
`IndexEntryDocument`; the three derived digest fields and draft Serde remain
unreachable.

- [ ] **Step 6: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-03-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): add bounded strict wire parser"
```

- [ ] **Step 7: Submit the Task 3 report and obtain all reviews**

Validator checks the four exact S0/max+1 cases, every stage, both 57-type catalog
projections, every manifest-exposed construction shape/variant, all seven derived
validated constructor exclusions, and all eight named run ancestors. Rust checks
public-input versus private-validated separation,
`Vec` ownership, fallible allocation, and absence of generic/substitution shortcuts.
Security checks parser denial-of-service bounds, prohibited vocabulary, duplicate
preservation, construction bypasses, and redaction. All must PASS.

---

### Task 4: Canonical JSON and SHA-256 Contract

**Files:**
- Modify: `Cargo.toml`
- Modify: `Cargo.lock` only through Cargo
- Modify: `crates/nativeinfer-spike-contract/Cargo.toml`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock` only through Cargo
- Create: `crates/nativeinfer-spike-contract/src/canonical.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/hash.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/model.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/order.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/schema.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/test_support.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/tests.rs`
- Create: `crates/nativeinfer-spike-contract/src/canonical/writer.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/crate_boundary.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `docs/HANDOFF.md`
- Modify: `docs/superpowers/plans/2026-08-10-nativeinfer-phase2-asr-evidence.md`
- Modify: `docs/superpowers/specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md`

**Interfaces:**
- Adds a private fallible canonical writer and exact canonical-byte comparator.
- Keeps document writer/hash entrypoints crate-private in this task; Task 5 exposes the
  exact tracked-spec public signatures only after it can supply opaque locally
  validated values.
- Adds workspace dependency `sha2 = "=0.11.0"` only after exact lock resolution, MSRV,
  source, and MIT OR Apache-2.0 license review are recorded.

- [ ] **Step 1: Write canonical byte/hash goldens before adding `sha2`**

Use crate-internal audited values to cover one object per plain struct and every tagged
variant. Assert compact UTF-8, schema declaration order, set sorting, ordered-sequence
preservation, integer-only numbers, no whitespace/BOM/newline, exact `state`/`kind`
tag order, and fixed digest bytes. Add noncanonical field order, set order, whitespace,
escape, and newline negatives. Before implementation, add the four root-writer private-
limit goldens: the document's actual canonical length succeeds, `actual_len - 1`
selects `RES-CANONICAL` at `/$resource` with zero output allocation/prefix, checked
size overflow fails identically, and post-count `try_reserve` failure returns no
prefix. Generate the exact 403-row field/variant/collection boundary catalog. For 401
rows, place only the target boundary at its schema maximum in the smallest schema-
legal enclosing root. “Schema-legal” means every non-target field, variant, and
collection has its closed shape, exact type, and legal cardinality and every earlier
global resource envelope needed to reach the target passes; it does not claim that S9
derived digests or semantic/category/coupling relations are real. A test-owned exact
byte/node/depth counter, independent of the production counter/writer/hash, proves the
complete root remains within every production envelope and records its exact canonical
length and registered boundary behavior. No row combines unrelated maxima or claims
their Cartesian product fits a root ceiling.

Generate the enclosing-root selection rather than choosing it by hand. Define the
strict recursive complete-value key
`CanonicalMinimumKey(v) = (canonical_len(v), canonical_bytes(v), declaration_rank(v))`.
Compare length numerically, complete canonical bytes unsigned-byte lexicographically,
and only then the declaration-rank vector: root rank
`fixture -> expected_policy -> run -> index_entry`, followed by depth-first field and
closed-variant ranks from Canonical JSON and Complete Wire Order. Every comparison uses
the complete candidate, never only the target, pointer spelling, or an S9-convenient
projection.

Enumerate every document root, closed-sum variant, and declaration path that can
contain the target role. Recursively minimize every non-target child of a fixed-order
plain structure. At ordered cardinality `N`, repeat the recursively minimum complete
element in non-target positions; when the target is inside an element, enumerate every
eligible target position and select by the complete-value key. At set cardinality `N`,
enumerate every normative logical-key class and recursively build its conditional-
minimum complete element. Use the raw-ASCII-byte-earliest valid spelling for a portable-
fold class and exact validated UTF-8 bytes for each case-distinct `OpaqueId` class. For
each forced-target branch, first fix the conditional target element, exclude its class,
and set the remaining count to `K = N - 1`; an unforced branch uses `K = N`, and forced
`N = 1` has `K = 0`.

Element length establishes only the additive frontier. Choose the least cutoff length
with at least `K` eligible classes at or below it. Every shorter class is mandatory,
every equal-length class belongs to the complete cutoff pool, and every longer class is
excluded only by its strict total-length lower bound. Candidate subsets contain every
mandatory class and enough cutoff-pool classes to reach `K`, plus the fixed target when
present; `K = 0` has empty cutoff/mandatory/pool sets. Normative-writer-sort each
candidate's complete elements, serialize the entire collection including brackets and
commas, and minimize its
`(total_canonical_len, complete_canonical_collection_bytes,
declaration_and_class_vector)` key. Complete unsigned collection bytes decide before
the final vector of enclosing declaration ranks, selected logical classes in normative
class order, and conditional-representative declaration ranks. No per-element tuple,
sorted element prefix, or other element projection may choose among equal-length
subsets; the writer comparator orders a candidate but never selects it.

Make the finite search constructive: emit all mandatory-below-cutoff classes, a
complete finite representation of the equal-length pool, and a lower-bound certificate
for every omitted grammar partition. Branch-and-bound may omit a subset only with a
certificate that its best fully serialized collection key cannot beat the winner;
sampling classes, stopping after `K` short elements, or proving only an element-level
bound fails. Unrelated collections use their minimum legal cardinality.

Freeze the declaration-ordered `CollectionProofId` universe. The 17
`SetFrontierProof` IDs are exactly `LanguageTags`, `ComponentArtifacts`,
`SourceArtifacts`, `SelectedExecutionArtifacts`, `SubjectSources`, `RunSubjects`,
`RunComponentAcquisitions`, `RecipeDigests`, `BuildRecipeOptions`,
`AcquisitionToolchains`, `Accelerators`, `MemoryPools`, `AcceleratorIds`,
`InvocationOptions`, `RunInvocations`, `RunScenarios`, and `EvidenceArtifacts`. The
final two `OrderedSequenceProof` IDs are exactly `ExecutionLegs` and
`LifecycleIterationSamples`; they have repeat-min/target-position/complete-sequence
proofs and no set frontier. `AcquisitionToolchains` is one ID with the two
`source_build.toolchains` and `generated_conversion.toolchains` owner occurrences,
which remain two distinct 403-row coordinates. Thus 17 set IDs expand to 18 set
boundaries, plus two ordered boundaries, for exactly 20 collection-boundary rows. A
missing, duplicate, extra, reordered, wrong-class, or wrong-owner ID fails before an
oracle runs.

Implement two independent current-contract oracles: an exhaustive finite reference
comparison and a constructive frontier/lower-bound proof. Both recursively compare
complete roots and must emit exactly 897 eligible root/path/variant candidate records
grouped under the same 403 literal coordinates and the same exact 19-ID manifest. Make
all 897 candidate bytes/keys byte-identical, all 403 winners identical, all owner/path/
`N`/`K`/unforced/forced-target/logical-key/comparator/cutoff/pool/subset/writer-order/
collection-key/certificate fields identical for the 17 set records, and all owner/`K`/
repeat-min/target-position/sequence-bytes fields identical for the two ordered records.
Any disagreement is a hard gate.
The historical count of 28 changed internal selections is non-normative migration
provenance only and must never enter a correctness, conformance, handoff, or acceptance
gate. Pin the unconditional minimum Run at exactly 7,054 canonical bytes/547 JSON
nodes/depth 9.

The other two catalog rows are local-schema-maximum/global-node-limit conflicts, not
writer-fit witnesses. The otherwise-minimized `invocations=4,096` Run is exactly
4,700,053 bytes/254,437 nodes/depth 9; the `scenarios=4,096` Run is exactly 3,523,312
bytes/360,907 nodes/depth 9. Each wire witness selects S1 `RES-STREAM` at `/$resource`;
Task 5's typed-draft S1-equivalent preflight must select `RES-DRAFT` at `/$resource`.
Each respective path stops with zero sort, production-writer, hash, or output-
allocation calls and is never labeled S10, `RES-CANONICAL`, writer-fit, or a reusable
S9/S10 input. Cover
their writer positions separately at the exact greatest independently proven S1-
reachable counts: `invocations=2,106` is 2,419,323 bytes/131,057 nodes and 2,107 is
2,420,469 bytes/131,119 nodes; `scenarios=1,484` is 1,279,604 bytes/131,051 nodes and
1,485 is 1,280,463 bytes/131,139 nodes; all four have depth 9. Only the normal writer
`actual_len`/`actual_len - 1` assertions run at 2,106/1,484, never a claim that those
counts exercise the 4,096 schema maxima. The Task 4 handoff records both oracle outputs;
the boundary row, selected root/closed-variant path, and target coordinate/cardinality;
every forced target class; cutoff and mandatory/equal-length frontier; selected subset,
writer order, complete collection key, and frontier/lower-bound certificate; and exact
byte/node/depth results. Task 5 later re-verifies the same full-collection subset proof,
supplies real derived/coupled values, independently recounts the complete root, and
passes S9 before a public-writer integration at no greater collection count. It must
not inherit an element-projection choice or reuse the Task 4 byte total as its post-
coupling total.
Include encoded string source bytes at the 4,096/4,097 boundary between quotes.

Add one separate joint-local-max Run whose four 256-entry
`ComponentIdentity.artifacts` collections belong exactly to the root runner and one
subject's model, runtime, and `ConversionIdentity::Used` component. That subject also
has two `SourceIdentity` values using `SourceRevision::ContentDigest`, each with 256
artifacts, and one conversion-owned `selected_artifacts` collection at 256. The 1,536
`ArtifactIdentity` records across those six component/source sets use mutually
distinct valid 4,096-byte references. The 256 selected records are mutually distinct
within their own set and each exactly reuses the matching used-conversion component
artifact's ref, digest, and size, with every used-conversion tuple selected exactly
once; they are not a seventh globally distinct reference set. This is the catalog-layer
structural binding only; it does not claim that every
other S9 derived or coupled value is already real. The independent test oracle must
prove the seven substructures' exact subtotal is 8,591,274 canonical bytes and 43,969
JSON nodes; that subtotal is only a lower bound for, and never substitutes for, the
complete root. It must then count the complete schema-legal Run and prove full bytes
are greater than 8,388,608, full nodes are at most 131,072, and root-counted depth is at
most 32. The production writer must select S10 `RES-CANONICAL` at `/$resource` with
zero sort-view allocation, zero output allocation, and zero output prefix. Task 5's
later public-path integration supplies all remaining real derived/coupled values before
claiming S9 validity. Do not require any other naturally valid root to fill its
production ceiling. Review every literal digest and independent oracle constant; no
manifest, lockfile, canonical writer, hash implementation, or production counter
changes in this step.

- [ ] **Step 2: Replay the complete corrected absent-writer RED from Task 3**

The complete corrected Step 1 suite must first fail against the clean Task 3 savepoint,
before either `sha2` manifest edit or either lock update. Use an isolated `git archive`
of that recorded savepoint so a correction made later never requires a destructive
checkout. Overlay only the reviewed RED scaffolding (`lib.rs`, `canonical.rs`, and
`canonical/tests.rs`); no writer/hash implementation or manifest/lock file may enter
the archive. The root `Cargo.toml`, root `Cargo.lock`, contract `Cargo.toml`, and nested
downstream `Cargo.lock` must remain byte-identical to both the Task 3 Git blobs and the
working-tree baseline before and after the RED command.

```sh
set -uo pipefail
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-04-red-target"
export NATIVEINFER_PHASE2_TARGET
RED_LOG="$NATIVEINFER_PHASE2_TARGET/canonical-writer.log"
test "$NATIVEINFER_PHASE2_TARGET" = \
  "${TMPDIR:-/tmp}/nativeinfer-phase2-task-04-red-target"
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
RED_FAILURES=0
TASK3_SAVEPOINT="$(git rev-parse HEAD)"
test -n "$TASK3_SAVEPOINT"
REPLAY_ROOT="$(mktemp -d "$NATIVEINFER_PHASE2_TARGET/task-3-red-replay-XXXXXXXX")"
test -n "$REPLAY_ROOT"
test -d "$REPLAY_ROOT"
case "$REPLAY_ROOT" in
  "$NATIVEINFER_PHASE2_TARGET"/task-3-red-replay-*) ;;
  *) exit 1 ;;
esac
git archive "$TASK3_SAVEPOINT" | tar -x -C "$REPLAY_ROOT"
mkdir -p "$REPLAY_ROOT/crates/nativeinfer-spike-contract/src/canonical"
cp crates/nativeinfer-spike-contract/src/lib.rs \
  "$REPLAY_ROOT/crates/nativeinfer-spike-contract/src/lib.rs"
cp crates/nativeinfer-spike-contract/src/canonical.rs \
  "$REPLAY_ROOT/crates/nativeinfer-spike-contract/src/canonical.rs"
cp crates/nativeinfer-spike-contract/src/canonical/tests.rs \
  "$REPLAY_ROOT/crates/nativeinfer-spike-contract/src/canonical/tests.rs"
for BASELINE_PATH in \
  Cargo.toml \
  Cargo.lock \
  crates/nativeinfer-spike-contract/Cargo.toml \
  crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock
do
  git show "$TASK3_SAVEPOINT:$BASELINE_PATH" | cmp - "$REPLAY_ROOT/$BASELINE_PATH"
  cmp -s "$BASELINE_PATH" "$REPLAY_ROOT/$BASELINE_PATH"
done
if (
  cd "$REPLAY_ROOT" || exit 125
  CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET/replay-target" \
    cargo test -p nativeinfer-spike-contract canonical::tests --lib --locked
) >"$RED_LOG" 2>&1; then
  RED_STATUS=0
else
  RED_STATUS=$?
fi
test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
rg -F -q 'cannot find function `write_canonical_document`' "$RED_LOG" || RED_FAILURES=$((RED_FAILURES + 1))
for BASELINE_PATH in \
  Cargo.toml \
  Cargo.lock \
  crates/nativeinfer-spike-contract/Cargo.toml \
  crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock
do
  git show "$TASK3_SAVEPOINT:$BASELINE_PATH" | cmp - "$REPLAY_ROOT/$BASELINE_PATH"
done
git diff --quiet -- Cargo.toml Cargo.lock crates/nativeinfer-spike-contract/Cargo.toml crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock
git diff --cached --quiet -- Cargo.toml Cargo.lock crates/nativeinfer-spike-contract/Cargo.toml crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because canonical writer/hash entrypoints do not exist. The expected
digest must be a literal reviewed golden, not generated by the implementation under
test. The report records the Task 3 savepoint, the isolated-archive command, the
absent-writer diagnostic, and before/after equality for all four manifest/lock blobs.
Any implementation file beyond the three RED scaffolding files or any `sha2` manifest/
lock drift before this observed API diagnostic invalidates the RED and requires this
clean replay again.

- [ ] **Step 3: Review `sha2`, then update manifests and both locks**

Record the selected `sha2 0.11.0` source, Rust 1.96 compatibility, transitive tree,
license expression, and exact lock resolution. If that review fails, stop and return
to Main; do not silently choose another crypto crate or write SHA-256 locally. Only
after Step 2 RED is recorded, add the exact workspace/crate dependency, let Cargo
update the root and nested downstream lockfiles, and inspect both complete diffs. Then
replay those two manifest edits and both Cargo lock updates from the same Task 3
savepoint in a fresh isolated `git archive`. The final root `Cargo.toml`, root
`Cargo.lock`, contract `Cargo.toml`, and nested downstream `Cargo.lock` must be
byte-identical between the implementation tree and replay; copying either updated lock
into the replay is forbidden.

Recorded dependency review (2026-08-15): Cargo resolves `sha2 0.11.0` from
`registry+https://github.com/rust-lang/crates.io-index` with checksum
`446ba717509524cb3f22f17ecc096f10f4822d76ab5c0b9822c5f9c284e825f4`.
Its manifest declares `MIT OR Apache-2.0`, Rust 1.85, and the RustCrypto hashes
repository, so it is compatible with the workspace Rust 1.96 toolchain. The exact
locked transitive subtree is `cfg-if 1.0.4`, `cpufeatures 0.3.0` (`libc 0.2.189`),
and `digest 0.11.3`, which resolves through `block-buffer 0.12.1` and
`crypto-common 0.2.2` to `hybrid-array 0.4.14`/`typenum 1.20.1`. The tree adds no
backend, native SDK, HTTP, or async dependency. Both root and downstream lockfiles pin
the reviewed resolution.

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-04-dependency-review-target"
export NATIVEINFER_PHASE2_TARGET
DOWNSTREAM_MANIFEST="crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml"
TASK3_SAVEPOINT="$(git rev-parse HEAD)"
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
REPLAY_ROOT="$(mktemp -d "$NATIVEINFER_PHASE2_TARGET/task-3-sha2-replay-XXXXXXXX")"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET/current-target" cargo check -p nativeinfer-spike-contract --lib
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET/current-target" cargo check --manifest-path "$DOWNSTREAM_MANIFEST" --bin downstream-public-surface --offline
git archive "$TASK3_SAVEPOINT" | tar -x -C "$REPLAY_ROOT"
cp Cargo.toml "$REPLAY_ROOT/Cargo.toml"
cp crates/nativeinfer-spike-contract/Cargo.toml \
  "$REPLAY_ROOT/crates/nativeinfer-spike-contract/Cargo.toml"
(
  cd "$REPLAY_ROOT"
  CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET/replay-target" \
    cargo check -p nativeinfer-spike-contract --lib --offline
  CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET/replay-target" \
    cargo check --manifest-path "$DOWNSTREAM_MANIFEST" --bin downstream-public-surface --offline
)
for REPLAY_PATH in \
  Cargo.toml \
  Cargo.lock \
  crates/nativeinfer-spike-contract/Cargo.toml \
  crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock
do
  cmp -s "$REPLAY_PATH" "$REPLAY_ROOT/$REPLAY_PATH"
done
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET/current-target" cargo tree \
  -p nativeinfer-spike-contract -i sha2@0.11.0 --locked \
  >"$NATIVEINFER_PHASE2_TARGET/sha2-tree.txt"
rg -F -q 'sha2 v0.11.0' "$NATIVEINFER_PHASE2_TARGET/sha2-tree.txt"
git diff --check
```

Expected: PASS; both lockfiles contain the reviewed exact resolution, the license/MSRV
record is complete, the four manifest/lock files are byte-equal to the clean-savepoint
Cargo replay, and subsequent commands use `--locked`/`--offline` where applicable.
The report records the Task 3 savepoint and hashes for all four pairs. This dependency
step is not canonical-writer GREEN.

- [ ] **Step 4: Implement bounded canonical output and hashing**

First count the exact output size without allocation, including every fixed key,
delimiter, and encoded value byte. Independently compare each of the four root counts
with the production canonical-output ceiling numerically equal to that root's raw-input
ceiling; do not reuse S0 state. Checked overflow or count above the ceiling returns
`RES-CANONICAL` at `/$resource` before output allocation. Provide only the crate-private
test seam that substitutes a limit at this counter/writer boundary: `actual_len`
succeeds and `actual_len - 1` fails with the same triple and zero allocation. After an
accepted count, make one checked exact reserve; reserve failure returns no prefix. The
counter must reject the joint-local-max Run before allocating or sorting any temporary
set view, so both the sort-view and output-allocation spies remain zero.
Write fixed ASCII keys/validated values directly in declaration order and sort only
bounded temporary views for declared sets. Return no partial bytes. Hash only bytes
that the exact comparator has proven canonical or the writer produced; otherwise
return `evidence.noncanonical_json`.

- [ ] **Step 5: Verify GREEN and pinned dependency behavior**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-04-green-target"
export NATIVEINFER_PHASE2_TARGET
DOWNSTREAM_MANIFEST="crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract canonical::tests --lib --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo tree -p nativeinfer-spike-contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo check --manifest-path "$DOWNSTREAM_MANIFEST" --bin downstream-public-surface --locked --offline
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: all goldens PASS, the tree contains no backend/native/HTTP/async dependency,
and a changed resolved `serde_json` version blocks acceptance until all canonical
goldens are re-reviewed.

- [ ] **Step 6: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-04-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
git add -- \
  Cargo.toml \
  Cargo.lock \
  crates/nativeinfer-spike-contract/Cargo.toml \
  crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock \
  crates/nativeinfer-spike-contract/src/canonical.rs \
  crates/nativeinfer-spike-contract/src/canonical/hash.rs \
  crates/nativeinfer-spike-contract/src/canonical/model.rs \
  crates/nativeinfer-spike-contract/src/canonical/order.rs \
  crates/nativeinfer-spike-contract/src/canonical/schema.rs \
  crates/nativeinfer-spike-contract/src/canonical/test_support.rs \
  crates/nativeinfer-spike-contract/src/canonical/tests.rs \
  crates/nativeinfer-spike-contract/src/canonical/writer.rs \
  crates/nativeinfer-spike-contract/src/lib.rs \
  crates/nativeinfer-spike-contract/tests/crate_boundary.rs \
  crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs \
  docs/HANDOFF.md \
  docs/superpowers/plans/2026-08-10-nativeinfer-phase2-asr-evidence.md \
  docs/superpowers/specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md
EXPECTED_STAGED="$NATIVEINFER_PHASE2_TARGET/expected-staged.txt"
ACTUAL_STAGED="$NATIVEINFER_PHASE2_TARGET/actual-staged.txt"
printf '%s\n' \
  Cargo.toml \
  Cargo.lock \
  crates/nativeinfer-spike-contract/Cargo.toml \
  crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.lock \
  crates/nativeinfer-spike-contract/src/canonical.rs \
  crates/nativeinfer-spike-contract/src/canonical/hash.rs \
  crates/nativeinfer-spike-contract/src/canonical/model.rs \
  crates/nativeinfer-spike-contract/src/canonical/order.rs \
  crates/nativeinfer-spike-contract/src/canonical/schema.rs \
  crates/nativeinfer-spike-contract/src/canonical/test_support.rs \
  crates/nativeinfer-spike-contract/src/canonical/tests.rs \
  crates/nativeinfer-spike-contract/src/canonical/writer.rs \
  crates/nativeinfer-spike-contract/src/lib.rs \
  crates/nativeinfer-spike-contract/tests/crate_boundary.rs \
  crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs \
  docs/HANDOFF.md \
  docs/superpowers/plans/2026-08-10-nativeinfer-phase2-asr-evidence.md \
  docs/superpowers/specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md \
  | LC_ALL=C sort >"$EXPECTED_STAGED"
git diff --cached --name-only \
  | LC_ALL=C sort >"$ACTUAL_STAGED"
cmp -s "$EXPECTED_STAGED" "$ACTUAL_STAGED"
git commit -m "feat(evidence): add canonical JSON hashing"
```

- [ ] **Step 7: Submit the Task 4 report and obtain all reviews**

Validator checks every schema order, literal digest, private-limit
`actual_len`/`actual_len - 1`, the exact 403-row split, and each of the 401 smallest-
schema-legal-root witnesses against its independent byte/node/depth count and generated
recursive `(canonical_len, canonical_bytes, declaration_rank)` selection. It enumerates
all roots/variants/paths and ordered target positions/repeat-min elements. For sets it
checks each logical class's conditional minimum, the unforced `K = N` branch, every
forced-target-first `K = N - 1` branch, cutoff, mandatory/equal-length pool, complete
subset serialization under writer order, and full-collection key with no element
projection, plus constructive finite-frontier/lower-bound certificates. It checks the
exact declaration-ordered 17 set + 2 ordered
`CollectionProofId` list, `AcquisitionToolchains` as one ID/two coordinates, and the
18+2=20 collection-boundary expansion. The independent oracles must agree byte-for-byte
on exactly 897 candidates, 403 winners, and every field of all 19 proof records; 28
historical selection changes are never a gate. It pins the minimum Run at 7,054 bytes/
547 nodes/depth 9. It separately checks the two 4,096 local-
maximum/global-node conflicts, exact bytes/nodes/depth, wire `RES-STREAM`, typed
`RES-DRAFT` handoff, zero sort/writer/hash/output calls, and exact 2,106/2,107 plus
1,484/1,485 writer-position byte/node/depth results; neither conflict may reach S10.
It checks the complete Task 4 handoff record and requires a later independent post-
coupling recount. Task 4 records
the exact typed handoff but does not claim its execution before Task 5 implements Draft
preflight. It also
verifies the joint-local-max Run's runner/model/runtime/used-conversion/two-source
ownership, 1,536 mutually distinct component/source artifact refs, and exact selected-
to-used-conversion ref/digest/size reuse before its exact seven-substructure subtotal of
8,591,274 bytes/43,969 nodes, then the complete-root oracle's bytes `> 8,388,608`, nodes
`<= 131,072`, and depth `<= 32`; only later Task 5 integration may claim S9 after
supplying real derived/coupled values.
Rust checks oracle independence, the non-allocating production counter, checked
overflow, single fallible reserve, no partial buffers, integer formatting, and
dependency scope. Security checks S10 `RES-CANONICAL` at `/$resource`, zero sort/output
allocation and prefix, hash preimage ownership, resource failures, the Task 3 clean-
baseline dependency replay, and supply-chain evidence. All three must PASS.

---

### Task 5: S9 Local Semantics, Opaque Documents, and the Normative Registry

**Files:**
- Create: `crates/nativeinfer-spike-contract/src/registry.rs`
- Create: `crates/nativeinfer-spike-contract/src/semantic.rs`
- Modify: `crates/nativeinfer-spike-contract/src/document.rs`
- Modify: `crates/nativeinfer-spike-contract/src/wire.rs`
- Modify: `crates/nativeinfer-spike-contract/src/canonical.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/src/registry/tests.rs`
- Create: `crates/nativeinfer-spike-contract/tests/wire_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/canonical_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/local_semantic_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/s7_differential_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/portable_parity.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/src/main.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/mutable_document_access.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/owned_document_access.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/generic_document_lookup.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/unregistered_getter.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/private_error_detail.rs`

**Interfaces:**
- Exposes exactly:

```rust
pub fn parse_fixture(input: &[u8]) -> Result<FixtureDocument, EvidenceError>;
pub fn parse_policy(input: &[u8]) -> Result<ExpectedPolicyDocument, EvidenceError>;
pub fn parse_run(input: &[u8]) -> Result<RunDocument, EvidenceError>;
pub fn parse_index_entry(input: &[u8]) -> Result<IndexEntryDocument, EvidenceError>;
pub fn validate_fixture_draft(input: FixtureDraft)
    -> Result<FixtureDocument, EvidenceError>;
pub fn validate_policy_draft(input: ExpectedPolicyDraft)
    -> Result<ExpectedPolicyDocument, EvidenceError>;
pub fn validate_run_draft(input: RunDraft) -> Result<RunDocument, EvidenceError>;
pub fn canonical_fixture_bytes(value: &FixtureDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn canonical_policy_bytes(value: &ExpectedPolicyDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn canonical_run_bytes(value: &RunDocument) -> Result<Vec<u8>, EvidenceError>;
pub fn canonical_index_entry_bytes(value: &IndexEntryDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn sha256_canonical_document(input: &[u8])
    -> Result<Sha256Digest, EvidenceError>;
```

- Draft types contain only the Task 3 public typed construction graph.
  `FixtureDraft`/`ExpectedPolicyDraft` omit only fixed headers. The exact eight-type
  run graph contains three and only three digest-omitting leaves:
  `SanitizedBuildRecipeDraft`, `ExecutionArtifactIdentityDraft`, and
  `InvocationRecordDraft`; its four carrier drafts omit no other field and replace
  only their named nested child; `RunDraft` is the top carrier. Promotion is bottom-up
  and never accepts a generic alias, already-validated child substitution, caller
  digest, or public promoted ancestor.
- `DocumentKind` is the public scalar-manifest enum with exactly `Fixture`,
  `ExpectedPolicy`, `Run`, and `IndexEntry`, the required derives, and sole
  `as_str() -> &'static str` accessor. The four document types retain private
  fields and expose exactly these read-only projections (headers return `u64`/the Copy
  enum, scalar/nested fields borrow, and collections return slices):

```rust
impl FixtureDocument {
    pub fn schema_version(&self) -> u64;
    pub fn document_kind(&self) -> DocumentKind;
    pub fn fixture_id(&self) -> &PortablePathSegmentId;
    pub fn fixture_version(&self) -> &PortablePathSegmentId;
    pub fn fixture_kind(&self) -> &FixtureKind;
    pub fn input_identity(&self) -> &InputIdentity;
    pub fn source(&self) -> &FixtureSource;
    pub fn privacy_class(&self) -> &PrivacyClass;
    pub fn access_class(&self) -> &AccessClass;
    pub fn expected_policy_ref(&self) -> &PortableRelativeRef;
}

impl ExpectedPolicyDocument {
    pub fn schema_version(&self) -> u64;
    pub fn document_kind(&self) -> DocumentKind;
    pub fn fixture_id(&self) -> &PortablePathSegmentId;
    pub fn fixture_version(&self) -> &PortablePathSegmentId;
    pub fn fixture_content_sha256(&self) -> &Sha256Digest;
    pub fn expectation(&self) -> &PolicyExpectation;
    pub fn access_class(&self) -> &AccessClass;
}

impl RunDocument {
    pub fn schema_version(&self) -> u64;
    pub fn document_kind(&self) -> DocumentKind;
    pub fn run_id(&self) -> &PortablePathSegmentId;
    pub fn recorded_at_unix_ms(&self) -> &UnixMillis;
    pub fn runner(&self) -> &ComponentIdentity;
    pub fn subjects(&self) -> &[SubjectIdentity];
    pub fn component_acquisitions(&self) -> &[ComponentAcquisitionFacts];
    pub fn environment(&self) -> &RedactedEnvironment;
    pub fn invocations(&self) -> &[InvocationRecord];
    pub fn scenarios(&self) -> &[ScenarioEvidence];
    pub fn evidence_artifacts(&self) -> &[EvidenceArtifact];
    pub fn access_class(&self) -> &AccessClass;
}

impl IndexEntryDocument {
    pub fn schema_version(&self) -> u64;
    pub fn document_kind(&self) -> DocumentKind;
    pub fn run_id(&self) -> &PortablePathSegmentId;
    pub fn run_document_sha256(&self) -> &Sha256Digest;
    pub fn run_storage_ref(&self) -> &PortableRelativeRef;
    pub fn recorded_at_unix_ms(&self) -> &UnixMillis;
    pub fn access_class(&self) -> &AccessClass;
}
```

  There is no other document getter, mutable/owned/generic projection, document
  `Display`, Serde implementation, public field, or public literal.
- `EvidenceError` exposes exactly:

```rust
impl EvidenceError {
    pub fn code(&self) -> &'static str;
    pub fn summary(&self) -> &'static str;
    pub fn pointer(&self) -> &str;
}
```

  Its `Display` equals
  `summary()`, `Debug` contains only its type name and that triple, and
  `std::error::Error::source()` returns `None`. It has no public diagnostic/source or
  unregistered getter.
- Defines one executable registry representation matching the tracked 75-row/six-cell
  catalog and one `OrdinaryErrorKey` implementation.

- [ ] **Step 1: Write registry-shape, reachability, and exact-triple tests first**

Assert 75 unique invariant IDs, six cells per row, and equality between the exact
34-code stable-code set and registry code set. Generate one negative/positive witness
per reachable S9 row and one compile-fail witness per local typestate invariant. Add a
static source check that `OrdinaryErrorKey` is defined once and no active implementation
contains a second tuple, a row-before-owner projection, `nearest`, `first conflicting
field`, ASCII ellipsis, or pointer-string ordering.

The crate-internal test resolves the tracked sibling spec from `CARGO_MANIFEST_DIR`,
extracts the normative Markdown table, and compares every one of the 75 six-cell rows
to the executable registry without normalization or shorthand. It separately compares
the literal 34-code block to the registry's distinct codes. A missing cell, collapsed
owner/rank sentence, synthesized summary/pointer, ignored-file fallback, or duplicate
invariant ID fails before semantic tests.
The implementation must not collapse summaries into a global code-to-summary map;
where one code has multiple registered summaries, the selected row owns the literal.

Also move the Task 3/4 internal vectors through the now-complete public parse and
canonical-writer APIs. The public integration tests must prove they return only opaque
locally validated documents; they may not expose or depend on internal audited AST
values.

Complete Task 2's shared portable corpus by injecting every valid/invalid path,
segment, case-only alias, and boundary case into its registered fixture/policy/run/index
owner and running the public evidence byte parser. Compare acceptance with the exact
core primitive and both Foundation manifest parsers. For a context-free invalid value,
assert the public wire parser's registered S7 code/summary/pointer, the evidence
primitive constructor's exact `PrimitiveBuildError`, the core constructor's exact
`PortablePathErrorKind` where applicable, and both legacy manifest mappings as
separate surfaces of the same rejected predicate; there is no successfully constructed
evidence primitive, matching typed Draft, or Draft-side registry triple. For accepted
context-free values, embed the resulting primitive in the owning Draft and continue to
the applicable field-specific/S9 parity case. This is one reused corpus, not a copied
evidence-only table.

For every catalog field with a tighter range than its primitive and every fixed literal
that remains representable at draft construction, create paired parser/draft witnesses.
At the exact boundary both routes continue; the first value greater than the maximum or
the unequal fixed literal returns the same exact S7 triple. The spy must prove every
field's S7 sweep completes before any derived canonicalization/hash call.
Generate the S7 catalog in disjoint layers: invalid wire-only structure/tag/closed-
scalar literals get their wire `EvidenceError` plus a compile-time unrepresentability
witness; context-free primitive-invalid values get wire `EvidenceError` versus direct
`PrimitiveBuildError` predicate mapping with no Draft; and only constructor-successful,
field-specific invalid values require identical parser/Draft first-S7
code/summary/pointer before any S9 candidate exists. Every positive scalar/primitive
value must be accepted by both constructible routes and emit the same canonical token.
For each of the four public root parsers, repeat the S0 golden with a smallest legal
canonical document plus only trailing JSON whitespace: exact `*_RAW_BYTES` passes S0
and reaches only the expected S10 noncanonical result, while one extra byte selects
`RES-DOCUMENT` before every parse/allocation spy. Separately, for every root canonical
writer, apply the crate-private counter limit: `actual_len` succeeds and
`actual_len - 1` selects `RES-CANONICAL` at `/$resource` with zero output allocation
or prefix. Execute Task 4's exact 403-row generated boundary catalog through the public
surfaces. For 401 rows, put only the target at its schema maximum in the independently
selected smallest schema-legal root: closed non-target shape/type/cardinality and every
earlier resource envelope are required, but S9 derived/category/coupling validity is
not presumed. Recheck the strict recursive complete-value
`(canonical_len, canonical_bytes, declaration_rank)` minimum across every eligible
root/path and closed-sum variant. Recursively minimize plain-structure children; for an
ordered collection repeat the minimum complete element and enumerate every eligible
target position. For a set, enumerate every normative logical-key class, construct its
conditional minimum, use the portable-fold raw-ASCII-earliest or exact-`OpaqueId`
identity rule, and fix a forced target before selecting `N - 1` other classes. An
unforced branch selects `N` classes, while forced `N = 1` has an empty remaining
selection. Rebuild the strict length frontier: mandatory classes below the cutoff, the
complete equal-length pool, and longer-class lower-bound certificates. Compare
candidate subsets only
after normative-writer sorting and full collection serialization, using total length,
complete unsigned bytes, then the declaration/class vector. No element tuple/prefix or
writer comparator may select a subset. Re-verify both independent 897-candidate/403-
winner oracles and the exact declaration-ordered 19-ID manifest (17 set frontier + two
ordered sequence records), including the one-ID/two-coordinate
`AcquisitionToolchains` expansion to 20 collection boundaries. Pin the unconditional
minimum Run at exactly 7,054 bytes/547 nodes/depth 9. Do not combine unrelated maxima,
use pointer/S9 convenience as a projection/tie-breaker, or gate on the non-normative 28
migration count.

Pin the two remaining rows separately. `invocations=4,096` is exactly 4,700,053 bytes,
254,437 nodes, depth 9; `scenarios=4,096` is exactly 3,523,312 bytes, 360,907 nodes,
depth 9. The public wire path returns S1 `RES-STREAM` at `/$resource`, while the typed
S1-equivalent resource preflight returns `RES-DRAFT` at `/$resource`; spies prove zero
sort/writer/hash/output calls. Neither row reaches S9/S10 or becomes a
`RES-CANONICAL`/writer-fit witness. Writer-position coverage instead uses
`invocations=2,106` (2,419,323 bytes/131,057 nodes; 2,107 is 2,420,469/131,119) and
`scenarios=1,484` (1,279,604 bytes/131,051 nodes; 1,485 is 1,280,463/131,139); all have
depth 9. Only the normal `actual_len`/`actual_len - 1` assertions run at 2,106/1,484.
A separate public-writer integration preserves both Task 4 oracle outputs and every
row/root/path/coordinate/cardinality, forced-target, cutoff, mandatory/equal-pool,
subset, writer-order, complete-collection-key, and frontier-certificate field. It
reruns or independently verifies that same full-collection subset proof, supplies real
derived/coupled values, independently recounts the complete post-coupling root, passes
S9, and uses no greater collection count. It never inherits an element projection,
reuses a Task 4 byte total, or relabels 2,106/1,484 as local-4,096 maximum tests.

Separately reuse Task 4's joint-local-max Run oracle with its exact runner/model/
runtime/used-conversion/two-source ownership. At the catalog layer the six component/
source sets contain 1,536 mutually distinct artifact refs, while the 256 internally
distinct selected entries exactly and bijectively reuse used-conversion ref/digest/size
tuples. Only after supplying every remaining real derived/coupled value may this public
path claim S9 validity. Its seven substructures are exactly 8,591,274 bytes/43,969 nodes
and only lower-bound the full root; full bytes exceed 8,388,608 while full nodes remain
at most 131,072 and depth at most 32, so S10 returns `RES-CANONICAL` at `/$resource`
with zero sort/output allocation or prefix. Include checked-size overflow, an escaped
string whose encoded source is exactly 4,096 bytes between quotes and the 4,097-byte
case, and post-count canonical-buffer reserve failure. Equivalent wire- and Draft-
promoted documents that actually reach the writer must select the same canonical-
resource triple; raw S0 has no Draft analogue, and the two S1 conflict rows deliberately
select their distinct wire/Draft resource rows before promotion.

Extend the isolated downstream compile-pass source to move one complete valid
fixture, policy, and run draft into `validate_*_draft`, canonicalize all three returned
documents, call every primitive/document/error accessor with its exact return type,
call every scalar enum's sole `as_str` with exact `&'static str` return type, and call
`Error::source` only to prove it is `None`. It must still construct all 14 primitives
and every type/variant that the normative public construction manifest exposes, while
proving the seven derived validated counterparts remain constructor-private, without
test cfg. Add the
five document/error projection compile-fail sources listed in Files and require their
intended diagnostics. Retain the Task 2/3 raw scalar, document literal, derived digest,
and draft-Serde negative cases. The harness must reject a compile-pass fixture that
uses a crate-private helper, `#[cfg(test)]`, document literal, caller digest, generic
draft alias, or validated-child substitution.

- [ ] **Step 2: Freeze identity and invocation-option keys before general S9 work**

Add these focused goldens:

- same-owner `IDENTITY-CONFLICT` candidates use literal child rank `0`, after the
  registry row, and remain invariant under immutable-key and pointer lexical reversal;
- exact duplicate `subject_id` returns `evidence.duplicate_identity` at
  `/subjects/$duplicate`, while `S` and `s`, and two otherwise identical subjects with
  different exact IDs, are accepted;
- unequal facts for a truly shared immutable component/source/acquisition key or
  selected execution set still return `evidence.identity_conflict` at the
  declaration-ranked second owner.
- `EvidenceArtifactStorageKey::parse("r/x")` remains a successful context-free
  primitive construction, but a `RunDraft`/parsed run whose `run_id` is `r` and whose
  artifact storage key begins with the case-fold-equivalent segment rejects only here
  as `PATH-PORTABLE`, at the registered evidence-artifact owner pointer and child rank.
  `STORAGE-KEY-NAMESPACE` must not steal that condition.
- `InvocationOption::thread_count` and `InvocationOption::operation_mode` each use the
  variant kind as their logical key. `InvocationOption::feature` uses `(kind,
  exact case-sensitive feature_id)`. A second same-key item, whether its payload is
  equal or unequal, returns `evidence.duplicate_identity`, fixed summary
  `evidence contains a duplicate identity`, at
  `/invocations/<i>/invocation/options/$duplicate`; it never becomes
  `IDENTITY-CONFLICT`. Distinct feature IDs, including case-distinct exact IDs, remain
  allowed. Canonical option ordering remains variant then canonical payload; the
  logical key changes uniqueness only, not sort order.

- [ ] **Step 3: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-05-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red registry 'cannot find value `INVARIANT_REGISTRY`' cargo test -p nativeinfer-spike-contract registry::tests --lib --locked
assert_red local-semantics 'unresolved import `nativeinfer_spike_contract::validate_run_draft`' cargo test -p nativeinfer-spike-contract --test local_semantic_contract --locked
assert_red public-wire 'unresolved import `nativeinfer_spike_contract::parse_fixture`' cargo test -p nativeinfer-spike-contract --test wire_contract --locked
assert_red public-canonical 'unresolved import `nativeinfer_spike_contract::canonical_fixture_bytes`' cargo test -p nativeinfer-spike-contract --test canonical_contract --locked
assert_red promoted-surface 'unresolved import `nativeinfer_spike_contract::validate_fixture_draft`' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract promoted_public_surface --locked
assert_red parser-parity 'unresolved import `nativeinfer_spike_contract::parse_fixture`' cargo test -p nativeinfer-spike-contract --test portable_parity public_evidence_parser_parity --locked
assert_red s7-differential 'unresolved import `nativeinfer_spike_contract::validate_run_draft`' cargo test -p nativeinfer-spike-contract --test s7_differential_contract --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because the registry, local validators, and public parse/draft APIs do
not exist. Record the identity-rank RED and public parser/canonical-surface RED
separately, plus equal-payload and unequal-payload invocation-option duplicate REDs.
Task 5 cannot pass by omitting either hard-gate test or by leaving the Task 3/4 vectors
accessible only through crate-private helpers. Separately record RED for the exact
eight-ancestor promotion order, each forbidden projection, and the contextual
storage-key/run-ID conflict. The S7 differential RED must already separate a
context-free primitive-invalid wire/constructor mapping from a constructor-successful
field-specific parser/Draft triple; a test that fabricates an invalid primitive inside
a Draft is not accepted.

- [ ] **Step 4: Implement resource, path, set, digest, privacy, and identity rows**

Apply the complete typed-draft resource preflight first, treat every contained
primitive as proof that its context-free constructor passed, then traverse every
remaining field-specific S7 tighter-range and fixed-literal rule before sorting,
hashing, or S9. Never reconstruct a raw primitive-invalid candidate or convert its
`PrimitiveBuildError` into a Draft-side triple. Implement `PATH-PORTABLE`,
`SET-UNIQUE`, `STORAGE-KEY-NAMESPACE`, derived hashes, fixture/policy local matrices,
privacy joins, exact-byte `OpaqueId` set semantics, local identity resolution,
immutable identity conflicts, acquisition provenance, environment topology, and run
graph ownership. `STORAGE-KEY-NAMESPACE` runs only after path and whole-key duplicate
checks and uses the canonical `(descendant_index, ancestor_index)` pair. The declared
invocation-option key extractor feeds `SET-UNIQUE` before any identity-conflict logic;
it has no unequal-payload conflict branch.

The resource preflight consumes the same generated 403-row catalog. It permits the 401
schema-maximum witnesses to continue only after their earlier envelopes pass, but
rejects the exact `invocations=4,096` and `scenarios=4,096` node conflicts as
`RES-DRAFT` at `/$resource` before any field S7, allocation for sorting, derived
promotion/hash, S9, production writer, or output call. The public wire path owns the
parallel S1 `RES-STREAM` result. These two rows can never be converted into later S9 or
S10 inputs.

For `RunDraft`, enforce the containing-run-ID versus first storage-key segment
case-fold conflict only in `PATH-PORTABLE`; never move it back into the context-free
primitive parser or forward into `STORAGE-KEY-NAMESPACE`. Check every `Vec<T>` field's
own ceiling before retaining/sorting it, preserve ordered arrays, and defer declared
set sorting until after all applicable S9 duplicate/identity ordering is fixed.

- [ ] **Step 5: Implement the closed scenario/observation pipeline**

For every canonical scenario complete A0 intrinsic -> A1 topology -> A2 invocation-edge
resolution -> A3 resolved-primary setup -> A4 remaining leg checks before the next
scenario. Then run the global invocation-orphan sweep, outcome/presence coupling,
evidence-artifact binding, measurement groups (acquisition, memory pool, scenario), and
comparison semantics. Lifecycle sample `n` expects `iteration_number == n + 1` and
reports that child before its two memory children. No generic identity handler may read
an execution-leg `invocation_id`.

Generate cases from every literal row of the tracked leg-topology, observed-outcome,
observation-coupling, measurement-coordinate/range/applicability, and comparison
matrices. Each accepted combination gets a positive continuation witness; every
disallowed outcome/category/termination, payload-state, metric/unit/domain, or
comparison location/relation gets its exact owning row, child rank, and safe pointer.
Do not replace those matrices with one default arm or a nearby generic invariant.

- [ ] **Step 6: Compose S0-S10 public parsing and typed drafts**

Public byte parsers run the complete strict sequence, require exact canonical
reserialization at S10, and only then construct the opaque document. Draft validators
must use exactly `resource preflight -> every field-specific S7 (the all-S7 pass) -> all derived promotion and
infallible private S8 materialization -> S9 -> S10`; no early S7 failure may allocate a
canonical buffer or invoke a hash/S9 spy.
For a run, only after the complete S7 sweep, validate/canonicalize/hash every
`SanitizedBuildRecipeDraft` and
`ExecutionArtifactIdentityDraft`, construct their exact private validated leaves,
then build `SubjectIdentity`, `Acquisition`, `ComponentAcquisitionFacts`, and
`SanitizedInvocation` ancestors bottom-up. Next validate/canonicalize/hash each
`InvocationRecordDraft`'s sanitized invocation and construct the private invocation
record; only after all three omitted-digest leaf families are promoted may run-wide S9
and declared-set sorting run, followed by S10 canonical output. A call-order spy must
observe the complete resource -> all-S7 -> leaf-first -> ancestor-bottom-up -> S9 ->
S10 order and exact parser/draft triples for every constructible differential, and fail
on a generic alias,
prevalidated-child substitution, caller digest, early promotion/S9, or early canonical
output. “Exact parser/draft triple” applies only to a constructible Draft's
field-specific/resource failure; the spy records the separate wire-triple versus
`PrimitiveBuildError` mapping for context-free primitive rejection and never invokes a
Draft validator for it.

All three root draft validators inject the fixed header constants and construct the
same opaque document types as parsers. Neither route implements Serde on a draft or
validated document, exposes a public document literal/general builder, or gives a
draft a canonical/cross-document/storage/export entrypoint.

For boundary roots that do reach public writer integration, replace every catalog-only
digest/category/coupling placeholder with real derived/coupled values before S9. The
2,106-invocation and 1,484-scenario writer-position roots (or a smaller count forced by
those real relations) must pass S9 before the injected `actual_len`/`actual_len - 1`
writer checks, and their post-coupling byte/node/depth totals must be independently
recounted rather than copied from Task 4. Apply the same rule to the joint-local-max structural-binding witness;
only its completed real-value form is called S9-valid. Never reuse either 4,096-node-
conflict root for this integration.

- [ ] **Step 7: Verify GREEN and complete local ordering**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-05-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract registry::tests --lib --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test local_semantic_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test wire_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test canonical_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract promoted_public_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test portable_parity public_evidence_parser_parity --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test s7_differential_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: exact public triples and all stage/order goldens PASS; the 403-row catalog is
401 strict recursive complete-value minima plus the two exact S1 node conflicts. It
pins the 7,054-byte/547-node/depth-9 minimum Run and all updated conflict/writer-position
metrics; only an independently recounted, real-derived/coupled S9-successful handoff
root enters public writer integration. Noncanonical but otherwise valid input reaches
S10; neither node conflict nor any S9 failure calls a later writer/S10 or S11-S14
operation.

- [ ] **Step 8: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-05-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): validate local ASR evidence semantics"
```

- [ ] **Step 9: Submit the Task 5 report and obtain all reviews**

Validator checks registry ownership, every scenario substage, and the two Gate 0
clarifications, including the invocation-option SET-UNIQUE/IDENTITY-CONFLICT partition.
It also checks all 14 constructor/accessor signatures, both 57-type catalog projections,
the eight-type run promotion graph, every root/error getter, the disjoint
primitive-invalid mapping versus constructible field-specific parity layers, and
downstream diagnostics. It separately checks the public-parser S0 exact/max+1 results
and root-writer private limits; the 403=401+2 catalog and generated byte-min/root-rank/
DFS-path-rank selection, including recursive complete bytes, ordered repetitions/
target positions, set conditional minima/unforced-`N`/forced-target-`N - 1`/frontier/
full-collection selection, and the 7,054-byte/547-node/depth-9 minimum Run. It verifies
byte-identical
897-candidate/403-winner outputs, every field of the exact ordered 17-set+2-ordered
proof manifest, the `AcquisitionToolchains` 18+2 boundary expansion, and zero reliance
on the non-normative 28 count; both exact 4,096 node-conflict triples and zero downstream
calls; and the exact 2,106/2,107 plus 1,484/1,485 writer-position byte/node/depth
results. It verifies the full handoff frontier/certificate fields, re-verification of
the full-collection subset, and independent post-coupling recount, and
that only later roots with real derived/coupled values pass S9 and enter writer checks,
including the completed joint-local-max Run's exact selected-to-used-conversion tuple
reuse and complete-root/S10 zero-allocation result, without treating raw limits, the
two conflict roots, or the seven-part subtotal as complete canonical-writer inputs.
Rust checks opaque construction, exhaustive enums, bottom-up promotion, typed accessor
returns, and sorting without panic. Security checks resource-before-allocation, no
rejected-value/error-source leakage, contextual path namespace ownership, forbidden
draft/document projections, and zero downstream side effects. All must PASS.

---

### Task 6: S11 Fixture-Policy and Run-Catalog Validation

**Files:**
- Create: `crates/nativeinfer-spike-contract/src/cross_document.rs`
- Modify: `crates/nativeinfer-spike-contract/src/registry.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/tests/cross_document_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/draft_cross_document.rs`

**Interfaces:**
- Exposes exactly:

```rust
pub fn validate_policy_fixture(
    policy: ExpectedPolicyDocument,
    fixture: FixtureDocument,
) -> Result<ValidatedPolicyFixture, EvidenceError>;
pub fn validate_run_references(
    run: RunDocument,
    fixtures: Vec<FixtureDocument>,
    policies: Vec<ExpectedPolicyDocument>,
) -> Result<ReferenceValidatedRunBundle, EvidenceError>;
```

- Both opaque outputs own their exact documents, canonical bytes/hashes, and
  recomputed access-class joins; callers cannot supply a derived join.

- [ ] **Step 1: Write standalone and run-backed S11 goldens first**

For standalone validation, assert the exact order fixture ID -> version -> content
digest -> canonical expected-policy ref -> expectation. For run-backed validation,
assert the phase-first total order: resource -> fixture/policy collection duplicate ->
missing/extra pair coverage -> fixture identity/version/content/ref agreement ->
canonical fixture/policy document hash -> normalized expectation/reference semantics ->
scenario fixture kind -> policy-fixture expectation -> bundle access join. Cover
scenario, invocation, and normalized-artifact roles with all literal `@fixture`,
`@policy`, `@fixtures`, and `@policies` pointers.

Extend the isolated downstream harness with `draft_cross_document.rs`: try each public
root draft directly in the applicable S11 function and assert a type-mismatch
diagnostic against the opaque document parameter. It must not pass merely because the
function name or crate import is missing. The positive downstream source continues to
promote first and may enter S11 only with the resulting opaque documents.

- [ ] **Step 2: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-06-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red cross-document 'unresolved import `nativeinfer_spike_contract::validate_policy_fixture`' cargo test -p nativeinfer-spike-contract --test cross_document_contract --locked
assert_red draft-boundary 'unresolved import `nativeinfer_spike_contract::validate_policy_fixture`' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cross_document_boundary --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL on absent S11 functions/typestates. Record one duplicate-coverage RED
and one canonical-document-hash RED so a shallow ID-only join cannot count as progress;
also record the focused draft-to-S11 compile-fail RED.

- [ ] **Step 3: Implement exact pair coverage and agreement**

Treat fixture/policy inputs as bounded sequences, never maps. Reject a second canonical
pair key even if bytes match; then reject missing and unreferenced supplied members with
the registered role/key/index/child ordering. After coverage, verify IDs, versions,
content identity, canonical policy ref, and exact canonical document hashes.

- [ ] **Step 4: Implement normalized semantic and access joins**

Only after earlier phases pass, compare the resolved expectation's structural/reference
choice, normalization ID/revision, unit, encoding, and reference-content digest. When
both normalized artifact and comparison exist, preserve the spec's artifact-first child
ownership for copied facts. Then check scenario fixture kind and policy-fixture
expectation before recomputing fixture/policy/run access joins and retaining those joins
privately in the bundle.

- [ ] **Step 5: Verify GREEN and typestate isolation**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-06-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test cross_document_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cross_document_boundary --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: PASS; a locally validated run alone cannot be indexed, published, durably
opened, or exported, and S11 never opens fixture/audio/evidence bytes.

- [ ] **Step 6: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-06-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): bind policy and fixture references"
```

- [ ] **Step 7: Submit the Task 6 report and obtain all reviews**

Validator checks literal S11 pointers and phase-first ordering. Rust checks owned opaque
joins and bounded/fallible collection construction. Security checks no last-write-wins
maps, no caller join, and no content access. All must PASS.

---

### Task 7: S12 Index, Artifact-Source, and Publication Typestates

**Files:**
- Create: `crates/nativeinfer-spike-contract/src/publication.rs`
- Modify: `crates/nativeinfer-spike-contract/src/registry.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/tests/publication_typestate_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/draft_publication.rs`

**Interfaces:**
- Exposes exactly:

```rust
pub fn validate_index_run(
    index: IndexEntryDocument,
    bundle: ReferenceValidatedRunBundle,
) -> Result<IndexValidatedRunBundle, EvidenceError>;
impl<'a> ArtifactByteSource<'a> {
    pub fn from_reader(
        storage_key: EvidenceArtifactStorageKey,
        reader: &'a mut (dyn std::io::Read + Send),
    ) -> Self;
}
impl<'a> ArtifactByteSources<'a> {
    pub fn try_from_iter<I>(sources: I) -> Result<Self, EvidenceError>
    where
        I: IntoIterator<Item = ArtifactByteSource<'a>>;
}
pub fn bind_artifact_byte_sources<'a>(
    bundle: ReferenceValidatedRunBundle,
    sources: ArtifactByteSources<'a>,
) -> Result<ArtifactBoundRun<'a>, EvidenceError>;
pub fn prepare_publication<'a>(input: ArtifactBoundRun<'a>)
    -> Result<ValidatedRunPublication<'a>, EvidenceError>;
```

- All source/bound/publication values are private-representation, consuming,
  non-`Clone`, and non-Serde.

- [ ] **Step 1: Write S12 and compile-fail tests first**

Cover the five index bindings: run ID, canonical run hash, derived run storage ref,
timestamp, and access class. Cover source collector item 4097 before duplicate,
fallible reserve, exact/case-fold key duplicates, lexicographically first missing
expected key, and only-then first extra key. Add compile-fail docs for plain run/index,
raw map/iterator, unvalidated pair, borrowed-reader mutation, source reuse, injected
derived index, and direct publication construction. Extend the isolated downstream
harness with a typed root draft passed into the first S12/publication entrypoint; pin
the type-mismatch diagnostic so missing imports do not masquerade as storage-boundary
proof.

- [ ] **Step 2: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-07-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red publication-typestate 'unresolved import `nativeinfer_spike_contract::validate_index_run`' cargo test -p nativeinfer-spike-contract --test publication_typestate_contract --locked
assert_red draft-publication 'unresolved import `nativeinfer_spike_contract::validate_index_run`' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract publication_boundary --locked
assert_red publication-docs 'cannot find function `validate_index_run`' cargo test -p nativeinfer-spike-contract --doc --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because S12 APIs/typestates are absent. Record one runtime coverage
failure and one compile-fail boundary result.

- [ ] **Step 3: Implement index validation and bounded source collection**

Consume the index and bundle, compare exactly the five bindings in registered child
order, and retain both only on success. The source collector ignores iterator size
hints, calls `next` at most 4097 times, checks resource before retention, fallibly
reserves, then sorts/checks exact and ASCII-fold storage-key duplicates.

- [ ] **Step 4: Implement exact source binding and derived publication**

Bind every and only expected source in canonical artifact-key order and retain
exclusive reader borrows. `prepare_publication` consumes that bound value and privately
derives the exact index/canonical bytes; only the index stores the canonical run
SHA-256, and the run has no self-hash. It accepts no separate index, byte map, source
collection, raw run bytes, or `RunDocument`.

- [ ] **Step 5: Verify GREEN and reader ownership**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-07-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test publication_typestate_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract publication_boundary --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: PASS; no I/O occurs during collection/binding, item 4097 stops iteration, and
the caller cannot mutate or reuse a reader until the bound/publication value drops or
is consumed.

- [ ] **Step 6: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-07-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): bind publication sources and index"
```

- [ ] **Step 7: Submit the Task 7 report and obtain all reviews**

Validator checks every S12 code/pointer/order. Rust checks lifetimes, consuming states,
and no raw-map bypass. Security checks iterator/resource bounds and exact reader/source
binding. All must PASS.

---

### Task 8: S14 Sealed Capability Profiles and Qualification Gates

**Files:**
- Create: `crates/nativeinfer-spike-contract/src/storage.rs`
- Create: `crates/nativeinfer-spike-contract/src/storage/tests.rs`
- Modify: `crates/nativeinfer-spike-contract/src/registry.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/capability_conversion.rs` (`cf-capability-conversion`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/shared_capability_superprofile.rs` (`cf-shared-capability-superprofile`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/capability_literal.rs` (`cf-capability-literal`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/capability_from_root.rs` (`cf-capability-from-root`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/capability_traits.rs` (`cf-capability-traits`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/lease_control_io.rs` (`cf-lease-control-io`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/lease_control_escape.rs` (`cf-lease-control-escape`)

**Interfaces:**
- Declares opaque `EvidencePublishCapability`, `EvidenceReadCapability`, and
  `ArtifactCommitCapability` types with no Phase 2 production positive constructor.
- Defines separate crate-private sealed publish/read qualification traits and state
  transitions; there is no shared capability supertrait or conversion.
- Defines a bounded 64-slot process root-gate model, sealed lease-control surface, and
  fixed qualification-to-error mapping for later S14 operations.

- [ ] **Step 1: Write exhaustive profile matrices and surface tests first**

Generate one row per primitive in each profile. Removing a selected-profile primitive
must return exact unsupported triple at `/$storage`; removing any publish-only primitive
must still allow the complete read test profile without invoking its spy. Add compile-
fail targets owned by this task, each registered explicitly in the downstream
`Cargo.toml` and executed by one same-named harness test:

- `cf-capability-conversion`: `From`/`Into`/`AsRef`/`Deref` and cast attempts, anchored
  to the missing conversion trait;
- `cf-shared-capability-superprofile`: the exact absent shared-superprofile import;
- `cf-capability-literal`: private-field literal construction;
- `cf-capability-from-root`: the absent plain-root/path constructor;
- `cf-capability-traits`: dedicated non-`Clone`, Serialize, and Deserialize trait
  diagnostics;
- `cf-lease-control-io`: absent read/write/seek/truncate/sync methods; and
- `cf-lease-control-escape`: absent raw-handle and path projection methods.

Each checked-in source is independent and has its own diagnostic set. The harness must
actually run `cargo check --manifest-path <downstream> --bin <target> --locked
--offline`, require nonzero status, and match only that target's dedicated diagnostics;
it also rejects a missing prerequisite public capability type, so the intentionally
absent shared-superprofile diagnostic cannot pass before Task 8 exists. A missing
source/target, unexecuted command, generic missing-crate error, or diagnostic from
another case fails. Record the exact seven cases once in the harness's typed
`TASK_08_COMPILE_FAIL_CASES` owner table; Task 13 must consume and audit that table,
not restate it as strings.

- [ ] **Step 2: Add the zero-residual capability gate tests**

For every abort, explicit failure, early-`Drop`, and atomic `FailedNoVisibility` point,
make the test adapter report whether it leaves a committed, visible, addressable,
retained, or cleanup-pending byte/object, a staging handle, or any other live handle.
Any nonzero residual must make `ArtifactCommitCapability` qualification return
`evidence.storage_unsupported` before recorded-content I/O. Only a deterministic
test-only sink whose every abort path proves zero residual may construct the private
test capability; bounded quarantine or deferred cleanup is never an alternative.

- [ ] **Step 3: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-08-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red capability-profile 'cannot find type `EvidencePublishCapability`' cargo test -p nativeinfer-spike-contract storage::tests::capability --locked
assert_red capability-docs 'cannot find type `EvidencePublishCapability`' cargo test -p nativeinfer-spike-contract --doc --locked
assert_red cf-capability-conversion 'compile-fail mismatch: cf-capability-conversion' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_conversion --locked
assert_red cf-shared-capability-superprofile 'compile-fail mismatch: cf-shared-capability-superprofile' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_shared_capability_superprofile --locked
assert_red cf-capability-literal 'compile-fail mismatch: cf-capability-literal' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_literal --locked
assert_red cf-capability-from-root 'compile-fail mismatch: cf-capability-from-root' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_from_root --locked
assert_red cf-capability-traits 'compile-fail mismatch: cf-capability-traits' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_traits --locked
assert_red cf-lease-control-io 'compile-fail mismatch: cf-lease-control-io' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_lease_control_io --locked
assert_red cf-lease-control-escape 'compile-fail mismatch: cf-lease-control-escape' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_lease_control_escape --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because sealed profiles and qualification states are absent. Record a
read-pass/publish-missing case and a residual-abort rejection as separate RED evidence.
Every focused downstream test must have executed its exact Cargo target and failed on
that case's diagnostic mismatch; one aggregate harness failure cannot replace the seven
observations.

- [ ] **Step 4: Implement non-interconvertible publish/read qualification**

Publish owns stable private root, handle-relative safety, gate/lease, secure RNG,
create/write, collision reopen, bounded temp recovery, same-volume no-replace rename,
and file/reopened-child/parent durability. Read owns only stable private root,
root-relative no-follow reopen/open/read/stat, safety/identity/hash verification,
gate/crash-release lease, sealed read handle, and `NoContractMutation`. Never probe a
primitive owned only by the other profile.

- [ ] **Step 5: Implement fail-closed platform and gate behavior**

Keep production positive constructors absent on every OS because Phase 2 provides no
production adapter. Independently, make every Windows publish qualification test return
unsupported before root/lock/temp/source/mutation operations; a complete Windows read
test profile may still qualify. Implement same-root alias reuse, busy-before-capacity,
root 64/65, fallible table reserve, healthy slot reuse, sticky per-root poison, and
process-global mutex poison without serializing/logging root identity.

- [ ] **Step 6: Verify GREEN and absence of production authority**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-08-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract storage::tests::capability --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_conversion --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_shared_capability_superprofile --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_literal --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_from_root --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_capability_traits --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_lease_control_io --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_lease_control_escape --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo doc -p nativeinfer-spike-contract --no-deps --locked
git diff --check
```

Expected: profile matrices, Windows zero-operation spy, root-gate cases, and
zero-residual rejection PASS. Public docs expose opaque consumer types but no positive
capability constructor or adapter implementation surface. All seven downstream targets
were independently executed, failed compilation for their own dedicated diagnostics,
and made the outer harness tests PASS.

- [ ] **Step 7: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-08-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): seal storage capability profiles"
```

- [ ] **Step 8: Submit the Task 8 report and obtain all reviews**

Validator checks exact profile membership, stable triples, and seven source/target/
runner/diagnostic records. Rust checks sealed traits, no conversion, linear guards,
compile-fail prerequisite resolution, and panic-free Drop. Security checks no weaker/
path fallback, capability or handle escape, Windows pre-operation rejection, sticky
poison, and zero-residual capability qualification. All must PASS.

---

### Task 9: S14 Publication State Machine and Immutable Commit Index

**Files:**
- Modify: `crates/nativeinfer-spike-contract/src/storage.rs`
- Modify: `crates/nativeinfer-spike-contract/src/storage/tests.rs`
- Create: `crates/nativeinfer-spike-contract/src/storage/publication_tests.rs`
- Modify: `crates/nativeinfer-spike-contract/src/registry.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/src/main.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/receipt_surface.rs`

**Interfaces:**
- Exposes the future-adapter surface exactly:

```rust
pub fn publish<'a>(
    capability: EvidencePublishCapability,
    publication: ValidatedRunPublication<'a>,
) -> Result<PublishDisposition, EvidenceError>;
pub enum PublishDisposition {
    Published(PublishedRunReceipt),
    AlreadyPublished(PublishedRunReceipt),
}
```

- The production call remains unreachable in Phase 2 because no production adapter can
  construct `EvidencePublishCapability`; deterministic crate-private test adapters
  exercise the full state machine without touching a real filesystem.
- `PublishedRunReceipt` is opaque, non-`Clone`, non-Serde, and has no public field or
  method. It carries no read capability/root/lease/member-selection authority and has
  no conversion to `IndexValidatedRunBundle` or `DurablePublishedRun`. It is the sole
  public terminal exception after the entirely private pre-receipt publication chain
  and can only be pattern-bound from a disposition, moved, or dropped.

- [ ] **Step 1: Write recovery and pre-mutation marker tests first**

Cover total nonstructural `tmp/v1` entries 0, 4096, and 4097; 4095 matching plus one
unknown; 4096 unknown; second-pass injection; reserve failure; malicious matching
entry; delete/sync failure; and exact iterator-call/name-redaction counters. Then cover
every `CommitIndexProbeOutcome`: `Absent`, `ExactCanonical`,
`PresentValidAlternate`, `PresentMalformed`, `PresentOversized`,
`PresentSelfOrBindingInvalid`, `PresentUnreadable`, `PresentUnsafe`, and `Unsupported`.
Permission/open/first-metadata/non-`Interrupted` read errors and call-budget exhaustion
must be
`PresentUnreadable -> evidence.storage_integrity` at `/run_storage_ref`, with zero
mutation. Pin the one-handle byte acquisition exactly: one fixed
`[u8; MAX_INDEX_DOCUMENT_RAW_BYTES + 1]` buffer, i.e. `[u8; 65_537]`, zero dynamic
allocation, advisory metadata size ignored, sequential reads into the unused suffix,
and parsing only after EOF at no more than 65,536 accumulated bytes. Byte 65,537 is
immediately `PresentOversized` with no parse or later read. A zero-byte read is the sole
EOF; a positive one-byte read is progress. Exactly 65,536 one-byte reads plus the
mandatory one-byte EOF probe use 65,537 calls and reach parsing; one intervening
`Interrupted` makes that complete sequence consume all 65,538 permitted calls; any
further required attempt is not issued and returns `PresentUnreadable`. Every attempted
read, including `Interrupted`, counts toward
`MAX_COMMIT_INDEX_READ_CALLS = 65_538`; prove no hidden retry, seek, reopen, second data
handle, or metadata-sized allocation.

- [ ] **Step 2: Write artifact/run/index operation-order tests first**

Assert platform gate -> publish-profile/root qualification -> process gate -> lock
create-or-reopen -> same-descriptor verification -> lock-file barrier -> `locks`
parent barrier -> sealed lock leaf -> OS lease -> bounded temp recovery ->
commit probe -> canonical artifacts -> run -> index. For every object cover parent
depth, leaf, candidate temp, write-sync-close-read-only-reopen-rebind-close, no-replace
rename/collision, newly opened final verification, and barriers. Add exact-marker versus
no-marker matrices:

- `ExactCanonical` plus any candidate-bound different current final is integrity;
- only `PresentValidAlternate` or `NoExactCommitMarker` valid-different collision is
  conflict;
- artifact conflict points to its storage key, while run and every index conflict point
  to `/run_storage_ref`; `/$storage` is unreachable for schema-v1 object conflicts.

Add Task 9's no-test-cfg base `receipt_surface.rs` witness without naming the not-yet-
implemented durable-open API. Its positive compile-pass exhaustively matches both
`PublishDisposition` variants, binds the `PublishedRunReceipt`, moves it, and drops it.
Separate compile-fail cases prove every named pre-receipt state through private `Index`
is absent at the crate root, a receipt literal cannot be built, and a resolved receipt
has no field or inherent method, `Clone`, Serialize, Deserialize, conversion into the
already-existing `IndexValidatedRunBundle`, or publish/read capability extraction.
Register a dedicated diagnostic anchor for each attempt; only the pre-receipt-name
cases may intentionally fail on their exact unresolved crate-root item, while a missing
receipt/import or one unrelated first error cannot satisfy any resolved-receipt case.

- [ ] **Step 3: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-09-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG="$NATIVEINFER_PHASE2_TARGET/publication.log"
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
cargo test -p nativeinfer-spike-contract storage::publication_tests --locked >"$RED_LOG" 2>&1
RED_STATUS=$?
RED_FAILURES=0
test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
rg -F -q 'cannot find function `publish`' "$RED_LOG" || RED_FAILURES=$((RED_FAILURES + 1))
RECEIPT_LOG="$NATIVEINFER_PHASE2_TARGET/receipt-surface.log"
cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract receipt_surface --locked >"$RECEIPT_LOG" 2>&1
RECEIPT_STATUS=$?
test "$RECEIPT_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
rg -F -q 'cannot find type `PublishedRunReceipt`' "$RECEIPT_LOG" || RED_FAILURES=$((RED_FAILURES + 1))
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because `publish`, marker typestates, recovery, and ordered object states
are absent. Record one initial-index unreadable RED and one exact-marker/no-marker
classification RED. The receipt RED must be the absent `PublishedRunReceipt` API; after
GREEN the same registered fixture must fail only on each intended field/method/trait/
conversion/capability diagnostic.

- [ ] **Step 4: Implement bounded lease/recovery and marker classification**

Use private consuming states for verified root -> process gate -> lock
create-or-reopen/verify/barriers -> sealed leaf -> lease, then two-pass recovery and the
closed commit-index enum. Count every non-`.`/`..` entry before grammar testing; entry
4097 and reserve failure precede unknown integrity, and unknown integrity precedes any
matching-entry reopen/delete. Only `Absent` constructs `NoExactCommitMarker`; only
exact candidate bytes construct `ExactCommitMarker`; every other outcome terminates
before final-namespace mutation. Implement the probe with the sole verified index-leaf
handle and fixed `[u8; 65_537]` stack buffer. Ignore metadata size for acceptance and
read bounds; issue sequential suffix reads, count every attempt including
`Interrupted`, stop before issuing call 65,539, treat byte 65,537 as oversized, and
invoke the bounded parser only after actual EOF with at most 65,536 bytes. No dynamic
buffer, seek, accumulating adapter buffer, reopen, or second data handle is allowed.

- [ ] **Step 5: Implement artifact-before-run-before-index publication**

Process candidate artifacts in canonical raw storage-key order. Use constant-memory
bounded source reads, exactly one 128-bit secure nonce per candidate, private create-new
central temps, and the write-only -> sync -> consuming close -> exact read-only reopen
transition. No successful rename may enter generic named-temp cleanup. Post-rename
final-open/read/close failure leaves one immutable unpublished orphan, performs no later
barrier/object/index/repair, and is recoverable only by a later exact-object-reuse call.

- [ ] **Step 6: Implement idempotence without silent repair**

Under `ExactCommitMarker`, verify-only every committed component, consume candidate
sources through central temps, compare exact bytes, clean temps, and resynchronize;
never create/replace/repair final namespace. Under `NoExactCommitMarker`, allow only
no-replace publication. Return `Published` only after a new exact index and parent are
durable, carrying only a new `PublishedRunReceipt`. Return `AlreadyPublished` only
after exact index plus every artifact/run/index and barrier is revalidated, again with
only a receipt. Construct the selected public disposition/receipt only after the OS
lease and process gate have been successfully released; every operation, cleanup, and
release-failure spy before that point observes no receipt construction. Preserve a
selected primary error over cleanup/release failures and sticky-poison the root when
lease release fails.

- [ ] **Step 7: Verify GREEN and no real storage use**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-09-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract storage::publication_tests --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract receipt_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: all state/operation/error triples PASS in the deterministic adapter; no test
creates a repository evidence root or claims Linux/macOS/Windows filesystem support.

- [ ] **Step 8: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-09-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): model immutable evidence publication"
```

- [ ] **Step 9: Submit the Task 9 report and obtain all reviews**

Validator checks every S14 publication outcome, literal pointer, byte 65,537 outcome,
65,537/65,538-call boundary, and every Task 9 receipt-surface diagnostic. Rust checks
the one-handle fixed-buffer probe, opaque receipt fields/methods/traits, linear states,
one-rename paths, and no fallible action after successful final commit. Security checks
no receipt capability extraction, no-follow confinement, no repair, bounded recovery/
source reads, redacted names, primary preservation, and the absence of a production
adapter. All must PASS.

---

### Task 10: Cross-Session Durable Read Reopening

**Files:**
- Modify: `crates/nativeinfer-spike-contract/src/storage.rs`
- Modify: `crates/nativeinfer-spike-contract/src/storage/tests.rs`
- Create: `crates/nativeinfer-spike-contract/src/storage/durable_read_tests.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/receipt_surface.rs`

**Interfaces:**
- Exposes the future-adapter surface exactly:

```rust
pub fn open_durable_published_run(
    capability: EvidenceReadCapability,
    bundle: IndexValidatedRunBundle,
) -> Result<DurablePublishedRun, EvidenceError>;
```

- `DurablePublishedRun` owns exact validated metadata/member bindings plus an opaque
  root capability; it exposes no host path, raw handle, source reader, bytes, or
  publication disposition.
- The read path is `NoContractMutation`; it cannot call a publish-only state or
  operation.

- [ ] **Step 1: Write process-A/process-B reconstruction tests first**

In the deterministic adapter, have process A publish then drop every source/in-memory
publication value and its opaque `PublishedRunReceipt`. A receipt-to-read shortcut must
fail to compile. Process B must strictly parse stored canonical run/index metadata,
rebuild fixture/policy joins, call `validate_index_run`, independently qualify read,
and re-open the exact index -> run -> canonical artifacts before obtaining
`DurablePublishedRun`. A shortcut using process-A typestate or raw artifact source must
fail to compile. Extend Task 9's same registered no-test-cfg `receipt_surface.rs`
fixture without weakening or postponing any base receipt case. Now that the durable API
exists, add dedicated failures for using a receipt as the
`open_durable_published_run` capability argument, converting it into
`DurablePublishedRun`, or invoking the durable handle's member-selection method on the
receipt. Only
`open_durable_published_run(EvidenceReadCapability, IndexValidatedRunBundle)` may
construct the durable handle.

- [ ] **Step 2: Write the complete read fault matrix first**

Cover root unsupported/resource/busy/acquire-unavailable; prove the bounded process
gate is acquired before any existing lock-chain or sealed lock-leaf observation; then
cover lock-chain exact-safe-missing integrity, unsafe facts, Windows share busy, and other reopen unavailable at
`/@storage/locks/recorder.lock`; then every index/run/artifact parent and leaf safe
missing, unsafe, permission/transient/open/metadata/read I/O, oversize, malformed,
noncanonical, self/binding, short/extra, size/hash, and fixed-field drift outcome.
Successfully current-unsafe beats still-safe drift/hash; metadata-query I/O establishes
no fact and is unavailable.

- [ ] **Step 3: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-10-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red durable-read 'cannot find function `open_durable_published_run`' cargo test -p nativeinfer-spike-contract storage::durable_read_tests --locked
assert_red durable-read-docs 'cannot find function `open_durable_published_run`' cargo test -p nativeinfer-spike-contract --doc --locked
assert_red receipt-surface-durable 'cannot find function `open_durable_published_run`' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract receipt_surface --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because durable reopen is absent. Record the cross-session positive RED,
a no-mutation negative RED, and the focused downstream witness's missing-durable-API
diagnostic. After GREEN, that witness must fail only on the intended receipt
method/conversion attempts, never on a missing import or type.

- [ ] **Step 4: Implement independent exact durable reopen**

Consume the read capability and index-validated bundle, acquire the bounded process
gate, classify/reopen the existing lock chain and sealed lock leaf, and only then
acquire its sealed lease; independently verify canonical index/run bytes, five index
bindings, recomputed access join, member table, and every artifact's no-follow
path/security/volume/type/link/size/hash facts. Translate stored-object parser failures
to S14 integrity at the owning pointer; never leak an S0-S10 parser detail from this
entrypoint.

- [ ] **Step 5: Enforce `NoContractMutation` by construction and spies**

The read adapter surface contains only root-relative reopen/open/read/stat,
identity/security/hash verification, gate/lease acquire/release, and optional no-atime
hint. It has no create, mkdir, delete, rename, write, truncate, metadata set, temp,
recovery, sync, barrier, publication, or repair method. Ambient atime/audit updates are
outside the contract and must not become a zero-physical-write claim.

- [ ] **Step 6: Verify GREEN and cross-session isolation**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-10-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract storage::durable_read_tests --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract receipt_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: PASS; operation spies report zero forbidden source-root operations on every
success/failure path, no raw source is accepted, and no read call returns a publication
disposition.

- [ ] **Step 7: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-10-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): verify durable evidence across sessions"
```

- [ ] **Step 8: Submit the Task 10 report and obtain all reviews**

Validator checks the independent read rank/pointers. Rust checks ownership across
reconstruction, the receipt compile witness, and the absence of publication state.
Security checks NoContractMutation, repeated safety observations, lease release/poison,
and no metadata-to-content shortcut. All must PASS.

---

### Task 11: Transactional Recorded-Artifact Verification with Zero-Residual Abort

**Files:**
- Modify: `crates/nativeinfer-spike-contract/src/storage.rs`
- Modify: `crates/nativeinfer-spike-contract/src/storage/tests.rs`
- Create: `crates/nativeinfer-spike-contract/src/storage/transaction_tests.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/recorded_slot_surface.rs` (`cf-recorded-slot-surface`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/recorded_slot_retarget.rs` (`cf-recorded-slot-retarget`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/provisional_verifier_surface.rs` (`cf-provisional-verifier-surface`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/transactional_sink_surface.rs` (`cf-transactional-sink-surface`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/finalized_state_surface.rs` (`cf-finalized-state-surface`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/recorded_marker_conversion.rs` (`cf-recorded-marker-conversion`)
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/committed_artifact_surface.rs` (`cf-committed-artifact-surface`)

**Interfaces:**
- Exposes the future-adapter surface exactly:

```rust
impl DurablePublishedRun {
    pub fn select_recorded_artifact<'r>(
        &'r mut self,
        key: &EvidenceArtifactStorageKey,
    ) -> Result<RecordedArtifactSlot<'r>, EvidenceError>;
}
impl<'r> RecordedArtifactSlot<'r> {
    pub fn verify_recorded_artifact(
        self,
        capability: ArtifactCommitCapability,
    ) -> Result<CommittedVerifiedArtifact, EvidenceError>;
}
```

- `RecordedArtifactSlot`, private verifier/sink/finalized states, and committed result
  expose no `Read`, chunk, callback, raw handle/path, buffer, sink, serialization, clone,
  or retargeting API.
- Implements only this private chain:
  `RecordedArtifactSlot -> RecordedReadRootQualified -> RecordedReadLeased ->
  RecordedReadExactCommitMarker -> ProvisionalArtifactVerifier + inaccessible
  TransactionalArtifactSink -> FinalizedUncommittedArtifact ->
  ReleasedFinalizedArtifact -> AtomicVisibilityCommitOutcome ->
  CommittedVerifiedArtifact`. The recorded-read marker cannot convert to either
  publication marker or any path/handle state.

- [ ] **Step 1: Write membership and transactional-order tests first**

An exact member selects a slot; a nonmember or case-only alias returns
`evidence.invalid_identity`, fixed summary
`evidence recorded artifact reference does not resolve`, at
`/evidence_artifacts/$cross_document` before any adapter call. Assert the irreversible
order: consume slot/capability -> requalify the durable root under the read profile ->
process gate -> classify/reopen the existing lock chain -> verify and seal the exact
lock leaf -> read-only lease -> exact stored commit-index marker -> exact
index/run/member namespace -> selected artifact's strict same-handle
open/check -> inaccessible staging -> first-N write/hash -> separate one-byte EOF probe
-> digest/fixed-field recheck on that handle -> sink finalize -> explicit lease
unlock/close and process-gate release -> exactly one atomic visibility commit.
`Committed` is the last fallible operation.

- [ ] **Step 2: Write the exact byte-budget and failure matrix first**

For declared length N and artifact length N, sink/hash receives N and one EOF probe
occurs. For artifact length N+1, sink/hash still receives only N, the probe byte never
reaches the sink/hash, and integrity wins. A first-N recorded-artifact/sink I/O failure
prevents the probe. Cover early/extra EOF; root requalification; root-gate/lock/lease;
exact-marker index/run/member binding;
selected parent/leaf missing, unsafe, drift, and observation I/O; late tamper; sink
write/finalize; lease release; early Drop; and atomic `FailedNoVisibility`. Every
pre-marker failure must report zero sink or recorded-artifact byte operation, and the
recorded-read chain must expose zero recovery/create/write/sync/publication operation.

Own and register these independent downstream compile-fail targets before RED:

- `cf-recorded-slot-surface`: no direct read/chunk/callback/raw-handle/path/buffer,
  `Clone`, Serialize, or Deserialize surface on `RecordedArtifactSlot`;
- `cf-recorded-slot-retarget`: no cross-run/key/slot retarget method or conversion;
- `cf-provisional-verifier-surface`: the verifier remains crate-private and cannot
  expose provisional bytes;
- `cf-transactional-sink-surface`: the sink remains crate-private and caller-
  unconstructible;
- `cf-finalized-state-surface`: finalized/released/atomic states remain private,
  non-`Clone`, and non-retryable;
- `cf-recorded-marker-conversion`: the private recorded marker cannot convert to a
  publication marker, path/handle state, or publication operation; and
- `cf-committed-artifact-surface`: `CommittedVerifiedArtifact` has no read/path/bytes/
  sink/mutation method, field, `Clone`, Serialize, or Deserialize surface.

Each source has one explicit downstream Cargo target and harness test. The harness
executes its exact `cargo check --locked --offline`, requires nonzero status, matches
that case's dedicated diagnostics, and rejects a missing prerequisite public slot/
verification API. Thus an intentionally private unresolved item cannot satisfy RED
before Task 11 exists, and no aggregate or unrelated compiler error counts. Record the
exact seven cases once in typed `TASK_11_COMPILE_FAIL_CASES`; Task 13 consumes and
audits this owner table without string duplication.

- [ ] **Step 3: Make zero residual an executable hard gate**

At every failure/drop injection, assert all of: zero committed bytes, zero visible or
addressable bytes, zero retained staging objects, zero live handles, and zero pending
cleanup. Add a deliberately nonconforming test sink whose abort leaves one inaccessible
orphan; qualification must reject it as unsupported before recorded-artifact/root I/O.
Do not weaken this to “zero visible bytes.”

- [ ] **Step 4: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-11-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red transaction 'no method named `verify_recorded_artifact`' cargo test -p nativeinfer-spike-contract storage::transaction_tests --locked
assert_red transaction-docs 'no method named `verify_recorded_artifact`' cargo test -p nativeinfer-spike-contract --doc --locked
assert_red cf-recorded-slot-surface 'compile-fail mismatch: cf-recorded-slot-surface' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_recorded_slot_surface --locked
assert_red cf-recorded-slot-retarget 'compile-fail mismatch: cf-recorded-slot-retarget' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_recorded_slot_retarget --locked
assert_red cf-provisional-verifier-surface 'compile-fail mismatch: cf-provisional-verifier-surface' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_provisional_verifier_surface --locked
assert_red cf-transactional-sink-surface 'compile-fail mismatch: cf-transactional-sink-surface' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_transactional_sink_surface --locked
assert_red cf-finalized-state-surface 'compile-fail mismatch: cf-finalized-state-surface' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_finalized_state_surface --locked
assert_red cf-recorded-marker-conversion 'compile-fail mismatch: cf-recorded-marker-conversion' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_recorded_marker_conversion --locked
assert_red cf-committed-artifact-surface 'compile-fail mismatch: cf-committed-artifact-surface' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_committed_artifact_surface --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because slot-bound verification and zero-residual transactional states
are absent. Record an N+1 RED, a missing recorded-read exact-marker RED, and a
nonconforming-abort qualification RED. Each of the seven focused harness tests must
execute its named Cargo target and fail on its own diagnostic mismatch; one aggregate
failure is not evidence.

- [ ] **Step 5: Implement inaccessible staging and exact verification**

Consume both slot and sealed capability, then independently requalify the durable root,
acquire the process gate, classify/reopen the existing lock chain and sealed lock leaf,
then acquire its read-only lease, verify the exact stored commit index, and
construct `RecordedReadExactCommitMarker`. Under that non-Clone marker, reopen-only
verify index/run/member bindings and the selected artifact's parent chain and single
strict read-only leaf; no Task 9 publication marker or setup handle is reusable. Bind
the private sink internally to the exact run/key/size/digest and stream with constant
memory on that same leaf handle. Recorded-artifact reads are bounded by N+1; sink/hash
input by N. No caller sink or callback crosses the boundary. Current unsafe facts
return unsafe, safe-only identity/fixed-field/content mismatch returns integrity, and
failed observation/recorded-artifact/sink I/O returns unavailable at the selected
artifact pointer.

- [ ] **Step 6: Implement release-before-commit and zero-residual abort**

Finalize while invisible, explicitly release the OS lease and process gate, and only
then attempt the one sealed atomic visibility commit. Every earlier error calls one
infallible, synchronous, verified-zero-residual abort transition. `Drop` can only invoke
that same abort and never commit. If an adapter cannot provide that transition, the
capability constructor remains unavailable. After `Committed`, perform no cleanup,
diagnostic, release, or other fallible/result-selecting operation.

- [ ] **Step 7: Verify GREEN and public surface**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-11-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract storage::transaction_tests --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_recorded_slot_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_recorded_slot_retarget --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_provisional_verifier_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_transactional_sink_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_finalized_state_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_recorded_marker_conversion --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract cf_committed_artifact_surface --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo doc -p nativeinfer-spike-contract --no-deps --locked
git diff --check
```

Expected: every isolated/combined fault PASS with exact triple and zero residual; the
only success is an opaque `CommittedVerifiedArtifact`; spies show the full independent
read requalification/marker chain and no publication/mutation fallback. Phase 2 still
exposes no positive `ArtifactCommitCapability` constructor. All seven downstream
targets were executed independently and made the harness PASS only by failing with
their dedicated diagnostics.

- [ ] **Step 8: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-11-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): verify recorded artifacts transactionally"
```

- [ ] **Step 9: Submit the Task 11 report and obtain all reviews**

Validator checks exact read rank, N/N+1 behavior, and seven source/target/runner/
diagnostic records. Rust checks consuming lifetimes, compile-fail prerequisite
resolution, private recorded-marker separation, same-handle binding, private sink
binding, infallible abort, and last-fallible commit. Security must independently fault
root requalification through commit, prove zero forbidden publication operations or
surface escape, and prove zero residual at every abort/Drop point; any uncertainty is a
FAIL and leaves positive capability construction disabled.

---

### Task 12: Rights, Privacy, and Negative-Only Metadata Export

**Files:**
- Create: `crates/nativeinfer-spike-contract/src/export.rs`
- Create: `crates/nativeinfer-spike-contract/src/export/tests.rs`
- Modify: `crates/nativeinfer-spike-contract/src/registry.rs`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs`
- Create: `crates/nativeinfer-spike-contract/tests/export_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/draft_export.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/export_serde.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/unregistered_export_member.rs`

**Interfaces:**
- Exposes exactly:

```rust
pub fn build_reference_validated_export_set(
    input: Vec<ReferenceValidatedExportMember>,
) -> Result<ReferenceValidatedExportSet, EvidenceError>;
pub fn validate_repository_safe_export(
    input: ReferenceValidatedExportSet,
    approval_context: &ExportApprovalContext,
) -> Result<ValidatedExport, EvidenceError>;
pub fn canonical_export_bytes(value: &ValidatedExport)
    -> Result<Vec<u8>, EvidenceError>;

pub enum ReferenceValidatedExportMember {
    PolicyFixture(ValidatedPolicyFixture),
    Run(ReferenceValidatedRunBundle),
    IndexedRun(IndexValidatedRunBundle),
}
```

- `ReferenceValidatedExportMember` has exactly those three tuple variants and no
  fourth constructor/accessor. `ExportApprovalContext` has no public Phase 2 constructor; authenticated
  positive construction remains future governance-adapter work, and crate-private
  deterministic tests exercise the negative/no-approval context.
- `ReferenceValidatedExportSet` and `ValidatedExport` are private-representation and
  implement neither `Serialize` nor `Deserialize`. The sole external metadata
  serializer is `canonical_export_bytes(&ValidatedExport)`; there is no generic Serde,
  pretty/member/stream serializer, alternate envelope, or content-export API.

- [ ] **Step 1: Write access/privacy/rights cross-product tests first**

Cover the access lattice, all privacy classes, redistribution pending/denied/approved,
reserved ASCII-folded license placeholders, notice pending/present/not-required, and
exact rights/notice tuple binding. Parent, sibling, changed record, changed owner,
changed containing-document hash, and cross-document replay must fail. Put the
authenticated-tuple cross-product in crate-private `src/export/tests.rs`; the public
integration test covers only negative behavior and surface reachability.

Extend the isolated downstream harness with `draft_export.rs`, passing each root draft
and an opaque locally validated document directly to export-set construction. Assert
the closed-member type mismatch so an unavailable name/import cannot count as proof.
Only the exact S11/S12 validated bundle variants may construct
`ReferenceValidatedExportMember`. The positive no-test-cfg source constructs and
exhaustively matches `PolicyFixture`, `Run`, and `IndexedRun`, then calls
`build_reference_validated_export_set`; `unregistered_export_member.rs` attempts one
pinned fourth variant and must fail on that exact missing variant.

Add compile-time negative trait witnesses inside `src/export/tests.rs`: even
`ValidatedExport`, plus every document, draft, join, source, publication, durable-read,
slot, provisional, and committed-artifact state, fails `serde::Serialize` and
`Deserialize`. `export_serde.rs` exercises that public boundary without test cfg. The
only positive serialization witness uses a crate-private authenticated test tuple
solely to obtain `ValidatedExport`, calls `canonical_export_bytes`, and asserts the
literal version-1 three-field canonical envelope. It emits only canonical metadata and
never creates production approval authority. Its writer matrix counts the complete
envelope, not individual member payloads: a reachable large-member set must exceed
`MAX_VALIDATED_EXPORT_CANONICAL_BYTES = 1,048,576`; the private limit seam must accept
that same envelope at `actual_len` and reject it at `actual_len - 1` with
`RES-EXPORT`/`/$resource`, zero allocation, and zero prefix. Add independent checked-
arithmetic-overflow and post-count `try_reserve_exact` failures with the same triple
and no prefix.

- [ ] **Step 2: Write transcript-derived digest replay tests first**

For policy reference, comparison reference/hypothesis, and normalized-output artifact,
vary authority, review ID, fixture ID/version, fixture and policy document hashes,
containing-document hash, digest role, owner-identity digest, scenario/leg/invocation,
artifact key/hash, and normalized digest independently. Prove a multi-fixture run cannot
authorize by first/arbitrary fixture and that an ID in wire data never approves itself.
Pin each compact owner-preimage element and order: governed component/source-artifact
projections retain numeric JSON `size_bytes`, comparison/normalized projections retain
numeric JSON `attempt_number`, and neither may quote those integers. Mutating each
rights or notice field independently must change its exact bound subobject hash; copying
the same rights record into a different containing document must fail the containing-
document binding.

- [ ] **Step 3: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-12-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red export-internal 'cannot find type `ValidatedExport`' cargo test -p nativeinfer-spike-contract export::tests --lib --locked
assert_red export-public 'unresolved import `nativeinfer_spike_contract::build_reference_validated_export_set`' cargo test -p nativeinfer-spike-contract --test export_contract --locked
assert_red export-boundary 'unresolved import `nativeinfer_spike_contract::build_reference_validated_export_set`' cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract export_boundary --locked
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because export-set typestates, approval tuples, and S13 validator are
absent. Record one internal authenticated-tuple replay RED, one empty-context RED, and
the public integration test's absent export-entrypoint RED. Compile-fail construction
boundaries are verified after GREEN; the integration test must never reach a
crate-private approval constructor.

- [ ] **Step 4: Implement bounded validated export sets**

Consume only opaque validated members, enforce nonempty/4096 maximum with fallible
reservation, sort by kind and fixture/run key, reject duplicate fixture-policy/run keys
including bundle/index-bundle overlap, and privately recompute every nested access join.
No locally validated plain document, source holder, bound run, publication, provisional
verifier, or caller-declared join may enter.

- [ ] **Step 5: Implement exact metadata-only export validation**

Require every document/nested metadata class to be exactly `repository_safe`, privacy
to be `public_non_sensitive`, every rights/notice state to be approved and exactly
authenticated, and every transcript-derived digest to match its complete typed tuple.
Scan typed tokens/canonical bytes only as defense in depth; never inspect artifact
bytes or pretend the scan recognizes arbitrary transcript content.

Implement `canonical_export_bytes` with a checked non-allocating size pass, one exact
bounded allocation, and exactly
`export_schema_version: 1`,
`export_kind: "nativeinfer_phase2_asr_evidence"`, then `documents: [...]` in that
three-field order and flattened canonical member order. Count every fixed envelope
byte, delimiter, and owned canonical document byte. Checked overflow or a complete
count greater than `MAX_VALIDATED_EXPORT_CANONICAL_BYTES = 1,048,576` returns
`RES-EXPORT` at `/$resource` before allocation. The crate-private counter seam accepts
`actual_len` and rejects `actual_len - 1` with zero allocation/prefix. Only an accepted
count may make one `try_reserve_exact`; reserve failure returns the same triple without
a prefix, and success emits exactly the counted length. Expose no alternate Serde,
pretty, per-member, iterator, or streaming serializer.

- [ ] **Step 6: Keep Phase 2 positive approval/export construction absent**

Production code exposes no way to construct or populate approval sets. Crate-private
tests may construct the empty context and deterministic authenticated tuples solely to
cover validator logic, but no test helper, feature, default, deserializer, public
constructor, or public struct literal may ship as an authority bypass. No content-export
overload accepts `CommittedVerifiedArtifact` yet.

- [ ] **Step 7: Verify GREEN and non-disclosure**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-12-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract export::tests --lib --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test export_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract export_boundary --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy -p nativeinfer-spike-contract --all-targets --locked -- -D warnings
git diff --check
```

Expected: internal validator cross-product and literal canonical-export goldens PASS;
every public Phase 2 positive approval attempt is unreachable or rejected,
`ValidatedExport` has no Serde path, canonical metadata contains none of the prohibited
raw/content/location fields, all three and only three export-member variants compile,
the sole public export serializer is `canonical_export_bytes`, and no artifact byte
reader is called.

- [ ] **Step 8: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-12-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add crates/nativeinfer-spike-contract
git commit -m "feat(evidence): enforce private negative export boundary"
```

- [ ] **Step 9: Submit the Task 12 report and obtain all reviews**

Validator checks S13 ordering, exact tuples, the 1,048,576-byte full-envelope ceiling,
and private-limit/overflow cases. Rust checks the complete-envelope counter, single
`try_reserve_exact`, closed member/approval types, and serialization reachability.
Security checks replay resistance, privacy joins, reserved licenses, no self-approval,
no raw bytes, zero prefix on failure, and absence of positive authority. All must PASS.

---

### Task 13: Complete Conformance Fixtures and Deterministic Property Tests

**Files:**
- Modify: `Cargo.toml`
- Modify: `Cargo.lock`; Cargo may add only the contract crate's direct dev-dependency
  edge to the already-resolved `syn 2.0.119` package stanza
- Modify: `crates/nativeinfer-spike-contract/Cargo.toml`
- Modify: `crates/nativeinfer-spike-contract/src/lib.rs` only to register a
  `#[cfg(test)]` internal conformance module
- Verify: every production module reached from
  `crates/nativeinfer-spike-contract/src/lib.rs`; the AST audit reads but does not
  rewrite this private module graph
- Verify: `crates/nativeinfer-core/src/lib.rs` and
  `crates/nativeinfer-core/src/portable.rs`; the AST audit reads but does not rewrite
  the exposed portable graph
- Verify: `docs/superpowers/specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md`;
  the total extractor binds this tracked file read-only
- Create: `crates/nativeinfer-spike-contract/src/conformance_tests.rs`
- Create: `crates/nativeinfer-spike-contract/tests/conformance_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/property_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/api_surface_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/spec_manifest_contract.rs`
- Create: `crates/nativeinfer-spike-contract/tests/dependency_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/downstream_workspace_contract.rs`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml`
- Modify: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/src/main.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/src/public_api.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/compile-fail/unregistered_public_surface.rs`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/conformance/v1/README.md`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/conformance/v1/fixture-canonical.json`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/conformance/v1/policy-canonical.json`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/conformance/v1/run-canonical.json`
- Create: `crates/nativeinfer-spike-contract/tests/fixtures/conformance/v1/index-canonical.json`

**Interfaces:**
- Adds no production API.
- Adds pinned `syn = "=2.0.119"` with `full` only as a crate dev-dependency after RED
  and dependency/license/MSRV/lock review; it parses explicit production Rust source
  for tests and cannot enter the library's normal dependency surface.
- Updates the lock with Cargo, then freezes its new SHA; the only allowed baseline
  delta is `nativeinfer-spike-contract`'s local package dependency list gaining the
  edge that resolves to `syn 2.0.119`. The registry `syn` stanza and every other
  resolution/package entry remain identical.
- Produces a typed executable registry-to-test witness table, deterministic property
  generators, a complete executed typestate compile-fail table, an actual-production-
  surface-to-allowlist audit for both production roots, a total tracked-spec manifest
  extractor, a direct-dev-edge/unique-lock-stanza dependency audit, and synthetic
  metadata-only canonical fixtures.
- Does not create `tests/fixtures/asr`, audio, model bytes, raw evidence, hardware
  records, or a repository evidence root.

- [ ] **Step 1: Build a test-ID catalog and write the completeness test first**

Define test-only typed `InvariantWitness`, `PositiveContinuation`, `CompileFailCase`,
`CompilePassCase`, and `PublicSurfaceItem` identifiers. Map each of the 75 registry rows
to an executable negative function pointer and positive-continuation function pointer,
or to a typed `CompileFailCase` whose runner function pointer proves compile-time
unreachability. The completeness runner invokes every function pointer and rejects a
duplicate, missing, uncalled, or panicking entry. A row name, test-name string, fixture
path string, diagnostic string, comment, or boolean marked “covered” without its
executed typed witness cannot satisfy coverage.

Every `CompileFailCase` variant must bind a typed `OwningTask`, one checked-in source
with `include_str!` so a missing fixture is a compile error, one explicitly registered
downstream Cargo target, one runner function, and its own diagnostic anchor. Task 8's
owner set is exactly its seven `cf-capability-*`/`cf-lease-control-*` cases; Task 11's
owner set is exactly its seven `cf-recorded-*`/`cf-provisional-*`/
`cf-transactional-*`/`cf-finalized-*`/`cf-committed-*` cases. The downstream runner
executes that target with `cargo check --locked --offline`, asserts nonzero status, and
matches the case's dedicated anchor. It also proves bidirectional equality between the
typed owner sets, owner-task harness registrations, checked-in compile-fail files,
registered Cargo targets, runner functions, and diagnostic records. An orphan or
wrong-owner file/target, shared unrelated first error, unexecuted case, or string-only
placeholder fails. Task 13 never manufactures a missing owner fixture: it fails and
returns that case to the owning task's RED/GREEN/review loop.

Map every schema-v1 field to its exact type/cardinality owner, all declared sets to one
owner/pointer/rank tuple, every structural object and sum variant to a canonical golden,
the exact core portable nominal declarations and zero-trait/identity-key allowlists,
constructors/accessors/error kinds/privacy surface, every one
of the 14 evidence primitive constructors/accessors, and all 57 catalog entries
(four private validated documents, the seven constructor-private derived validated
counterparts, and every record/sum shape actually exposed by the normative public
construction manifest) to its downstream compile witness, the eight exact run-draft
ancestors to their bottom-up promotion spy, all four root-document/error getters to
their exact return types, every scalar enum variant and sole `as_str`, the complete
Foundation portable-path/error surface, all three
`ReferenceValidatedExportMember` variants, the sole
`canonical_export_bytes(&ValidatedExport)` serializer, and every public opaque state
transition to an allowed and forbidden call. Put the
registry/key/fault-hook catalog in the crate-private `conformance_tests` module; public
integration tests may use only the tracked public API. The typed catalog itself must
reject duplicate/missing row IDs, fields, variants, sets, typestate edges, function
pointers, fixture variants, and executed outcomes.
It also accounts for the disjoint S7 evidence layers: wire triple plus direct
`PrimitiveBuildError` predicate mapping with no Draft for context-free primitive
rejection, versus exact wire/Draft triple parity only for constructor-successful
field-specific rejection.

Give the resource catalog its own typed executable completeness table with exactly 403
function-pointer witnesses. Exactly 401 variants bind one schema-maximum target to its
generated smallest schema-legal root, independent byte/node/depth oracle, and writer-
fit continuation. The remaining two variants bind the 4,096-invocation and 4,096-
scenario global-node conflicts to their separate wire `RES-STREAM` and typed
`RES-DRAFT` runners and zero-operation spies. The table also executes the enclosure
selector over every eligible root/path/closed-sum variant using the recursive complete
`(canonical_len, canonical_bytes, declaration_rank)` key. It enumerates ordered repeat-
minimum elements and every target position. For every set it executes the unforced
`K = N` branch and every forced-target-first `K = N - 1` branch; mandatory-below-
cutoff/equal-length-pool frontier; full
subset serialization in normative writer order; direct
`(total_len, complete_collection_bytes, declaration/class vector)` comparison; and
constructive finite lower-bound certificate. It rejects any per-element projection as
a selector.

The table carries the exact declaration-ordered 17 `SetFrontierProof` IDs:
`LanguageTags`, `ComponentArtifacts`, `SourceArtifacts`,
`SelectedExecutionArtifacts`, `SubjectSources`, `RunSubjects`,
`RunComponentAcquisitions`, `RecipeDigests`, `BuildRecipeOptions`,
`AcquisitionToolchains`, `Accelerators`, `MemoryPools`, `AcceleratorIds`,
`InvocationOptions`, `RunInvocations`, `RunScenarios`, `EvidenceArtifacts`; followed by
the two `OrderedSequenceProof` IDs `ExecutionLegs` and
`LifecycleIterationSamples`. It checks `AcquisitionToolchains` is one ID with exactly
two owner occurrences/two 403 rows, so 17 set IDs expand to 18 set boundaries and the
two ordered IDs make exactly 20 collection boundaries.

Run both independent current-contract oracles and hard-gate exact 897 -> 403 -> 19
counts. Require byte-identical candidate bytes/keys for all 897, identical winners for
all 403 coordinates, and class-specific byte/key/winner plus every frontier/ordered
proof field across all 19 IDs. The historical count 28 is non-normative provenance and
cannot satisfy or fail any test. Pin the unconditional minimum Run at 7,054 bytes/547
nodes/depth 9. A duplicate, missing, uncalled, wrong-class/owner/order, incomplete-
candidate/frontier/certificate, oracle disagreement, or handwritten string-only row
fails completeness.

Before adding `syn`, write two separately failing actual-side collector tests. The
contract collector starts at `nativeinfer-spike-contract/src/lib.rs`, follows its
explicit private module graph, and resolves every crate-root `pub use`. The core
collector starts at `nativeinfer-core/src/lib.rs`, follows only the exposed `portable`
module graph, and resolves the exact `nativeinfer_core::portable::<Item>` surface
without treating unrelated core APIs as evidence items. Each collects every reachable
public type, enum variant, public record field, free function, inherent method, explicit
trait impl, and manifest-listed derive trait. Typed descriptors retain declaration
path/order, visibility, generics/lifetimes/where clauses, receiver, argument and return
types, variant payload/field order, trait path, and associated item shape—not names
alone. Any public AST item kind without a manifest descriptor is unexpected. Compare
each actual set bidirectionally with its own typed `PublicSurfaceItem` allowlist and its
own extracted tracked-spec section: missing and extra items fail all four directions
for both roots. Reject public glob/module/alternate re-exports,
`include!`, item-position macro invocations, public API hidden behind `cfg`, and every
macro-generated public item or impl. Only the exact manifest-listed `#[derive(...)]`
traits may be macro-derived, and those attributes enter the same allowlist. No
production macro may generate a public type, variant, field, function, method,
re-export, or trait impl.

Before either collector can compare a spec-side value, add one executable total
extractor in `spec_manifest_contract.rs`. It binds the tracked design directly and
only through this expression (never a copied string or generated mirror):

```rust
const PHASE2_SPEC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/superpowers/specs/2026-08-10-nativeinfer-phase2-asr-evidence-design.md"
));
```

The extractor accepts exactly two unique, ordered root ranges: `## Crate and
Dependency Boundary` through (but not including) `## Security and Trust Boundary`, and
`## Public API and Opaque Typestate` through (but not including) `## Typed Domain
Contract`. Within the first range it recognizes the sole
`nativeinfer_core::portable` declaration anchor, its sole `rust` fence, and the exact
trait/privacy paragraph. Its fixed count vector is five public nominal/error types,
two enum variants, six inherent methods, fourteen derive-trait descriptors, three
explicit `PortablePathError` trait implementations, zero public fields, and one exact
crate/module exposure path: 31 public-surface descriptors total. Within the second
range it recognizes only the primitive fence; the exact `### Normative public Rust
construction manifest` range; its three ordered tables; the seven-derived-type
paragraph; the run-ancestor, getter, validation, and storage `rust` fences; and the
remaining-public-opaque-type table—five `rust` fences and four Markdown tables total.
Pin these source counts exactly:

- primitive source: fifteen referenced public types, three error variants,
  twenty-nine inherent methods, five derive-trait descriptors, and two explicit error
  trait implementations;
- construction tables: 27 enum rows/116 variants/27 `as_str` methods/162 derive-trait
  descriptors, 34 record rows/177 public fields, and 21 sum rows/56 variants;
- derived/run cross-check: seven constructor-private derived public type names, then
  eight exact ancestor types, three `AcquisitionDraft` variants, 44 struct fields, and
  19 variant payload fields; these repeat and must exactly reconcile with—not add to—
  the construction-table descriptors;
- inspection/API fences: 39 document/error getters; 22 validation/export callable
  declarations plus one `ReferenceValidatedExportMember` enum declaration and its
  three variants; and four storage callable declarations plus one
  `PublishDisposition` enum declaration and its two variants; and
- opaque table: exactly 21 rows, each with one construction/reachability cell and one
  inspection cell.

Heading occurrence, order, range termination, table header/separator shape, row and
cell count, fence language/delimiters, and every descriptor count are assertions. The
parser must consume every manifest-bearing row, declaration, derive, explicit-trait
sentence, reachability cell, and public-surface prohibition in those selected ranges;
a duplicate/unknown/unparsed descriptor, extra public declaration outside the selected
fences/tables, missing/extra row or cell, mismatched repeated declaration, or anchor
drift fails. It returns typed contract and core-portable descriptor sets. The spec side
has no handwritten fallback list: the only typed spec descriptors are values parsed
from `PHASE2_SPEC`. For each root, require all four set equalities independently:
actual -> typed allowlist, typed allowlist -> actual, typed allowlist -> extracted spec,
and extracted spec -> typed allowlist.

- [ ] **Step 2: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-13-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG_DIR="$NATIVEINFER_PHASE2_TARGET/red-logs"
BASELINE_LOCK="$NATIVEINFER_PHASE2_TARGET/Cargo.lock.task-12-baseline"
mkdir -p "$RED_LOG_DIR"
RED_FAILURES=0
TASK12_SAVEPOINT="$(git rev-parse HEAD)"
TASK12_STATUS=$?
test "$TASK12_STATUS" -eq 0 || RED_FAILURES=$((RED_FAILURES + 1))
git show HEAD:Cargo.lock >"$BASELINE_LOCK"
BASELINE_STATUS=$?
test "$BASELINE_STATUS" -eq 0 || RED_FAILURES=$((RED_FAILURES + 1))
if test "$BASELINE_STATUS" -eq 0; then
  cmp -s Cargo.lock "$BASELINE_LOCK" || RED_FAILURES=$((RED_FAILURES + 1))
  BASELINE_LOCK_SHA256="$(shasum -a 256 "$BASELINE_LOCK" | awk '{print $1}')"
  printf 'task13_lock_baseline_commit=%s\n' "$TASK12_SAVEPOINT" \
    | tee "$RED_LOG_DIR/lock-baseline.log"
  printf 'task13_lock_baseline_sha256=%s\n' "$BASELINE_LOCK_SHA256" \
    | tee -a "$RED_LOG_DIR/lock-baseline.log"
fi
assert_red() {
  RED_NAME="$1"
  RED_DIAGNOSTIC="$2"
  shift 2
  "$@" >"$RED_LOG_DIR/$RED_NAME.log" 2>&1
  RED_STATUS=$?
  test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
  rg -F -q "$RED_DIAGNOSTIC" "$RED_LOG_DIR/$RED_NAME.log" || RED_FAILURES=$((RED_FAILURES + 1))
}
assert_red typed-catalog 'conformance catalog incomplete:' cargo test -p nativeinfer-spike-contract conformance_tests::catalog --lib --locked
assert_red contract-production-surface 'cannot find function `collect_contract_public_surface`' cargo test -p nativeinfer-spike-contract --test api_surface_contract contract_production_surface_allowlist --locked
assert_red core-portable-production-surface 'cannot find function `collect_core_portable_public_surface`' cargo test -p nativeinfer-spike-contract --test api_surface_contract core_portable_production_surface_allowlist --locked
assert_red tracked-spec-total-extractor 'cannot find function `extract_tracked_spec_manifest`' cargo test -p nativeinfer-spike-contract --test spec_manifest_contract total_spec_manifest_extraction --locked
assert_red syn-dependency-boundary 'cannot find function `audit_syn_dependency_boundary`' cargo test -p nativeinfer-spike-contract --test dependency_contract syn_is_dev_only --locked
git diff --quiet -- Cargo.toml crates/nativeinfer-spike-contract/Cargo.toml || RED_FAILURES=$((RED_FAILURES + 1))
test "$RED_FAILURES" -eq 0
```

Expected: FAIL with a deterministic list of uncovered registry rows, schema sets,
variants, or typestate edges, and independently on both absent production-source root
collectors, the absent total tracked-spec extractor, and the absent direct-dependency
auditor. A hand-written/string-only statement that coverage is complete is not
accepted as RED or GREEN evidence. All five focused failures must hit their dedicated
diagnostic. The RED report also records the Task 12 savepoint commit, its byte-exact
lock, and its SHA before either manifest changes. Any manifest/lock drift from that baseline before
all five diagnostics are recorded invalidates RED and restarts Task 13 from the Task 12
savepoint.

- [ ] **Step 3: Review and add the dev-only Rust source parser**

Only after Step 2 RED, add exact workspace dependency
`syn = { version = "=2.0.119", features = ["full"] }` and exact crate
`[dev-dependencies] syn = { workspace = true }`. Record the Cargo source/checksum,
`MIT OR Apache-2.0` license, Rust 1.71 MSRV compatibility with the workspace's Rust
1.96.0, enabled features, and the absence of any direct normal/build dependency edge.
Implement `dependency_contract.rs` as a stateful parser/auditor, not a grep-only claim:
the contract manifest must contain exactly one direct `syn` edge, under the sole
top-level `[dev-dependencies]` section, and none under `[dependencies]`,
`[build-dependencies]`, or any target-specific dependency section. The metadata resolve
node for `nativeinfer-spike-contract` must likewise contain exactly one direct `syn`
edge whose only `dep_kinds` entry is `dev`; no direct `normal` or `build` kind is
allowed. This does not reject a separate transitive `syn` reached by an existing
production proc macro. The `syn` import and AST collector implementation must be
reachable only from the `api_surface_contract` integration-test target: reject any
`use syn`, `extern crate syn`, or `syn::` reference in `src/**`, `build.rs`, examples,
benches, or a production target. Parse `Cargo.lock` by `[[package]]` stanza and require
exactly one `name = "syn"` plus `version = "2.0.119"` stanza, registry source
`registry+https://github.com/rust-lang/crates.io-index`, checksum
`872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297`,
and no second same-version stanza. The registry package is already transitively locked,
but Cargo must update the local `nativeinfer-spike-contract` package stanza after the
new direct dev edge is declared. Task 13 must not run `cargo generate-lockfile` or
`cargo update` against the workspace lock because either may re-resolve unrelated
packages. Its sole unlocked mutation command is one explicit offline `cargo metadata`
invocation targeted at the contract manifest; run the delta auditor immediately after
that command and before any non-auditor build/test. Parse the Task 12 baseline and
minimally Cargo-updated lock into ordered package stanzas. The header, package order,
every registry/git package identity, source, checksum, feature-resolution dependency entry,
and every local package stanza must be byte-for-byte equal after normalizing exactly
one allowed change: the contract stanza's dependency set gains the Cargo-emitted edge
that resolves to `syn 2.0.119`. No package add/remove/version/source/checksum change or
second local delta is allowed. Record and freeze the resulting new whole-lock SHA only
after that semantic delta audit passes; every later Task 13 GREEN/reviewer dependency-
resolving Cargo command uses `--locked` against it. `dependency_contract` always
validates the current manifest, metadata, and unique registry stanza. When
`NATIVEINFER_PHASE2_BASELINE_LOCK_PATH` is present it additionally performs the exact
baseline/current delta audit; the Task 13 dependency review and both independent code
reviews must use that mode, while ordinary regression execution needs no historical
file. At this Step 3 boundary, reviewers may compile the library and execute only the
implemented `dependency_contract` target; they must not run `cargo check --tests`, an
all-target command, or a collector/extractor target that remains intentionally RED.
Step 7 owns those complete commands after Step 6 implements every target.

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-13-syn-review-target"
export NATIVEINFER_PHASE2_TARGET
METADATA="$NATIVEINFER_PHASE2_TARGET/cargo-metadata.json"
PRE_AUDIT_METADATA="$NATIVEINFER_PHASE2_TARGET/cargo-metadata.pre-audit.json"
TREE="$NATIVEINFER_PHASE2_TARGET/syn-tree.txt"
DEPENDENCY_REPORT="$NATIVEINFER_PHASE2_TARGET/syn-dependency-report.txt"
BASELINE_LOCK="$NATIVEINFER_PHASE2_TARGET/Cargo.lock.task-12-baseline"
LOCK_DIFF="$NATIVEINFER_PHASE2_TARGET/Cargo.lock.allowed.diff"
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
TASK12_SAVEPOINT="$(git rev-parse HEAD)"
git show HEAD:Cargo.lock >"$BASELINE_LOCK"
BASELINE_LOCK_SHA256="$(shasum -a 256 "$BASELINE_LOCK" | awk '{print $1}')"
awk '
  /^\[/ { section = $0 }
  /^[[:space:]]*syn[[:space:]]*=/ {
    total += 1
    if (section == "[workspace.dependencies]" &&
        $0 == "syn = { version = \"=2.0.119\", features = [\"full\"] }") {
      workspace += 1
    } else {
      forbidden += 1
    }
  }
  END { if (total != 1 || workspace != 1 || forbidden != 0) exit 1 }
' Cargo.toml
awk '
  /^\[/ { section = $0 }
  /^[[:space:]]*syn[[:space:]]*=/ {
    total += 1
    if (section == "[dev-dependencies]" && $0 == "syn = { workspace = true }") {
      dev += 1
    } else {
      forbidden += 1
    }
  }
  END { if (total != 1 || dev != 1 || forbidden != 0) exit 1 }
' crates/nativeinfer-spike-contract/Cargo.toml
if cmp -s Cargo.lock "$BASELINE_LOCK"; then
  CARGO_NET_OFFLINE=true cargo metadata \
    --manifest-path crates/nativeinfer-spike-contract/Cargo.toml \
    --format-version 1 --offline >"$PRE_AUDIT_METADATA"
fi
UPDATED_LOCK_SHA256="$(shasum -a 256 Cargo.lock | awk '{print $1}')"
test "$UPDATED_LOCK_SHA256" != "$BASELINE_LOCK_SHA256"
git diff -- Cargo.lock >"$LOCK_DIFF"
test -s "$LOCK_DIFF"
git diff --check -- Cargo.lock
cargo metadata --format-version 1 --locked >"$METADATA"
NATIVEINFER_PHASE2_BASELINE_LOCK_PATH="$BASELINE_LOCK" \
NATIVEINFER_PHASE2_METADATA_PATH="$METADATA" CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" \
  cargo test -p nativeinfer-spike-contract --test dependency_contract syn_is_dev_only --locked -- --nocapture \
  | tee "$DEPENDENCY_REPORT"
rg -F -q 'contract-direct-syn-edge=dev-only' "$DEPENDENCY_REPORT"
rg -F -q 'production-direct-syn-edge=absent' "$DEPENDENCY_REPORT"
rg -F -q 'syn-ast-reachability=integration-test-only' "$DEPENDENCY_REPORT"
rg -F -q 'syn-lock=2.0.119 registry+https://github.com/rust-lang/crates.io-index 872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297 unique' "$DEPENDENCY_REPORT"
rg -F -q 'lock-delta=nativeinfer-spike-contract adds direct-dev syn 2.0.119 only' "$DEPENDENCY_REPORT"
printf 'task13_lock_baseline_sha256=%s\n' "$BASELINE_LOCK_SHA256" \
  | tee -a "$DEPENDENCY_REPORT"
printf 'task13_lock_baseline_commit=%s\n' "$TASK12_SAVEPOINT" \
  | tee -a "$DEPENDENCY_REPORT"
printf 'task13_lock_updated_sha256=%s\n' "$UPDATED_LOCK_SHA256" \
  | tee -a "$DEPENDENCY_REPORT"
rg -q '^task13_lock_baseline_sha256=[0-9a-f]{64}$' "$DEPENDENCY_REPORT"
rg -q '^task13_lock_baseline_commit=[0-9a-f]{40,64}$' "$DEPENDENCY_REPORT"
rg -q '^task13_lock_updated_sha256=[0-9a-f]{64}$' "$DEPENDENCY_REPORT"
rg -q '"name":"syn","version":"2\.0\.119".*"license":"MIT OR Apache-2\.0".*"rust_version":"1\.71"' "$METADATA"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo check -p nativeinfer-spike-contract --lib --locked
cargo tree -p nativeinfer-spike-contract -i syn@2.0.119 --edges dev --locked >"$TREE"
rg -F -q 'syn v2.0.119' "$TREE"
test "$(shasum -a 256 Cargo.lock | awk '{print $1}')" = "$UPDATED_LOCK_SHA256"
git diff --check
```

Expected: PASS only after all five RED observations. `syn 2.0.119` is the contract
crate's unique direct dev edge, the normal/build direct graph and production source
graph cannot reach the AST test code, and `cargo check --lib` passes. Cargo changes the
whole-lock hash, but the executable baseline/current audit accepts only the contract
local stanza's new direct-dev edge resolving to the byte-identical pre-existing
registry `syn 2.0.119` stanza; every other ordered package/resolution entry is
unchanged. Existing unrelated proc-macro transitive edges do not invalidate this
direct-edge proof. The report records exact edge kind, test-only reachability, version,
feature, source, checksum, license, MSRV, baseline hash, frozen updated hash, and the
one allowed lock delta. A manifest-section, resolve-kind, source-reachability,
version/feature/license/MSRV/source/checksum/lock difference returns to dependency
review rather than selecting another parser or writing a textual grep substitute.

- [ ] **Step 4: Add synthetic canonical fixtures without content claims**

Use invented IDs and fixed test digests only. The fixture README states that files are
parser/conformance inputs, have no corresponding audio/model/runtime bytes, are not
spike evidence, and cannot establish rights, quality, support, or export approval.
Canonical files contain no raw/transcript/location/credential field. Prefer in-test
mutators for every negative; Task 13 creates no additional fixture file. If a missing
witness requires production behavior to change, stop and return it to the owning
earlier task's focused RED/review loop rather than widening Task 13.

- [ ] **Step 5: Add deterministic property families**

Without a new property-test dependency, enumerate seeded boundary/permutation families
for:

- primitive accepted bytes and single-byte invalid mutations;
- context-free primitive-invalid wire triples paired only with their direct
  `PrimitiveBuildError` predicate mapping, plus constructor-successful field-specific
  wire/Draft exact-triple pairs;
- portable identity equality versus exact `OpaqueId` equality;
- canonical write -> strict parse -> write byte/hash stability;
- every set permutation, duplicate, case alias, and storage-key strict-prefix pair;
- `OrdinaryErrorKey`, S11 phase key, and S14 operation-order permutation invariance;
- every isolated numeric/cardinality rule admits exactly `MAX` at that local rule and
  rejects the first value strictly greater than `MAX`; a later global resource envelope
  remains independent. Iterator item 4096/4097 and candidate-source
  `MAX`/`MAX + 1` make that boundary explicit. Separately pin raw-root S0 exact/max+1
  with legal JSON plus trailing whitespace; root canonical private-limit
  `actual_len`/`actual_len - 1`; and the exact 403-row resource catalog. For its 401
  schema-max rows, independently generate every eligible complete schema-legal root/
  path/closed-sum variant and minimize recursively by `(canonical_len,
  canonical_bytes, declaration_rank)`. Cover recursively minimized plain children;
  ordered repeat-min elements and every target position; and set per-logical-key
  conditional minima, portable-fold raw-ASCII-earliest/exact-opaque classes, forced-
  target-first `K = N - 1` plus unforced `K = N`, mandatory-below-cutoff/equal-length
  pools, complete subset serialization in writer order, direct total-length/complete-
  bytes/declaration-class-vector comparison, and constructive finite lower bounds.
  Prohibit every element-
  projection selector. Execute both independent oracles over exactly 897 candidates,
  403 literal winners, and the exact ordered 17-set+2-ordered proof manifest; compare
  all class-specific bytes/keys/winners and every proof field. Assert the 18+2=20
  boundary expansion and make the non-normative 28 count invisible to gating. Pin the
  unconditional minimum Run at 7,054 bytes/547 nodes/depth 9 and reject any unenumerated
  smaller candidate. The two other
  rows pin `invocations=4,096` at 4,700,053 bytes/254,437 nodes/depth 9 and
  `scenarios=4,096` at 3,523,312 bytes/360,907
  nodes/depth 9; wire must select S1 `RES-STREAM`, Draft preflight `RES-DRAFT`, both at
  `/$resource` with zero sort/writer/hash/output, and neither may reach or be relabeled
  S10. Pin writer positions separately at `invocations=2,106` with 2,419,323
  bytes/131,057 nodes versus 2,107 with 2,420,469/131,119, and `scenarios=1,484` with
  1,279,604/131,051 versus 1,485 with 1,280,463/131,139; all have depth 9. Apply only
  `actual_len`/`actual_len - 1` at 2,106/1,484. Require later public integration at no
  greater count to preserve the Task 4 handoff record, supply real derived/coupled
  values, independently recount the complete post-coupling root, and pass S9. For the separate
  joint-local-max Run, its six runner/model/runtime/used-conversion/two-source sets have
  1,536 mutually distinct artifact refs and its 256 internally distinct selected
  entries exactly and bijectively reuse used-conversion ref/digest/size tuples. Treat
  that as structural catalog binding only until later real derived/coupled S9
  integration; then pin the exact 8,591,274-byte/43,969-node seven-part subtotal and
  complete-root bytes `> 8,388,608`/nodes `<= 131,072`/depth `<= 32` with S10 zero
  sort/output allocation or prefix, checked overflow, and post-count reserve;
  full-envelope export private-limit/production-limit/overflow/
  reserve; commit-probe byte 65,537 and 65,537/65,538-call sequences with every
  `Interrupted` counted; recorded-artifact N/N+1; and deterministic `try_reserve`
  failure hooks;
- fixed-security current-unsafe versus safe drift versus observation I/O;
- transaction abort/Drop/FailedNoVisibility zero-residual assertions; and
- public error triples remaining independent of rejected/native input text.

Seed values and case counts are fixed in source and printed only on failure; no test
uses wall-clock randomness, sleeping, network, host identity, or a real filesystem
adapter. Keep private-key, fault-hook, and fake-adapter families in
`src/conformance_tests.rs`; `tests/property_contract.rs` exercises only public parsers,
writers, errors, and opaque transitions.

- [ ] **Step 6: Close the API/typestate surface**

Implement the typed tables from Step 1 with real function pointers only. Runtime
witnesses call the owning test helper; compile-pass pointers execute their registered
downstream target; compile-fail pointers execute their exact target and match their
case-specific diagnostic. Use `include_str!` in every `CompileFailCase` arm and compare
the typed enum exhaustively with each owner-task registration, the directory, Cargo
targets, runner table, and diagnostic table. Assert the exact Task 8 and Task 11 seven-
case owner sets before the global union. The completeness test must observe every
pointer's executed result; storing a test/fixture/diagnostic name without invocation is
an uncovered entry, and any missing case returns to its owner rather than being added
in Task 13.

Use reviewed `syn` only in `api_surface_contract` to implement two disjoint root
collectors: contract `src/lib.rs` plus its private module graph, and core `src/lib.rs`
plus only its exposed `portable` module graph. Resolve their exact crate-root/module
re-exports and build separate actual public sets of types, variants, public fields, free
functions, inherent methods, explicit trait impls, and declared derives with each exact
signature, generic, receiver, field/payload order, trait path, and associated item. Fail
rather than ignore an unrecognized public AST kind. For each root compare actual ->
typed allowlist, allowlist -> actual, allowlist -> its extracted tracked-spec manifest,
and spec manifest -> allowlist. Reject an extra or missing item in any direction,
alternate/module-only paths, aliases, glob re-exports, unexpected public modules,
`cfg`-conditional public items, `include!`, item macros, and all macro-generated public
API except the exact allowlisted derive traits. The positive downstream manifest remains
a signature/usage witness; it cannot substitute for either production-source audit.

Implement `extract_tracked_spec_manifest(PHASE2_SPEC)` with a closed heading/range,
table, and fenced-code state machine and the exact count vector from Step 1. Its tests
must exercise the frozen text and one deterministic mutation for every rejection
class: duplicate/missing/reordered heading, drifted range terminator, wrong table
header/separator/row/cell count, unknown or unconsumed declaration, extra or malformed
fence, changed descriptor count, mismatched repeated run ancestor, opaque-row drift,
and an extra public-surface declaration. Each mutation must fail at its dedicated
extractor diagnostic. No test constant, generated file, build script, or typed
allowlist may serve as a second spec-side list; both AST collectors receive their
spec-side descriptors only from the `include_str!` parser result. Assert the four
directions independently for each root and print the two section counts, all fixed row/
descriptor counts, and each comparison cardinality in the conformance report.

Run the separate locked downstream-workspace harness using only the dependency's
ordinary public library surface and no test cfg.
Its compile-pass must construct all 14 primitives at boundaries, every record/sum shape
and sum variant actually exposed by the normative public construction manifest, the
three complete root drafts, and
the exact eight-type run ancestor graph including deep source-build, subject execution
artifact, and invocation execution artifact paths; then it must promote and
canonicalize fixture, policy, and run, and type-check every registered primitive,
document, and error accessor. It must not construct any of the seven derived validated
counterparts; compile-fail witnesses pin their private fields/constructors and the pass
uses only their named Draft replacements before promotion. Its diagnostic-pinned
compile-fail companions must cover
raw strings/integers, raw/private portable-path construction, every forbidden
path/segment nominal trait, portable identity-key `Debug`/Serde/string/conversion or
extra projection, an owned identity-key return, portable-error detail leakage, validated-document
literals, all three derived-digest injections,
generic draft alias/validated-child substitution, draft Serde, mutable/owned/generic or
unregistered document projection, private error diagnostics, and draft entry into
cross-document/publication-storage/export APIs.

Add a second explicitly registered positive binary, `downstream-public-api`, sourced
from `src/public_api.rs`, as the complete public Rust symbol manifest. It type-checks
the exact signature of every constructor, accessor, parser, draft promotion, canonical
writer/hash, S11/S12/S13 function, artifact-source method, future-adapter storage
function/method, public enum variant, and opaque consumer/result type in the tracked
API, importing each evidence item only from `nativeinfer_spike_contract::<Item>`;
every closed public enum is exhaustively matched so an unregistered variant is a
compile failure. It must name both Foundation portable values at
`nativeinfer_core::portable::<Item>`, the identity-key nominal type and borrowed accessor,
the path/segment zero-explicit-trait allowlist, the identity key's exact
`Eq + PartialEq + Ord + PartialOrd + Hash` allowlist, both portable error-kind
variants and exact error trait surface; every primitive and scalar
`as_str`; every construction record/sum field and variant; every document/error getter;
`ReferenceValidatedExportMember::{PolicyFixture, Run, IndexedRun}`; and a function
body that accepts `&ValidatedExport` and invokes only `canonical_export_bytes`.
Unconstructible production capabilities and approval context are referenced only as
function parameter/result types—never forged or executed. The harness compares this
closed symbol manifest to the spec-extracted callable/type catalog and fails on a
missing or extra entry. `unregistered_public_surface.rs` pins absence of convenience
aliases, including `PortableRelativePath`, alternate builders, raw-path overloads, and
positive capability/approval constructors; it also rejects a module-only or alternate
public evidence-item path.

Register and execute through `CompileFailCase::ALL` every compile-fail source owned by
Tasks 2-12: plain-document cross-document bypass, raw map/source bypass, source-reader
reuse, index injection, both Task 9 base receipt-surface cases, Task 10 durable receipt
cases, capability conversion/construction, read-to-publish state conversion,
setup/lease handle misuse, caller sink/transaction construction, cross-slot retargeting,
provisional-byte access, and export from any nonvalidated type. Each variant must reach
its own fixture, Cargo target, nonzero status, and dedicated diagnostic. Add positive
compile cases to `api_surface_contract.rs` only for the exact public API in the tracked
spec. If an owned compile-fail witness is missing, unregistered, unexecuted, or matches
only an unrelated diagnostic, return it to that earlier task's Files, focused RED, and
full review gate; Task 13 does not silently edit production modules.

- [ ] **Step 7: Verify GREEN and the complete regression suite**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-13-green-target"
export NATIVEINFER_PHASE2_TARGET
DOWNSTREAM_MANIFEST="crates/nativeinfer-spike-contract/tests/fixtures/downstream-workspace/Cargo.toml"
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract conformance_tests --lib --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test conformance_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test property_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test spec_manifest_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test dependency_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test api_surface_contract contract_production_surface_allowlist --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test api_surface_contract core_portable_production_surface_allowlist --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test api_surface_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo check --manifest-path "$DOWNSTREAM_MANIFEST" --bin downstream-public-surface --locked --offline
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo check --manifest-path "$DOWNSTREAM_MANIFEST" --bin downstream-public-api --locked --offline
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test --workspace --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo fmt --all -- --check
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy --workspace --all-targets --locked -- -D warnings
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo build --workspace --all-targets --locked
git diff --check
```

Expected: PASS; every typed witness pointer and compile target was executed, every
compile-fail case hit only its dedicated diagnostic, and each of the contract and core
portable actual Rust surfaces passes all four actual/allowlist/extracted-spec
directions. The total extractor consumes the fixed two-section count vector without a
handwritten spec mirror, and the dependency audit records its direct-edge, unique
registry stanza, sole allowed local-package delta, and frozen updated-lock hash. The
executed resource table is exactly 403=401+2, proves the generated enclosure-selection
order with recursive complete values, ordered repeat-min/positions, and set conditional-
minimum/forced-target/frontier/full-collection rules. Both independent oracles agree on
exactly 897 candidate bytes/keys, 403 winners, and the declaration-ordered 17-set+2-
ordered proof manifest, including all class-specific proof fields and the 18+2=20
boundary expansion; 28 is absent from every gate. The table pins the exact 7,054-byte/
547-node/depth-9 minimum Run, both S1 conflict rows, and both maximum-S1-reachable
writer positions, preserves the complete Task 4 handoff, requires full-collection re-
verification plus an independent post-coupling recount, and admits only later real-
derived/coupled S9-successful roots to public writer/S10 integration. All pre-existing Foundation tests
(51 at the plan baseline) remain green,
with the new total recorded rather than predicted. The service CLI/readiness/health/
process behavior and normal dependency graph remain unchanged.

- [ ] **Step 8: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-13-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add Cargo.toml Cargo.lock crates/nativeinfer-spike-contract
git commit -m "test(evidence): complete contract conformance matrix"
```

- [ ] **Step 9: Submit the Task 13 report and obtain all reviews**

Validator executes the typed catalog and checks actual/allowlist/spec surface equality
in all four directions for both source roots against the totally
extracted tracked design, not an ignored file or copied manifest. It also executes all
403 resource witnesses; verifies the 401 schema-legal enclosure minima and exact two
S1 conflicts; checks the exact minimum-Run metric and the 2,106/2,107 plus 1,484/1,485
byte/node/depth metrics; requires both oracles' exact 897/403/19 counts and byte/key/
winner/proof-field equality, the exact 19-ID order/classes/owners and 20-boundary
expansion, and zero gating use of 28; and rejects element-projection selection,
premature S9/S10 reuse, or a copied Task 4 byte total before full-collection proof re-
verification, real derived/coupled integration, and independent recount. Rust checks function-pointer
witnesses, per-case compile runner results, exact extractor counts, explicit-source
`syn` collection, macro prohibition, deterministic generators, generated resource
selection/oracle independence, and the manifest/metadata/source/unique-lock-stanza
dev-only dependency boundary. Rust and
Validator independently re-run every dependency-resolving Cargo command with
`--locked`, compare the current lock to the Task 12 baseline with the same one-delta
auditor, and match its SHA to the frozen updated value in the report. After the Task 13
savepoint advances `HEAD`, each reviewer reconstructs the baseline with
`git show <reported-task12-savepoint>:Cargo.lock` into its own external target; it may
not use the new `HEAD:Cargo.lock` as both sides. Security checks fixture
non-disclosure, diagnostic specificity,
resource/fault properties including zero sort/writer/hash/output on both S1 conflicts,
no real adapter, and every zero-residual witness. All must PASS.

---

### Task 14: Documentation, Evidence Ledger, and Portable CI Gate

**Files:**
- Modify: `.github/workflows/ci.yml`
- Modify: `README.md`
- Modify: `docs/HANDOFF.md`
- Modify: `docs/PROJECT_CONTEXT.md`
- Modify: `docs/ROADMAP.md`
- Create: `docs/evidence/phase2-asr-contract.md`
- Create: `crates/nativeinfer-spike-contract/tests/repository_boundary.rs`

**Interfaces:**
- Consumes only Tasks 1-13 code and verification output.
- Produces a tracked, redacted implementation ledger and explicit three-OS portable
  contract jobs; no runtime/API behavior and no raw/hardware evidence.

- [ ] **Step 1: Write the repository-boundary test first**

The test checks that the service and core manifests have no dependency on the evidence
crate, no repository/worktree evidence root is introduced, all contract crates remain
`publish = false`, the tracked evidence ledger exists, and its status markers separate
local PASS, remote CI state, hardware state, production adapter state, export authority,
OpenLess integration, and whole-project/external validation.

- [ ] **Step 2: Run and record RED**

```sh
set -uo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-14-red-target"
export NATIVEINFER_PHASE2_TARGET
export CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET"
RED_LOG="$NATIVEINFER_PHASE2_TARGET/repository-boundary.log"
mkdir -p "$NATIVEINFER_PHASE2_TARGET"
cargo test -p nativeinfer-spike-contract --test repository_boundary --locked >"$RED_LOG" 2>&1
RED_STATUS=$?
RED_FAILURES=0
test "$RED_STATUS" -ne 0 || RED_FAILURES=$((RED_FAILURES + 1))
rg -F -q 'repository boundary missing: docs/evidence/phase2-asr-contract.md' "$RED_LOG" || RED_FAILURES=$((RED_FAILURES + 1))
test "$RED_FAILURES" -eq 0
```

Expected: FAIL because the ledger and required explicit status markers/CI contract do
not exist yet. Record the first missing repository-boundary fact.

- [ ] **Step 3: Extend CI without converting it into hardware evidence**

Keep the locked Ubuntu/macOS/Windows matrix and immutable checkout. Add explicit
contract conformance/property/API-surface/downstream-workspace/doctest commands plus
the workspace build/test/fmt/clippy gate. The nested downstream Cargo invocations use
per-job external target directories and offline locked dependency resolution. Do not
enable a production storage adapter, platform syscall test, backend, model download,
audio fixture, credential, secret persistence, external model call, or hardware-support
label. A green matrix means only that portable Rust contract behavior compiled and
passed on those hosted OS runners.

- [ ] **Step 4: Update project status conservatively**

- README names the private evidence contract and states no ASR/backend/service route.
- HANDOFF records exact commits, local commands/counts, review outcomes, and pending
  remote/hardware/external gates.
- PROJECT_CONTEXT distinguishes implemented metadata contract from unrun hardware
  spikes and unavailable production storage/export capabilities.
- ROADMAP marks only the contract sub-slice complete after its actual gates; Phase 2,
  ASR, OpenLess integration, cross-platform support, and release remain incomplete.
- The evidence ledger records source/spec SHA, dependency review, per-task reports,
  local OS/architecture, exact commands/results, remote job URLs only when observed,
  and every limitation. It contains no raw evidence, dynamic path, environment dump,
  credential, audio/model bytes, or false support statement.

- [ ] **Step 5: Verify GREEN with the complete local acceptance gate**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-14-green-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test repository_boundary --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test conformance_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test property_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test api_surface_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test --workspace --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo fmt --all -- --check
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy --workspace --all-targets --locked -- -D warnings
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo build --workspace --all-targets --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo metadata --locked --format-version 1 --no-deps
git diff --check
git status --short
```

Expected: all executable checks PASS and status contains only intended implementation,
test, CI, and documentation files. The executor's observed local OS/architecture is
recorded only as local evidence.

- [ ] **Step 6: Commit the atomic implementation save point**

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-task-14-savepoint-target"
export NATIVEINFER_PHASE2_TARGET
git add .github/workflows/ci.yml README.md docs/HANDOFF.md docs/PROJECT_CONTEXT.md docs/ROADMAP.md docs/evidence/phase2-asr-contract.md crates/nativeinfer-spike-contract/tests/repository_boundary.rs
git commit -m "docs(evidence): record portable contract acceptance"
```

- [ ] **Step 7: Submit the Task 14 report and obtain all reviews**

Validator checks status wording and CI command coverage. Rust checks the final public
surface/dependency graph. Security checks checkout credentials, ledger redaction,
publish/export/storage gates, and absence of raw evidence. All must PASS before Main
integrated acceptance.

---

## Integrated Acceptance Sequence

- [ ] **Integration 1: Freeze the candidate**

Coordinator records the exact HEAD, tracked design SHA-256, `Cargo.lock` SHA-256,
changed-file list, registry/catalog counts, and every Task 1-14 report/review. The
candidate must be a clean fresh checkout; ignored local packets and test output are not
part of acceptance.

- [ ] **Integration 2: Re-run the fresh local gate**

Use a new external target directory and run:

```sh
set -euo pipefail
NATIVEINFER_PHASE2_TARGET="${TMPDIR:-/tmp}/nativeinfer-phase2-integrated-fresh-target"
export NATIVEINFER_PHASE2_TARGET
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test --workspace --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test api_surface_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --test downstream_workspace_contract --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo test -p nativeinfer-spike-contract --doc --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo fmt --all -- --check
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo clippy --workspace --all-targets --locked -- -D warnings
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo build --workspace --all-targets --locked
CARGO_TARGET_DIR="$NATIVEINFER_PHASE2_TARGET" cargo metadata --locked --format-version 1 --no-deps
git diff --check
git status --short --branch
```

Record actual counts and results. Do not reuse a task target or claim a command that was
not run.

- [ ] **Integration 3: Independent full-diff acceptance**

Fresh Validator, Rust Reviewer, and Security Reviewer each read the tracked design,
plan, entire implementation diff, test catalogs, and evidence ledger. A FAIL invalidates
integrated acceptance, returns to a scoped Developer, and requires affected focused
tests, the full local gate, and all three full-diff reviews again. Main is the final
contract/ADR/phase-boundary authority.

- [ ] **Integration 4: Observe the three-OS portable CI matrix**

Only actual green locked Ubuntu, macOS, and Windows jobs may be recorded as portable
contract CI PASS. A local macOS result, workflow YAML inspection, or test adapter cannot
substitute. A remote failure returns through the same Developer/reviewer loop.

- [ ] **Integration 5: Preserve separate downstream evidence gates**

Even after local and three-OS contract PASS:

- the four disposable ASR backend spike families have not run;
- no real Linux/macOS publication adapter is qualified;
- Windows publication remains unsupported;
- no real hardware/device/filesystem performance, crash, power-loss, quality, latency,
  streaming, or fallback claim exists;
- no positive production publication, commit, governance approval, or export authority
  exists;
- OpenLess has no evidence-crate dependency and no integration has been performed; and
- Phase 2 and whole-project acceptance remain incomplete.

The future hardware spikes may consume the validated contract through their own
runner-facing integration, but their observations and acceptance reports remain a
separate workstream. This contract sub-slice alone does not authorize the required
DeepSeek/external-model validation; that occurs only after complete internal
whole-project acceptance and separate authority/credential gates.

## Plan Self-Review

- **Authority:** every implementation clause points to the tracked sibling spec; no
  task reads or requires `.superpowers/`.
- **Entry safety:** same-owner `IDENTITY-CONFLICT` child rank `0` and zero-residual
  abort are implementation blockers, not deferred review notes.
- **Vertical slices:** Tasks 1-14 each introduce one coherent dependency/typestate
  layer with focused RED, minimal GREEN, verification, atomic save point, report, and
  three independent reviews.
- **API consistency:** public functions follow the design's parser -> local document ->
  cross-document bundle -> index/source binding -> publication/durable read ->
  committed content/export typestate chain. Plain inputs cannot skip a stage.
- **Resource consistency:** caller bytes, typed drafts, iterators, allocations,
  external-source reads, temp recovery, root gates, joins, and exports all have an
  explicit bounded test owner.
- **Ordering consistency:** S0-S10 use one `OrdinaryErrorKey`; S11 uses its phase-first
  key; S14 uses operational state order. Pointer text and hostile values never become
  hidden sorting keys.
- **Storage honesty:** S14 is an abstract tested protocol only. Production positive
  publication/commit constructors and every production filesystem adapter remain
  absent; Windows publish is fail-closed unsupported.
- **Privacy/export honesty:** conformance fixtures are synthetic metadata; no audio,
  transcript, raw evidence, credential, location, or positive approval is introduced.
- **Product boundary:** `nativeinfer-service`, CLI, health/readiness, OpenLess, and ASR
  endpoints do not change or depend on the private crate.
- **Evidence honesty:** local portable tests, hosted three-OS CI, real platform storage,
  real ASR hardware, and whole-project external validation are five separate gates.

## Principal Implementation Risks

| Risk | Required control |
|---|---|
| Condensed implementation invents an error/pointer order | Generated 75-row catalog, exact triples, single-key static checks, independent Validator. |
| Parser allocates before proving bounds | Streaming preflight, duplicate-preserving AST, `try_reserve` fault injection, Security review. |
| Core/evidence portable rules drift | One extracted core implementation plus four-surface parity corpus and Foundation regression. |
| Opaque states become forgeable through convenience APIs | Private fields, no `Deserialize`, consuming types, compile-fail docs, API-surface review. |
| Read qualification accidentally inherits publish primitives | Exhaustive dual-profile matrices and zero-call operation spies. |
| Abstract storage tests are mistaken for platform support | No production adapter/constructor, explicit documentation and separate hardware gates. |
| Abort hides but retains data | Zero-residual-only activation gate; unsupported capability on any uncertain path. |
| Test fixtures become de facto evidence | Synthetic metadata-only directory, explicit README, no matching content, export remains negative. |
| Large change becomes unreviewable | Fourteen atomic dependency-ordered tasks, fresh Developer per failed gate, full-diff integration review. |

## Execution Assignment

Main owns the tracked design, ADR interpretations, hard-gate changes, phase boundaries,
and final integrated decision. Coordinator assigns a fresh Developer for each task and
independent Validator, Rust Reviewer, and Security Reviewer roles; role/model selection
uses the best currently available runtime-approved model and never weakens independence.
No agent may self-approve its implementation. Any spec ambiguity or new platform fact
returns to Main before code is changed.
