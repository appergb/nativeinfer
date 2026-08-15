# NativeInfer Phase 2 ASR Evidence Design

## Outcome

Create one implementation-ready, threshold-free evidence contract for the four Phase 2
Qwen3-ASR spike families. The contract combines typed Rust validation with strict,
versioned canonical JSON so that fixture, policy, run, index, artifact, provenance,
measurement, comparison, rights, privacy, and storage facts can be retained and reviewed
without becoming a support verdict.

The implementation target is a new internal crate, `nativeinfer-spike-contract`, with
`publish = false`. It records what a spike attempted and observed. It does not implement
ASR, select a backend, set a quality or performance threshold, certify hardware, or
change any service or OpenLess contract.

This document is the complete Phase 2 design authority. Its implementation must not
depend on an ignored planning file, an agent transcript, or an audit-resolution log.

## Decision and Activation Status

The selected design is typed Rust plus canonical JSON:

- Rust types and opaque typestates make invalid call sequences unrepresentable.
- A strict schema-v1 byte grammar makes retained evidence independently hashable and
  reviewable.
- One closed invariant registry owns every public error code, summary, pointer, and
  deterministic first-error decision.
- Storage is a future adapter boundary. The contract crate itself performs no
  filesystem I/O.

Two future surfaces are deliberately blocked even after the metadata contract is
implemented:

1. `IDENTITY-CONFLICT` candidates that share one public outer owner always use
   `owning_cell_literal_child_rank = 0`. They are intentionally collapsed rather than
   ordered by an unregistered nested field. The owner role and canonical owner index
   remain part of `canonical_owner_coordinate`; immutable-key bytes and pointer text
   never participate.
2. Production construction of `ArtifactCommitCapability` is forbidden until an
   adapter proves that every abort, early drop, and `FailedNoVisibility` leaves zero
   staged, quarantined, committed, or externally observable residual bytes. Hiding or
   quarantining a residual does not qualify. An adapter that cannot prove zero residual
   fails the selected profile as `evidence.storage_unsupported` at `/$storage`.

Until that gate is implemented and independently accepted, Phase 2 exposes no positive
production constructor for `ArtifactCommitCapability`. Test builds may use a
crate-private deterministic harness. A bounded-quarantine design would require a new
ADR and is a future non-goal, not an alternative Phase 2 qualification path.

## Product and Phase Boundary

[ADR 0001](../../adr/0001-standalone-service-boundary.md) remains binding:

- OpenLess launches NativeInfer and owns its process/client adapter.
- NativeInfer remains a standalone local service.
- The evidence crate is not an embeddable public SDK.
- No evidence type enters readiness, health, CLI, HTTP, launcher, or UI state.
- OpenLess contains no model-format, backend, accelerator, measurement, or evidence
  verdict logic.

### Included

- versioned fixture descriptors and expected-comparison policies;
- immutable model, runtime, runner, conversion, source, artifact, rights, metadata,
  build, acquisition, environment, memory-pool, invocation, scenario, outcome,
  measurement, comparison, and evidence-artifact facts;
- raw observations for probe, validate, load, infer, stream, cancel, metrics, unload,
  invalid-media, long-audio, OOM injection, corrupt-model, crash/recovery,
  repeated-lifecycle, and CPU-fallback scenarios;
- strict parsing, canonical bytes, stable hashes, local/cross-document/index validation,
  artifact-source binding, negative-only export validation, and immutable indexing;
- future Linux/macOS publication, cross-session durable reopen, and transactional
  recorded-content contracts behind sealed capabilities;
- explicit separation between portable contract evidence and real-hardware evidence.

### Excluded

- model or audio downloads, weights, audio bytes, package installation, backend
  integration, native runtime calls, device discovery, telemetry, or a real ASR call;
- `/v1/models`, `/v1/audio/transcriptions`, a new service route, readiness/health
  changes, or an externally supported stable Rust SDK/API; the exact `pub` items below
  are workspace-internal implementation contracts, not a downstream stability promise;
- scores used as verdicts, acceptance thresholds, `pass`, `fail`, `supported`,
  `certified`, `production_ready`, or a Phase 2 verdict document;
- raw command strings, argv, environment values, logs, transcripts, prompts, notes,
  messages, URLs, absolute paths, host/user/network identifiers, serials, MAC addresses,
  credentials, or stable device fingerprints;
- support, release, redistribution, quality, latency, streaming, fallback, or
  cross-platform conclusions inferred from recorded facts.

## Crate and Dependency Boundary

The dependency direction is one-way:

```text
nativeinfer-spike-contract  --->  nativeinfer-core
nativeinfer-service         -X->  nativeinfer-spike-contract
nativeinfer-core            -X->  nativeinfer-spike-contract
OpenLess                    -X->  nativeinfer-spike-contract
```

`nativeinfer-spike-contract` reuses Foundation portable-path primitives from Rust
module `nativeinfer_core::portable` in Cargo package `nativeinfer-core`; it must not
copy or fork those rules. The additive workspace-internal core surface is exact:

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

Fields remain private. The two `as_str` methods above are the only string accessors;
they borrow the exact validated spelling and never allocate or normalize again.
`ValidatedPortablePath` owns its precomputed, non-serialized `Eq + Ord + Hash` identity
key; the key is not a second path spelling and exposes no string accessor. The three
nominal path/segment/key types
have exactly the derives shown. The path and segment implement no explicit semantic
trait; the identity key implements only `Eq + PartialEq + Ord + PartialOrd + Hash`.
None implements `Clone`, `Copy`, `Debug`, `Display`, Serde, `AsRef`, `Deref`, `From`,
`TryFrom`, or another accessor/conversion. Compiler auto traits are not an alternate
construction or inspection surface. `identity_key` borrows the precomputed key without
allocation or failure. Callers move a nominal value; a caller that needs a distinct
value parses again and handles `PortablePathError`. Construction uses
`String::try_reserve_exact` for the exact spelling and folded-key byte counts before
writing either private buffer; no push may grow beyond the accepted reservation.
`PortablePathError` contains only
the shown kind: syntax, lexical, absolute/backslash, segment, device-name, trailing-dot
or space, and other portable-path rejection maps to `InvalidPortableRef`; a failed
fallible allocation while constructing the owned path, segment, or precomputed
identity key maps to `ResourceLimit`. Its exact `Display` is `portable path is invalid`
or `portable path construction exceeds a resource limit`; its exact `Debug` is
`PortablePathError { kind: InvalidPortableRef }` or
`PortablePathError { kind: ResourceLimit }`; it implements `std::error::Error` with
`source() == None`. It stores and exposes no caller string, segment, path, native error,
allocation layout, or source.

`manifest.rs` must call this same implementation and map either kind back to the
existing `ManifestError::UnsafePath`. Existing manifest codes, redacted messages,
second-raw-duplicate handling, serialization, and acceptance behavior stay unchanged.
Cross-crate parity tests run one shared valid/invalid segment, path, allocation-fault,
and case-only-alias corpus through the core primitive, both manifest parsers, and the
evidence parser. A downstream compile fixture pins both `as_str` return types, the
borrowed identity-key return, and `PortablePathError::kind`; privacy tests assert that
`Display`, `Debug`, and `source` reveal none of the rejected input.

The evidence crate may use the workspace-resolved `serde`, `serde_json`, and
`thiserror`. It may add a pinned RustCrypto `sha2` dependency only after license review
and exact `Cargo.lock` review; the design baseline is `sha2 0.11.0` and the canonical
JSON baseline is the workspace-resolved `serde_json 1.0.151`. Changing either resolved
version requires golden-byte and golden-hash review. The crate has no backend, native
SDK, HTTP, async-runtime, service, or public-SDK dependency.

The planned layout is:

```text
crates/nativeinfer-spike-contract/
  Cargo.toml
  src/
    lib.rs
    primitive.rs
    wire.rs
    canonical.rs
    fixture.rs
    policy.rs
    run.rs
    index.rs
    validation.rs
    registry.rs
    export.rs
    storage.rs          # traits and sealed typestates only; no production adapter
  tests/
    fixtures/
    compile_fail/
    contract_*.rs
```

The exact module split may follow Rust cohesion, but public/private boundaries and
dependency direction are normative.

## Security and Trust Boundary

The design assumes caller-provided JSON, typed drafts, cross-document collections,
artifact readers, storage contents, iterator behavior, filesystem races, and adapter
errors are hostile or fallible. Trusted inputs are limited to:

- contract code and its frozen schema/registry;
- an owner-configured, already-open storage-root capability outside every repository
  and worktree;
- a platform adapter that has passed the selected sealed capability profile;
- a future governance adapter that authenticates approval records; and
- a future transactional destination that passes its activation gate.

No rejected value, native error text, raw path, root identity, entry name, source byte,
or OS handle enters a public error, log, metric, canonical document, or hash. Safe
pointers contain only schema-owned literals, canonical decimal indices, and the closed
sentinels defined below.

The contract distinguishes:

- caller input validation from stored-object validation;
- local semantic validation from cross-document validation;
- metadata export from content export;
- publication capability from read capability;
- portable CI from hardware/platform evidence; and
- contract-issued source-root operations from ambient atime/audit behavior.

## Shared Validated Primitives

All newtypes have private fields and contract-owned constructors. Exact schema-v1
rules are:

| Type | Contract |
|---|---|
| `JsonSafeU64` | integer `0..=9_007_199_254_740_991`; no float or exponent |
| `UnixMillis` | `JsonSafeU64`, interpreted as Unix milliseconds |
| `Sha256Digest` | exactly 64 lowercase ASCII hexadecimal characters |
| `ImmutableRevision` | exactly 40 or 64 lowercase ASCII hexadecimal characters |
| `SafeToken` | 1–96 ASCII bytes; alphanumeric ends; interior `[A-Za-z0-9._+-]`; no whitespace or slash |
| `OpaqueId` | `SafeToken` semantic wrapper; byte-exact and case-sensitive; never a path |
| `SafeReferenceId` | 1–128 ASCII bytes; alphanumeric ends; alphabet `[A-Za-z0-9._+-]` |
| `PortablePathSegmentId` | 1–96 bytes; Foundation segment plus lowercase `[a-z0-9._-]`; alphanumeric ends |
| `PortableRelativeRef` | Foundation portable relative path; never absolute; non-wire identity key |
| `EvidenceArtifactStorageKey` | context-free construction first validates as `PortableRelativeRef`; 1–240 ASCII bytes and at most 16 segments; the first segment's shared ASCII-folded `PortablePathIdentityKey` is not `runs`, `index`, `tmp`, `locks`, or `artifacts`. Because construction has no containing run, the additional first-segment-versus-containing-`run_id` identity check belongs only to `PATH-PORTABLE` during run parse/draft validation |
| `LanguageTag` | 1–35 lowercase alphanumeric subtags separated by single hyphens |
| `AttemptNumber` | integer `1..=4_294_967_295` |
| `ExitCode` | signed 32-bit integer |
| `SignalNumber` | integer `1..=65_535` |

Only an element key type that exposes `PortablePathIdentityKey` uses ASCII case-folded
identity. `OpaqueId` sets, including subject, invocation, accelerator, memory-pool, and
pool-accelerator IDs, compare exact validated UTF-8 bytes and remain case-sensitive.

## Fixed Resource Envelope

All checks use checked arithmetic and fallible allocation. A parser performs streaming
preflight before retaining an AST; it preserves duplicate keys and number-token form.
A typed-draft path applies the equivalent limits before materialization. An iterator's
size hint is never trusted.

### Document and structural limits

| Resource | Maximum |
|---|---:|
| raw fixture JSON input bytes (`MAX_FIXTURE_DOCUMENT_RAW_BYTES`) | 1,048,576 |
| raw policy JSON input bytes (`MAX_POLICY_DOCUMENT_RAW_BYTES`) | 1,048,576 |
| raw run JSON input bytes (`MAX_RUN_DOCUMENT_RAW_BYTES`) | 8,388,608 |
| raw index JSON input bytes (`MAX_INDEX_DOCUMENT_RAW_BYTES`) | 65,536 |
| validated-export canonical envelope bytes (`MAX_VALIDATED_EXPORT_CANONICAL_BYTES`) | 1,048,576 |
| container nesting depth, counting the root container as 1 | 32 |
| total JSON nodes, including containers, object keys, and scalar values | 131,072 |
| object members | 256 |
| generic array length | 4,096 |
| encoded UTF-8 bytes in one string token, between the opening and closing quote and before escape decoding | 4,096 |
| bytes in one number token | 32 |

### Schema and non-wire collection limits

| Collection/resource | Maximum |
|---|---:|
| fixture language tags | 64 |
| artifacts per component or source | 256 |
| selected execution artifacts | 256 |
| subjects | 64 |
| distinct component identities | 256 |
| sources per subject | 64 |
| source occurrences per run | 4,096 |
| component acquisitions | 256 |
| recipe input hashes | 256 |
| recipe options | 128 |
| toolchains per acquisition | 64 |
| invocation options | 64 |
| accelerators | 32 |
| memory pools | 64 |
| accelerator IDs per pool | 32 |
| invocations | 4,096 |
| scenarios | 4,096 |
| execution legs per scenario | 2 |
| execution legs per run | 4,096 |
| lifecycle samples and iteration count | 4,096 |
| evidence artifacts | 4,096 |
| bound byte sources | 4,096 |
| actual or declared bytes per artifact | 67,108,864 |
| checked aggregate declared/actual artifact bytes per run | 268,435,456 |
| non-structural direct `tmp/v1` entries | 4,096 |
| live plus poisoned root identities | 64 |
| observed comparison values per run | 4,096 |
| fixture documents per cross-document call | 4,096 |
| policy documents per cross-document call | 4,096 |
| retained fixture-policy pairs per bundle | 4,096 |
| members per export set | 4,096 |
| entries in each approval-context set | 4,096 |

The four `*_RAW_BYTES` constants are S0 input limits, not canonical-writer limits. They
count every supplied byte, including BOM bytes and otherwise legal trailing JSON
whitespace, before UTF-8 decoding, tokenization, parsing, AST retention, or any other
document allocation. For each root parser, a smallest legal canonical document padded
only with trailing JSON whitespace to exactly its raw maximum passes S0 and proceeds to
the later stages (where S10 rejects that whitespace as noncanonical); the same input
with one additional whitespace byte returns `RES-DOCUMENT` before parsing. This is the
only meaning of “accepted at the raw maximum.”

Schema cardinality is checked before reserve/push; every contract-owned allocation uses
`try_reserve`. Before sorting, canonical serialization, hashing, or output allocation,
every typed draft and every canonical root writer uses a checked, non-allocating exact-
size counter that includes every fixed key, delimiter, and encoded value byte. The four
root writers independently compare that count with a production canonical-output
ceiling numerically equal to the matching root's raw ceiling; this S10 check does not
reuse S0 state or require a naturally valid document to have exactly that size. Checked
size overflow or a count above the production writer ceiling returns `RES-CANONICAL` at
`/$resource` with zero canonical-output allocation. Only after the complete count is
accepted may the writer perform its one checked `try_reserve` and emit bytes; reserve
failure has the same row and no prefix.

A crate-private limit-injection seam exists at the exact-size counter/writer boundary;
it is not exported and cannot change production constants. For each of the four root
writers, a test using the document's actual canonical length as the injected limit must
succeed, while `actual_len - 1` must return `RES-CANONICAL` with the allocation spy still
at zero. The generated field/variant/collection boundary catalog contains exactly 403
rows. For 401 rows, the witness places only that boundary at its schema maximum in the
smallest schema-legal enclosing root, and independent byte/node/depth oracles prove
that the complete root remains inside every production envelope before the non-
allocating counter proves its exact canonical length and registered boundary behavior.
No such witness combines unrelated local maxima or asserts that their Cartesian product
fits the root's production ceiling.

For this boundary catalog, “schema-legal” means that every non-target field, variant,
and collection has the closed schema shape, exact type, and legal cardinality, and that
every earlier global resource envelope needed to reach the target passes. It does not
mean that S9 derived digests or semantic/category/coupling relations have been supplied;
the later S9 integration witnesses must construct those real derived and coupled values
before reusing a schema-legal root through the public S9/S10 path. Enclosure minimality
is determined only by the closed schema and earlier resource envelope, never by an S9
coupling such as a `FailureObservation` category relation.

“Smallest schema-legal enclosing root” is the strict mathematical minimum under one
recursive complete-canonical ordering. For any complete schema value `v`, define
`CanonicalMinimumKey(v)` as `(canonical_len(v), canonical_bytes(v), declaration_rank(v))`.
Lengths compare numerically; complete canonical byte strings compare unsigned-byte
lexicographically; `declaration_rank` is the vector consisting of root rank (`fixture`,
`expected_policy`, `run`, `index_entry`) followed by the depth-first field and closed-
variant ranks in Canonical JSON and Complete Wire Order. The declaration vector is used
only after equal length and equal complete bytes. Every comparison is over the complete
candidate value, never only the target payload, a pointer spelling, or an S9-convenient
projection.

For the target boundary row, enumerate every document root and every closed-variant
declaration path that can contain that role/variant. Plain structures retain fixed field
order and recursively minimize every non-target child. Every closed-sum variant is
enumerated, including every variant/path capable of containing the target. An ordered
collection at cardinality `N` repeats the recursively minimum complete element in every
non-target position; if the target is inside an element, every eligible target position
is enumerated and the complete ordered value selects the minimum key.

For a set at cardinality `N`, enumerate every normative logical-key class and recursively
construct that class's conditional-minimum complete element. A portable-fold identity
class uses the raw-ASCII-byte-earliest valid spelling in that class; an `OpaqueId` class
is exact validated UTF-8 bytes, so case-distinct spellings remain distinct classes. If
the target is inside one set element, enumerate every eligible target class branch,
fix that branch's conditional target element first, exclude its class from the remaining
class universe, and select `N - 1` other classes. A branch without a forced target selects
`N` classes. `N = 1` with a forced target has an empty remaining-class selection.

Element length is used only to establish the additive minimum-length frontier. For the
required remaining count `K`, let the cutoff be the least conditional-minimum element
length for which at least `K` eligible classes have length at most that cutoff. Every
class shorter than the cutoff is mandatory; every class at the cutoff belongs to the
equal-length cutoff pool; every longer class is excluded by the strict total-length
lower bound. Candidate subsets contain every mandatory class and exactly enough classes
from the cutoff pool to reach `K`, plus the already fixed target when present. When
`K = 0`, the cutoff, mandatory set, and cutoff pool are all empty.

For each candidate subset, order its complete elements only by the normative writer
comparator, serialize the complete collection including brackets and commas, and compare
the specialization
`CanonicalMinimumKey(collection) = (total_canonical_len,
complete_canonical_collection_bytes, declaration_and_class_vector)`. Complete unsigned
collection bytes decide before the final vector. That vector consists only of the
already registered enclosing declaration ranks, selected logical-key classes in their
normative class order, and conditional-representative declaration ranks; it never uses
caller iteration order, pointer text, or rejected values. The selected subset is the one
with the least complete collection key. No per-element key/comparator/byte tuple, sorted
prefix of elements, or other element projection may choose among equal-length subsets;
the normative writer comparator orders a candidate for serialization but does not select
the candidate.

The bounded primitive grammars make this search finite, but a test oracle must also make
that finiteness constructive. It emits the mandatory-below-cutoff classes, a complete
finite representation of the equal-length cutoff pool, and a lower-bound certificate
for every omitted grammar partition. An optimizer may avoid materializing every subset
only when its branch-and-bound certificate proves the best possible fully serialized
collection key of each omitted branch is no smaller than the selected key. Sampling key
classes, stopping after `K` short-looking elements, or proving only an element-level
bound is invalid. Unrelated collections use their minimum legal cardinality.

The generated collection-proof manifest has the following exact, declaration-ordered
`CollectionProofId` universe. The first 17 IDs are `SetFrontierProof` records. Every
such record contains its ID; every owner occurrence and closed-variant path listed
below; maximum cardinality `N`; the unforced `K = N` branch; every applicable forced-
target branch with the target class fixed before `K = N - 1`; the logical-key identity
and comparator; mandatory-below-cutoff classes; the complete equal-length pool; selected
subset; normative writer order; complete collection bytes and key; and the constructive
frontier/lower-bound certificate. A set whose minimum cardinality is zero also contains
an explicit `N = 0, K = 0` control. The exact records are:

- `LanguageTags`: `FixtureDocument.input_identity.language_tags`; exact ASCII language-
  tag identity and ASCII-byte writer order; `1..=64`.
- `ComponentArtifacts`: `RunDocument.runner.artifacts`, and each subject's
  `model.artifacts`, `runtime.artifacts`, and `conversion.used.component.artifacts`;
  `PortablePathIdentityKey(artifact_ref)` identity and original validated
  `artifact_ref` writer order; `1..=256`.
- `SourceArtifacts`: each subject source's `artifacts`, and each acquisition
  `source_build.source.artifacts`, `prebuilt.source.artifacts`, and
  `generated_conversion.source.artifacts`; `PortablePathIdentityKey(artifact_ref)`
  identity and original validated `artifact_ref` writer order; `1..=256`.
- `SelectedExecutionArtifacts`: each subject and invocation execution artifact's
  `selected_artifacts`; `PortablePathIdentityKey(artifact_ref)` identity and original
  validated `artifact_ref` writer order; `1..=256`.
- `SubjectSources`: each subject's `sources`; exact `(source_id, identity.kind,
  identity payload, artifact_content_set_sha256)` key and writer comparator; `1..=64`.
- `RunSubjects`: `RunDocument.subjects`; exact case-sensitive `subject_id` key and writer
  comparator; `1..=64`.
- `RunComponentAcquisitions`: `RunDocument.component_acquisitions`; exact
  `(component_role, component_id, component_revision,
  component_artifact_content_set_sha256)` key and writer comparator; `1..=256`.
- `RecipeDigests`: each acquisition `source_build.recipe` and
  `generated_conversion.recipe` `input_artifact_content_set_sha256s`; exact digest bytes
  for identity and ASCII-byte writer order; `1..=256`.
- `BuildRecipeOptions`: each acquisition `source_build.recipe.options` and
  `generated_conversion.recipe.options`; exact `(variant rank, complete canonical
  payload)` identity and writer comparator; `0..=128`, including the zero control.
- `AcquisitionToolchains`: one proof ID with two owner occurrences,
  `source_build.toolchains` and `generated_conversion.toolchains`; those occurrences
  remain two distinct 403-row boundary coordinates. Identity and writer comparison are
  the exact `(tool_id, version_id, target_os, target_arch, revision_state)` tuple;
  `1..=64`.
- `Accelerators`: `RunDocument.environment.accelerator_inventory`'s observed-value
  `accelerators`; exact case-sensitive `accelerator_id` identity and writer comparator;
  `0..=32`, including the zero control.
- `MemoryPools`: `RunDocument.environment.memory_pools`; exact case-sensitive `pool_id`
  identity and writer comparator; `1..=64`.
- `AcceleratorIds`: each memory pool's `accelerator_ids`; exact case-sensitive
  `OpaqueId` bytes for identity and writer order; `0..=32`, including the zero control.
- `InvocationOptions`: each invocation's `invocation.options`; logical identity is the
  `thread_count` variant, exact `(feature, feature_id)`, or `operation_mode` variant as
  already frozen by `SET-UNIQUE`; writer comparison is variant rank then complete
  canonical payload; `0..=64`, including the zero control.
- `RunInvocations`: `RunDocument.invocations`; exact case-sensitive `invocation_id` key
  and writer comparator; `1..=4096`.
- `RunScenarios`: `RunDocument.scenarios`; exact `(scenario, attempt_number, complete
  canonical input bytes)` key and writer comparator; `1..=4096`.
- `EvidenceArtifacts`: `RunDocument.evidence_artifacts`;
  `PortablePathIdentityKey(storage_key)` identity and original validated `storage_key`
  writer order; `0..=4096`, including the zero control.

The final two IDs are `OrderedSequenceProof` records, never set-frontier records. Each
contains its ID and owner occurrence, maximum sequence cardinality `K`, the recursive
minimum non-target element, every target position `0..K - 1`, and the complete preserved
sequence bytes/key for every position. It has no logical-key class, cutoff, pool, subset,
or set writer comparator:

- `ExecutionLegs`: each `RunDocument.scenarios[*].execution_legs`; `K = 2`.
- `LifecycleIterationSamples`: each
  `RunDocument.scenarios[*].setup.repeated_lifecycle.iteration_samples`; `K = 4096`.

A collection-proof manifest with a missing, duplicate, extra, reordered, wrong-class,
or wrong-owner ID fails before either oracle runs. In particular, the two acquisition
toolchain occurrences do not create a twentieth proof ID, and the two ordered IDs may
not be counted as set frontiers. The 17 set proof IDs expand to 18 set boundary
coordinates because `AcquisitionToolchains` owns two variant occurrences; adding the two
ordered coordinates yields exactly the 20 collection-boundary rows in the 403-row
catalog.

Two independently implemented current-contract oracles apply these rules recursively:
one performs the finite reference comparison and the other uses the constructive
frontier/lower-bound proof. Both compare complete candidate roots by
`CanonicalMinimumKey` and must select the same complete collections and roots; they
assert that no unselected root, variant, ordered position, spelling, class, or equal-
length subset is smaller. The generated current-oracle manifest contains exactly 897
eligible complete root/path/variant candidate records, groups them under exactly 403
literal boundary coordinates, and contains the exact 19-ID `CollectionProofId` manifest
above: 17 set-frontier/forced-target records followed by two ordered-sequence records.
Both oracles must emit byte-identical
complete candidate bytes and keys for all 897 records, the same winner for each of the
403 literal coordinates, byte-identical owner/key/K/forced-target/cutoff/pool/subset/
writer-order/collection-key/certificate fields for all 17 `SetFrontierProof` records,
and byte-identical owner/K/repeat-min/target-position/sequence-bytes fields for both
`OrderedSequenceProof` records. Every published byte/node/depth metric below remains
unchanged.
The unconditioned minimum Run root is exactly 7,054 canonical bytes, 547 JSON nodes, and
root-counted depth 9.

Non-normative migration provenance only: replacing the earlier incomplete element-
projection implementation changed 28 internal path/declaration-rank selections in the
current test checkout. The superseded algorithm and that delta are not part of this
contract; a fresh clone does not reconstruct them, and no correctness, conformance,
handoff, or acceptance decision may depend on that count.

Exactly two catalog rows are local-schema-maximum/global-node-limit conflicts rather
than writer-fit witnesses. A Run otherwise minimized around `invocations` at 4,096 is
4,700,053 canonical bytes, 254,437 JSON nodes, and root-counted depth 9. A Run otherwise
minimized around `scenarios` at 4,096 is 3,523,312 canonical bytes, 360,907 JSON nodes,
and root-counted depth 9. Each is below the 8,388,608-byte Run ceiling but above the
131,072-node ceiling. The wire witness therefore returns S1 `RES-STREAM` at
`/$resource`; the typed-draft witness's S1-equivalent preflight returns registered
`RES-DRAFT` at `/$resource`. Both stop before sorting, the production canonical writer,
hashing, or output allocation. Neither row is classified as a production-writer-fit or
`RES-CANONICAL` witness, and neither may be reused by later integration as an S9-valid
or S10 witness. Canonical-writer coverage of the `invocations` and `scenarios` positions
instead uses the exact greatest independently proven S1-reachable count in a schema-
legal root: `invocations=2,106` is 2,419,323 bytes/131,057 nodes, while 2,107 is
2,420,469 bytes/131,119 nodes; `scenarios=1,484` is 1,279,604 bytes/131,051 nodes, while
1,485 is 1,280,463 bytes/131,139 nodes. All four roots have depth 9. Each writer-position
test applies only the usual `actual_len` and `actual_len - 1` injected-limit assertions;
it does not claim to exercise either local 4,096 schema maximum.

The handoff to later S9 integration records the boundary row, selected root and closed-
variant path, target coordinate/cardinality, every forced target class, the length
cutoff, mandatory classes, equal-length pool representation, selected subset, normative
writer order, complete collection key, frontier/lower-bound certificate, and Task 4 exact
byte/node/depth results. Task 5 supplies real derived digests and semantic/category/
coupling values, reruns or independently verifies the same full-collection subset proof,
and independently recounts the complete root before claiming S9 or public S10
reachability; it may not inherit an element-projection choice or present a Task 4 schema-
minimum byte total as its own post-coupling total. A public-writer integration test uses
no greater collection count than the Task 4 S1-reachable witness.

One separate joint-local-max Run witness deliberately combines four 256-element
`ComponentIdentity.artifacts` collections--the runner plus one subject's model, runtime,
and used-conversion components--that subject's two 256-element
`SourceIdentity.artifacts` collections, and the subject's 256-element
`selected_artifacts` collection. The 1,536 `ArtifactIdentity.artifact_ref` spellings
across the six component/source collections are mutually distinct valid 4,096-byte
references. The 256 `SelectedExecutionArtifact.artifact_ref` spellings are distinct
within `selected_artifacts`, but each selected item exactly reuses one used-conversion
component `(artifact_ref, sha256, size_bytes)` tuple and every such used-conversion tuple
is selected exactly once; they are not distinct from that component collection. This
satisfies the selected-execution structural binding that later S9 integration will
check, but does not claim that every other S9 derived/coupling invariant already exists
in the boundary-catalog layer. Those seven maximized substructures alone contribute at
least 8,591,274 canonical bytes and 43,969 JSON nodes before the required enclosing Run
fields are added; neither subtotal is the complete-root count. An independent generated
oracle must construct the complete schema-legal Run and prove its full canonical byte
count is greater than the literal 8,388,608-byte
Run production ceiling while its full node count remains at most 131,072 and its root-
counted depth remains at most 32. The writer must therefore return S10 `RES-CANONICAL`
at `/$resource`, with zero sort-view allocation, zero output allocation, and zero output
prefix. Tests do not manufacture whitespace or require each root to naturally reach 1
MiB or 8 MiB. Typed-draft structural/cardinality failures remain `RES-DRAFT`; only
canonical size/count/reserve failures are `RES-CANONICAL`. A stored-object overrun in a
read branch remains storage integrity, not caller-resource exhaustion.

`MAX_RECOVERY_DIRECTORY_ENTRIES` is exactly 4,096. Both recovery enumerations count
every non-`.`/`..` direct entry before grammar classification and consume at most 4,097
such entries. Entry 4,097 immediately returns resource limit at
`/$storage/$resource`, with zero validation, deletion, synchronization, allocation, or
name output. At at-most 4,096 entries, any nonmatching name is integrity at
`/@storage/tmp/v1` only after a bounded complete enumeration and still causes zero
deletion. Only an all-matching set may be collected, sorted, no-follow checked,
deleted, and synchronized. Priority is total limit, then unknown integrity, then
matching-entry safety/cleanup.

The process root registry is a fixed 64-slot arena. A poisoned root retains its slot
and exact in-process identity until restart. Lookup of that root returns unsupported
before testing new-root capacity; a distinct 65th live-or-poisoned root returns
resource limit. No unbounded poison set exists.

Artifact source reads use constant memory. Candidate publication may observe at most
the relevant maximum plus one byte; `MAX + 1` is resource limit before EOF size/digest
comparison. Transactional recorded-content verification may read declared `N + 1`, but
only the first `N` bytes enter the sink or SHA-256 preimage. The last byte is a private
EOF probe and is never staged, hashed, retained, returned, or logged.

Resource pointers are algorithmic and exhaustive. Raw document-byte, total-node,
container-depth, and root/allocation failures use `/$resource`. An object-member limit
uses the exact containing object plus `/$resource`; an array/cardinality limit uses the
exact collection field plus `/$resource`; a string/number-token limit uses the exact
declared field plus `/$resource`. Only canonical ancestor indices already established
by the bounded visitor may appear. Local declared artifact-byte limits use
`/evidence_artifacts/$resource`; S14 candidate-stream `MAX + 1` uses the owning
`/evidence_artifacts/<i>/size_bytes`; active-root and recovery-directory resources use
`/$storage/$resource`; source collector item 4,097 uses
`/artifact_byte_sources/$resource`; cross-document fixture and policy resources use
`/@fixtures/$resource` and `/@policies/$resource`. Typed drafts use the same semantic
pointer. No numeric limit or observed value is included in an error.

## Public API and Opaque Typestate

The contract crate's callable Phase 2 validation surface is exactly the functions and
methods below. The scalar and typed-draft construction surface that makes those calls
reachable from another workspace crate is also closed here; no implementation may add
an ad hoc builder, public validated-document field, raw-string escape, or alternate
constructor. Every evidence item named by this manifest is exported at the crate-root
path `nativeinfer_spike_contract::<Item>`; implementation modules are private and may
not introduce a second public path or compatibility re-export.

Primitive construction uses one redacted, stage-free error that is not an
`EvidenceError` and therefore cannot invent a registry pointer:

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

impl Sha256Digest              { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl ImmutableRevision         { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl SafeToken                 { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl OpaqueId                  { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl SafeReferenceId           { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl PortablePathSegmentId     { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl PortableRelativeRef       { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl EvidenceArtifactStorageKey { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }
impl LanguageTag               { pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError>; }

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

Each constructor applies exactly the Shared Validated Primitives rule. String-backed
values expose only the shown `as_str`; numeric values expose only the shown `get`;
`PortableRelativeRef` also exposes the shared borrowed `identity_key()`. Allocation uses
`try_reserve`; allocation failure is
`PrimitiveBuildError::ResourceLimit`. Every other non-path lexical/range failure is
`InvalidValue`; Foundation/path composition or evidence path-identity failure is
`InvalidPortableRef`. The error has no caller text, path, value, native source, or
custom message. Its fixed `Display` strings are respectively
`evidence primitive value is invalid`, `evidence portable reference is invalid`, and
`evidence primitive construction exceeds a resource limit`; it implements
`std::error::Error`. It is a construction failure before a document candidate exists;
parser and draft validation still use the closed `EvidenceError` registry.

Typed draft construction is exact:

- `FixtureDraft`, `ExpectedPolicyDraft`, and `RunDraft` are public construction structs
  whose public fields are the corresponding cataloged document fields after the fixed
  `schema_version` and `document_kind`; the validator injects those two constants.
- For construction only, exactly the records and sums in the normative Public Rust
  construction manifest below are public inputs. A record is constructed and inspected
  only by its listed public fields; a sum is constructed by and inspected through its
  listed public variants. The derived validated counterparts named private in that
  manifest have private fields and no caller constructor. No inference from the wire
  catalog may add or substitute a public Rust type.
- A draft set or ordered-array field is an owned `Vec<T>`, not a forgeable
  `SortedUnique` proof. Validation applies its exact field ceiling before allocation,
  preserves order through S9, rejects the registered duplicate identity, sorts only
  declared sets, and privately constructs the validated collection. No draft field is
  a raw string, raw JSON value, map, path string, or unconstrained integer.
- `RunDraft` uses the explicit ancestor graph below. Exactly three leaf values omit a
  derived digest: `SanitizedBuildRecipeDraft`,
  `ExecutionArtifactIdentityDraft`, and `InvocationRecordDraft`. The four additional
  `*Draft` ancestors only replace a nested child type and omit no other field.
- Construction structs/enums are inputs, not validated typestates: they implement no
  `Serialize` or `Deserialize`, cannot enter cross-document/storage/export APIs, and
  gain no canonical writer. There are no setters or alternate builders. Moving the
  complete value into one `validate_*_draft` call is the only promotion.

This path does not omit S0--S8 checks. The construction graph makes root/header,
presence, JSON kind, sum tag, and closed scalar vocabulary errors unrepresentable.
Primitive constructors enforce the same context-free S7 lexical/range predicate used
by the wire visitor. Every field-specific S7 rule that is narrower than its reusable
newtype--such as positive sizes, thread count, iteration count, digest/string subtype,
and exact literal/version constraints--is then evaluated by `validate_*_draft` in the
same generated declaration order, with the same registry owner, child rank, code,
summary, and pointer as the equivalent wire candidate. The draft path first performs
the S0/S1-equivalent bounded-size/resource preflight, then that complete S7-equivalent
field pass, then the infallible S8 private materialization boundary, S9 semantics, and
S10 canonical output. No public value can claim one of those stages passed without the
corresponding type or promotion.

The equivalence is bidirectional and normative: every canonical wire field value that
passes S7 has exactly one typed construction representation, and every value admitted
by a public primitive/enum plus its field-specific draft check serializes to a wire
token that passes S7. A draft-only acceptance, wire-only acceptance, alternate enum
literal, skipped contextual bound, or different first S7 error is a contract failure.

Closed scalar vocabulary enums and the `PrimitiveBuildError` variants are directly
constructible; they carry no open string payload beyond the newtypes named in the type
catalog. This construction graph is part of the exact public surface.

### Normative public Rust construction manifest

This manifest, not a naming convention or generated guess, is the complete public
construction surface. Every scalar enum below is
`#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]`, has exactly the written public
variants, and has exactly one inherent accessor
`pub const fn as_str(&self) -> &'static str`. Its direct Rust variant is its only
constructor. The quoted text is the accessor result and, for wire enums, the exact wire
literal. `GovernedObjectKind` and `DigestRole` are non-wire but use the same fixed text
inside approval preimages. There is no `Unknown`, integer repr, `FromStr`, open string,
or non-exhaustive variant.

| Public enum | Exact `Variant => "value"` manifest |
|---|---|
| `DocumentKind` | `Fixture => "fixture"`; `ExpectedPolicy => "expected_policy"`; `Run => "run"`; `IndexEntry => "index_entry"` |
| `FixtureKind` | `Speech => "speech"`; `Silence => "silence"`; `InvalidMedia => "invalid_media"`; `LongAudio => "long_audio"`; `CancelBoundary => "cancel_boundary"` |
| `MediaClass` | `Audio => "audio"`; `InvalidBytes => "invalid_bytes"` |
| `DurationBucket` | `NotAudio => "not_audio"`; `Under30Seconds => "under_30_seconds"`; `Between30SecondsAnd5Minutes => "between_30_seconds_and_5_minutes"`; `Over5Minutes => "over_5_minutes"`; `NotRecorded => "not_recorded"` |
| `AssertionKind` | `RecognizeSpeech => "recognize_speech"`; `RecognizeSilence => "recognize_silence"`; `RejectInvalidMedia => "reject_invalid_media"`; `HandleLongAudio => "handle_long_audio"`; `CancellationBoundary => "cancellation_boundary"` |
| `RedistributionStatus` | `Pending => "pending"`; `Approved => "approved"`; `Denied => "denied"` |
| `ComponentRole` | `Model => "model"`; `Runtime => "runtime"`; `Runner => "runner"`; `Conversion => "conversion"` |
| `ExecutionArtifactOwner` | `Model => "model"`; `Conversion => "conversion"` |
| `ArtifactTargetRole` | `Model => "model"`; `Conversion => "conversion"` |
| `ExecutionRole` | `ModelPayload => "model_payload"`; `Tokenizer => "tokenizer"`; `Configuration => "configuration"`; `Adapter => "adapter"`; `Auxiliary => "auxiliary"` |
| `OperatingSystem` | `Macos => "macos"`; `Windows => "windows"`; `Linux => "linux"` |
| `Architecture` | `Aarch64 => "aarch64"`; `X86_64 => "x86_64"` |
| `MemoryDomain` | `System => "system"`; `Unified => "unified"`; `DeviceLocal => "device_local"` |
| `AcceleratorClass` | `IntegratedGpu => "integrated_gpu"`; `NeuralProcessor => "neural_processor"`; `DiscreteGpu => "discrete_gpu"`; `Other => "other"` |
| `ScenarioKind` | `Probe => "probe"`; `Validate => "validate"`; `Load => "load"`; `Infer => "infer"`; `Stream => "stream"`; `Cancel => "cancel"`; `Metrics => "metrics"`; `Unload => "unload"`; `InvalidMedia => "invalid_media"`; `LongAudio => "long_audio"`; `OomSimulation => "oom_simulation"`; `CorruptModel => "corrupt_model"`; `CrashRecovery => "crash_recovery"`; `RepeatedLoadUnload => "repeated_load_unload"`; `CpuFallback => "cpu_fallback"` |
| `LegKind` | `Primary => "primary"`; `Fallback => "fallback"`; `Recovery => "recovery"` |
| `FailureCategory` | `InputRejected => "input_rejected"`; `ArtifactInvalid => "artifact_invalid"`; `ArtifactMissing => "artifact_missing"`; `BuildFailed => "build_failed"`; `LoadFailed => "load_failed"`; `OutOfMemory => "out_of_memory"`; `CancellationFailed => "cancellation_failed"`; `RuntimeError => "runtime_error"`; `RunnerCrash => "runner_crash"`; `Timeout => "timeout"`; `UnsupportedOperation => "unsupported_operation"`; `MeasurementFailed => "measurement_failed"` |
| `UnitKind` | `UnicodeScalar => "unicode_scalar"`; `GraphemeCluster => "grapheme_cluster"`; `Word => "word"`; `Segment => "segment"` |
| `OperationMode` | `File => "file"`; `Batch => "batch"`; `Offline => "offline"`; `SimulatedStreaming => "simulated_streaming"`; `Streaming => "streaming"` |
| `CompileMode` | `Debug => "debug"`; `Release => "release"` |
| `NotAttemptedReason` | `NotRun => "not_run"`; `NotSupportedByRunner => "not_supported_by_runner"`; `NotApplicable => "not_applicable"` |
| `UnavailableReason` | `SetupFailed => "setup_failed"`; `MeasurementFailed => "measurement_failed"`; `WithheldForPrivacy => "withheld_for_privacy"` |
| `MeasurementUnit` | `Milliseconds => "milliseconds"`; `Bytes => "bytes"`; `RuntimeMsPerAudioMs => "runtime_ms_per_audio_ms"` |
| `AccessClass` | `RepositorySafe => "repository_safe"`; `Controlled => "controlled"`; `Withheld => "withheld"` |
| `PrivacyClass` | `PublicNonSensitive => "public_non_sensitive"`; `NonPersonalControlled => "non_personal_controlled"`; `ConsentedRestricted => "consented_restricted"`; `Withheld => "withheld"` |
| `GovernedObjectKind` | `FixtureSource => "fixture_source"`; `ExpectedReference => "expected_reference"`; `Component => "component"`; `ComponentArtifact => "component_artifact"`; `Source => "source"`; `SourceArtifact => "source_artifact"` |
| `DigestRole` | `PolicyReference => "policy_reference"`; `ComparisonReference => "comparison_reference"`; `ComparisonHypothesis => "comparison_hypothesis"`; `NormalizedOutputArtifact => "normalized_output_artifact"` |

The following are the complete public construction records. Each declaration is a
public struct with exactly these public fields in this Rust declaration order. A struct
literal is its only constructor, direct field borrowing/moving is its only getter, and
there is no inherent `new`, builder, setter, flattening conversion, `Default`, or Serde
implementation. `Vec<T>` is intentionally unvalidated input; promotion applies the
field's exact ordered/set cardinality and identity rules.

| Public record | Exact public Rust fields |
|---|---|
| `FixtureDraft` | `fixture_id: PortablePathSegmentId`; `fixture_version: PortablePathSegmentId`; `fixture_kind: FixtureKind`; `input_identity: InputIdentity`; `source: FixtureSource`; `privacy_class: PrivacyClass`; `access_class: AccessClass`; `expected_policy_ref: PortableRelativeRef` |
| `ExpectedPolicyDraft` | `fixture_id: PortablePathSegmentId`; `fixture_version: PortablePathSegmentId`; `fixture_content_sha256: Sha256Digest`; `expectation: PolicyExpectation`; `access_class: AccessClass` |
| `InputIdentity` | `content_sha256: Sha256Digest`; `size_bytes: JsonSafeU64`; `media_class: MediaClass`; `duration_bucket: DurationBucket`; `language_tags: Vec<LanguageTag>` |
| `FixtureSource` | `source_id: SafeReferenceId`; `identity: SourceRevision`; `rights: RightsRecord` |
| `ReferenceSourceIdentity` | `source_id: SafeReferenceId`; `identity: SourceRevision` |
| `RightsRecord` | `license_id: SafeReferenceId`; `review_reference_id: SafeReferenceId`; `redistribution_status: RedistributionStatus`; `notice: Notice` |
| `ArtifactIdentity` | `artifact_ref: PortableRelativeRef`; `size_bytes: JsonSafeU64`; `sha256: Sha256Digest`; `metadata_access_class: AccessClass`; `rights: RightsRecord` |
| `ComponentIdentity` | `component_id: OpaqueId`; `revision: ImmutableRevision`; `artifacts: Vec<ArtifactIdentity>`; `artifact_content_set_sha256: Sha256Digest`; `own_metadata_access_class: AccessClass`; `rights: RightsRecord` |
| `SourceIdentity` | `source_id: SafeReferenceId`; `identity: SourceRevision`; `artifacts: Vec<ArtifactIdentity>`; `artifact_content_set_sha256: Sha256Digest`; `metadata_access_class: AccessClass`; `rights: RightsRecord` |
| `LogicalModelIdentity` | `component_id: OpaqueId`; `component_revision: ImmutableRevision`; `artifact_content_set_sha256: Sha256Digest` |
| `SelectedExecutionArtifact` | `artifact_ref: PortableRelativeRef`; `sha256: Sha256Digest`; `size_bytes: JsonSafeU64`; `execution_role: ExecutionRole` |
| `SanitizedBuildRecipeDraft` | `recipe_template_id: SafeReferenceId`; `recipe_template_revision: ImmutableRevision`; `input_artifact_content_set_sha256s: Vec<Sha256Digest>`; `options: Vec<BuildRecipeOption>` |
| `ExecutionArtifactIdentityDraft` | `owner: ExecutionArtifactOwner`; `execution_format_id: SafeToken`; `relevant_quantization_id: SafeToken`; `selected_artifacts: Vec<SelectedExecutionArtifact>` |
| `SubjectIdentityDraft` | `subject_id: OpaqueId`; `logical_model: LogicalModelIdentity`; `model: ComponentIdentity`; `runtime: ComponentIdentity`; `conversion: ConversionIdentity`; `execution_artifact: ExecutionArtifactIdentityDraft`; `sources: Vec<SourceIdentity>`; `implementation_id: SafeToken` |
| `ComponentAcquisitionFactsDraft` | `component_role: ComponentRole`; `component_id: OpaqueId`; `component_revision: ImmutableRevision`; `component_artifact_content_set_sha256: Sha256Digest`; `acquisition: AcquisitionDraft` |
| `SanitizedToolchainIdentity` | `tool_id: SafeToken`; `version_id: SafeToken`; `target_os: OperatingSystem`; `target_arch: Architecture`; `revision_state: ToolchainRevision` |
| `RedactedEnvironment` | `os: OperatingSystem`; `arch: Architecture`; `os_version_id: SafeToken`; `cpu_family_id: SafeToken`; `accelerator_inventory: Observation<AcceleratorInventory>`; `memory_pools: Vec<MemoryPoolRecord>` |
| `AcceleratorInventory` | `accelerators: Vec<AcceleratorRecord>` |
| `AcceleratorRecord` | `accelerator_id: OpaqueId`; `class: AcceleratorClass`; `vendor_id: SafeToken`; `family_id: SafeToken`; `driver_version_id: Observation<SafeToken>`; `runtime_version_id: Observation<SafeToken>` |
| `MemoryPoolRecord` | `pool_id: OpaqueId`; `domain: MemoryDomain`; `accelerator_ids: Vec<OpaqueId>`; `installed: Observation<ByteCount>`; `usable: Observation<ByteCount>` |
| `SanitizedInvocationDraft` | `invocation_id: OpaqueId`; `command_template_id: SafeReferenceId`; `command_template_revision: ImmutableRevision`; `runner_artifact_content_set_sha256: Sha256Digest`; `subject_id: OpaqueId`; `logical_model: LogicalModelIdentity`; `runtime_artifact_content_set_sha256: Sha256Digest`; `conversion: InvocationConversion`; `execution_artifact: ExecutionArtifactIdentityDraft`; `target: InvocationTarget`; `fixture_identity: FixtureIdentity`; `options: Vec<InvocationOption>` |
| `InvocationRecordDraft` | `invocation: SanitizedInvocationDraft` |
| `ScenarioEvidence` | `scenario: ScenarioKind`; `attempt_number: AttemptNumber`; `input: ScenarioInput`; `setup: ScenarioSetup`; `execution_legs: Vec<ExecutionLeg>` |
| `ExecutionLeg` | `leg_kind: LegKind`; `invocation_id: OpaqueId`; `outcome: Observation<ScenarioOutcome>`; `measurements: ScenarioMeasurements`; `comparison: Observation<ComparisonFacts>` |
| `ArtifactTarget` | `component_role: ArtifactTargetRole`; `component_id: OpaqueId`; `component_revision: ImmutableRevision`; `artifact_ref: PortableRelativeRef`; `artifact_sha256: Sha256Digest` |
| `LifecycleIterationSample` | `iteration_number: JsonSafeU64`; `post_load_memory: Observation<PoolMemoryBytes>`; `post_unload_memory: Observation<PoolMemoryBytes>` |
| `FailureObservation` | `category: FailureCategory`; `runner_code: SafeToken` |
| `ScenarioMeasurements` | `cold_start_duration: Observation<Milliseconds>`; `load_duration: Observation<Milliseconds>`; `input_audio_duration: Observation<Milliseconds>`; `inference_duration: Observation<Milliseconds>`; `cancellation_latency: Observation<Milliseconds>`; `unload_duration: Observation<Milliseconds>`; `peak_memory: Observation<PoolMemoryBytes>`; `steady_memory: Observation<PoolMemoryBytes>`; `real_time_factor: Observation<RealTimeFactor>` |
| `Milliseconds` | `value: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `ByteCount` | `value: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `PoolMemoryBytes` | `pool_id: OpaqueId`; `value: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `RealTimeFactor` | `numerator_runtime_ms: JsonSafeU64`; `denominator_audio_ms: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `ComparisonFacts` | `algorithm_id: SafeToken`; `algorithm_revision: ImmutableRevision`; `normalization_policy_id: SafeReferenceId`; `normalization_policy_revision: ImmutableRevision`; `unit_kind: UnitKind`; `digest_encoding: DigestEncoding`; `selected_artifact_content_set_sha256: Sha256Digest`; `reference_content_sha256: Sha256Digest`; `hypothesis_content_sha256: Sha256Digest`; `digest_export_review_id: SafeReferenceId`; `reference_unit_count: JsonSafeU64`; `hypothesis_unit_count: JsonSafeU64`; `insertion_count: JsonSafeU64`; `deletion_count: JsonSafeU64`; `substitution_count: JsonSafeU64`; `exact_match: bool` |
| `RunDraft` | `run_id: PortablePathSegmentId`; `recorded_at_unix_ms: UnixMillis`; `runner: ComponentIdentity`; `subjects: Vec<SubjectIdentityDraft>`; `component_acquisitions: Vec<ComponentAcquisitionFactsDraft>`; `environment: RedactedEnvironment`; `invocations: Vec<InvocationRecordDraft>`; `scenarios: Vec<ScenarioEvidence>`; `evidence_artifacts: Vec<EvidenceArtifact>`; `access_class: AccessClass` |

The following are the complete public construction sums. Their variants and named
payload fields are exact. A variant expression is the only constructor; exhaustive
matching is the only payload getter. They have no inherent constructor/getter,
`Default`, wildcard/unknown variant, or Serde implementation. A payload-free variant
has no hidden unit, version, or caller string. The canonical writer injects the fixed
wire tag and, for `DigestEncoding::CanonicalJsonStringArray`, the fixed integer
`encoding_version: 1`.

| Public sum | Exact public Rust variants and payloads |
|---|---|
| `Observation<T>` | `Observed(T)`; `NotAttempted(NotAttemptedReason)`; `Unavailable(UnavailableReason)` |
| `SourceRevision` | `ImmutableRevision { revision: ImmutableRevision }`; `ContentDigest { sha256: Sha256Digest }` |
| `PolicyExpectation` | `ReferenceComparison { assertion_kind: AssertionKind, reference_state: ReferenceState, normalization_policy_id: SafeReferenceId, normalization_policy_revision: ImmutableRevision, unit_kind: UnitKind, digest_encoding: DigestEncoding }`; `Structural { assertion_kind: AssertionKind }` |
| `ReferenceState` | `Available { reference_content_sha256: Sha256Digest, source: ReferenceSourceIdentity, rights: RightsRecord, privacy_class: PrivacyClass, access_class: AccessClass }`; `Withheld { controlled_reference_id: SafeReferenceId, reference_content_sha256: Sha256Digest, source: ReferenceSourceIdentity, rights: RightsRecord, privacy_class: PrivacyClass, access_class: AccessClass }` |
| `DigestEncoding` | `CanonicalJsonStringArray` |
| `Notice` | `NotRequired { review_reference_id: SafeReferenceId }`; `Pending { review_reference_id: SafeReferenceId }`; `Present { review_reference_id: SafeReferenceId, notice_sha256: Sha256Digest }` |
| `ConversionIdentity` | `NotUsed`; `Used { component: ComponentIdentity }` |
| `AcquisitionDraft` | `SourceBuild { source: SourceIdentity, recipe: SanitizedBuildRecipeDraft, toolchains: Vec<SanitizedToolchainIdentity>, build_environment: BuildEnvironment, build_outcome: Observation<BuildOutcome>, clean_build_duration: Observation<Milliseconds>, bundle_size: Observation<ByteCount>, acquired_artifact_content_set_sha256: Observation<Sha256Digest> }`; `Prebuilt { source: SourceIdentity, bundle_size: Observation<ByteCount>, acquired_artifact_content_set_sha256: Observation<Sha256Digest> }`; `GeneratedConversion { source: SourceIdentity, recipe: SanitizedBuildRecipeDraft, toolchains: Vec<SanitizedToolchainIdentity>, build_environment: BuildEnvironment, build_outcome: Observation<BuildOutcome>, clean_build_duration: Observation<Milliseconds>, bundle_size: Observation<ByteCount>, acquired_artifact_content_set_sha256: Observation<Sha256Digest> }` |
| `BuildRecipeOption` | `Feature { feature_id: SafeToken, enabled: bool }`; `Target { os: OperatingSystem, arch: Architecture }`; `Profile { profile_id: SafeToken }`; `CompileMode { mode: CompileMode }` |
| `ToolchainRevision` | `PinnedSource { revision: ImmutableRevision }`; `ReleaseOnly { review_reference_id: SafeReferenceId }` |
| `BuildEnvironment` | `SameAsRun`; `RedactedBuildHost { os: OperatingSystem, arch: Architecture, os_version_id: SafeToken, cpu_family_id: SafeToken }` |
| `BuildOutcome` | `Completed`; `Failed { failure: FailureObservation }` |
| `InvocationConversion` | `NotUsed`; `Used { artifact_content_set_sha256: Sha256Digest }` |
| `InvocationTarget` | `Cpu { memory_pool_id: OpaqueId }`; `Accelerator { accelerator_id: OpaqueId, provider_id: SafeToken, memory_pool_id: OpaqueId }` |
| `FixtureIdentity` | `None`; `Fixture { fixture_id: PortablePathSegmentId, fixture_version: PortablePathSegmentId, content_sha256: Sha256Digest, fixture_document_sha256: Sha256Digest, expected_policy_sha256: Sha256Digest }` |
| `InvocationOption` | `ThreadCount { value: JsonSafeU64 }`; `Feature { feature_id: SafeToken, enabled: bool }`; `OperationMode { mode: OperationMode }` |
| `ScenarioInput` | `None`; `Fixture { fixture_id: PortablePathSegmentId, fixture_version: PortablePathSegmentId, content_sha256: Sha256Digest, fixture_document_sha256: Sha256Digest, expected_policy_sha256: Sha256Digest }` |
| `ScenarioSetup` | `None`; `OomInjection { method_id: SafeReferenceId, method_revision: ImmutableRevision, budget: PoolMemoryBytes }`; `CorruptArtifact { target: ArtifactTarget, mutation_method_id: SafeReferenceId, mutation_method_revision: ImmutableRevision, corrupted_artifact_sha256: Sha256Digest }`; `CrashTrigger { trigger_method_id: SafeReferenceId, trigger_method_revision: ImmutableRevision }`; `RepeatedLifecycle { method_id: SafeReferenceId, method_revision: ImmutableRevision, iteration_count: JsonSafeU64, iteration_samples: Vec<LifecycleIterationSample> }` |
| `ScenarioOutcome` | `Completed`; `Cancelled`; `Failed { failure: FailureObservation }`; `Terminated { failure: FailureObservation, termination: ProcessTermination }` |
| `ProcessTermination` | `ExitCode { code: ExitCode }`; `Signal { number: SignalNumber }`; `TerminatedWithoutCode` |
| `EvidenceArtifact` | `NormalizedOutputDigest { scenario: ScenarioKind, attempt_number: AttemptNumber, leg_kind: LegKind, invocation_id: OpaqueId, fixture_id: PortablePathSegmentId, fixture_version: PortablePathSegmentId, fixture_content_sha256: Sha256Digest, fixture_document_sha256: Sha256Digest, policy_document_sha256: Sha256Digest, normalization_policy_id: SafeReferenceId, normalization_policy_revision: ImmutableRevision, unit_kind: UnitKind, digest_encoding: DigestEncoding, normalized_content_sha256: Sha256Digest, digest_review_id: SafeReferenceId, artifact_sha256: Sha256Digest, size_bytes: JsonSafeU64, storage_key: EvidenceArtifactStorageKey, access_class: AccessClass }`; `EventDigest { sha256: Sha256Digest, size_bytes: JsonSafeU64, storage_key: EvidenceArtifactStorageKey, access_class: AccessClass }`; `MeasurementDigest { sha256: Sha256Digest, size_bytes: JsonSafeU64, storage_key: EvidenceArtifactStorageKey, access_class: AccessClass }`; `BuildManifestDigest { sha256: Sha256Digest, size_bytes: JsonSafeU64, storage_key: EvidenceArtifactStorageKey, access_class: AccessClass }`; `NoticeDigest { sha256: Sha256Digest, size_bytes: JsonSafeU64, storage_key: EvidenceArtifactStorageKey, access_class: AccessClass }` |

The validated derived Rust identifiers are exactly `SanitizedBuildRecipe`,
`ExecutionArtifactIdentity`, `SubjectIdentity`, `Acquisition`,
`ComponentAcquisitionFacts`, `SanitizedInvocation`, and `InvocationRecord`. They are
publicly nameable only because validated-document accessors return them; their fields
are private, they have no public literal, constructor, mutation, Serde, or generic
conversion, and only bottom-up draft promotion constructs them. All other validated
collection proofs and cross-stage typestates remain opaque as stated below.

The exact run-draft ancestor graph is:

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

Promotion validates and canonicalizes the three omitted-digest leaves first, computes
their exact hashes, replaces each draft leaf with its private validated counterpart,
then constructs the private validated ancestors bottom-up before any run-wide S9
check. No generic parameter, alias, caller-supplied substitution, or public document
literal can represent a promoted ancestor.

Public error and validated-document inspection is read-only and exactly:

```rust
impl EvidenceError {
    pub fn code(&self) -> &'static str;
    pub fn summary(&self) -> &'static str;
    pub fn pointer(&self) -> &str;
}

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

`DocumentKind` is a public `Copy` closed enum with exactly `Fixture`,
`ExpectedPolicy`, `Run`, and `IndexEntry`; its canonical wire literals remain the four
cataloged lowercase names. No other document getter, mutable reference, owned nested
clone, generic field lookup, iterator yielding mutable values, or `Display`/Serde
document projection is public. `EvidenceError` accessors return only the selected
registry triple. Its `Display` is exactly `summary()`, its `Debug` contains only the
type name plus that triple, and `std::error::Error::source()` returns `None`; any
private diagnostic/source is not publicly accessible.

The validation and typestate APIs are:

```rust
pub fn parse_fixture(input: &[u8]) -> Result<FixtureDocument, EvidenceError>;
pub fn parse_policy(input: &[u8]) -> Result<ExpectedPolicyDocument, EvidenceError>;
pub fn parse_run(input: &[u8]) -> Result<RunDocument, EvidenceError>;
pub fn parse_index_entry(input: &[u8]) -> Result<IndexEntryDocument, EvidenceError>;

pub fn validate_fixture_draft(input: FixtureDraft)
    -> Result<FixtureDocument, EvidenceError>;
pub fn validate_policy_draft(input: ExpectedPolicyDraft)
    -> Result<ExpectedPolicyDocument, EvidenceError>;
pub fn validate_run_draft(input: RunDraft)
    -> Result<RunDocument, EvidenceError>;

pub fn validate_policy_fixture(
    policy: ExpectedPolicyDocument,
    fixture: FixtureDocument,
) -> Result<ValidatedPolicyFixture, EvidenceError>;

pub fn validate_run_references(
    run: RunDocument,
    fixtures: Vec<FixtureDocument>,
    policies: Vec<ExpectedPolicyDocument>,
) -> Result<ReferenceValidatedRunBundle, EvidenceError>;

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

pub enum ReferenceValidatedExportMember {
    PolicyFixture(ValidatedPolicyFixture),
    Run(ReferenceValidatedRunBundle),
    IndexedRun(IndexValidatedRunBundle),
}

pub fn build_reference_validated_export_set(
    input: Vec<ReferenceValidatedExportMember>,
) -> Result<ReferenceValidatedExportSet, EvidenceError>;

pub fn validate_repository_safe_export(
    input: ReferenceValidatedExportSet,
    approval_context: &ExportApprovalContext,
) -> Result<ValidatedExport, EvidenceError>;

pub fn canonical_export_bytes(value: &ValidatedExport)
    -> Result<Vec<u8>, EvidenceError>;

pub fn canonical_fixture_bytes(value: &FixtureDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn canonical_policy_bytes(value: &ExpectedPolicyDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn canonical_run_bytes(value: &RunDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn canonical_index_entry_bytes(value: &IndexEntryDocument)
    -> Result<Vec<u8>, EvidenceError>;
pub fn sha256_canonical_document(input: &[u8])
    -> Result<Sha256Digest, EvidenceError>;
```

Future storage adapters may expose only:

```rust
pub fn publish<'a>(
    capability: EvidencePublishCapability,
    publication: ValidatedRunPublication<'a>,
) -> Result<PublishDisposition, EvidenceError>;

pub enum PublishDisposition {
    Published(PublishedRunReceipt),
    AlreadyPublished(PublishedRunReceipt),
}

pub fn open_durable_published_run(
    capability: EvidenceReadCapability,
    bundle: IndexValidatedRunBundle,
) -> Result<DurablePublishedRun, EvidenceError>;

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

`PublishedRunReceipt` is an opaque, non-`Clone`, non-Serde publication receipt with no
public field or method. It proves only that this call reached one of the two disposition
states; it owns no `EvidenceReadCapability`, root handle, lease, member-selection
surface, or content-read authority. It has no conversion to `IndexValidatedRunBundle`
or `DurablePublishedRun`. Only `open_durable_published_run`, after consuming an
independently qualified `EvidenceReadCapability` and revalidating durable storage, can
construct `DurablePublishedRun` and expose `select_recorded_artifact`.

The remaining public opaque-type manifest is exact. “None in Phase 2” means the name
may occur in a signature but no reachable public constructor exists; implementations
may not compensate with a test-only or unsafe public constructor.

| Public opaque type | Sole construction/reachability | Public inspection |
|---|---|---|
| `FixtureDocument` | `parse_fixture` or `validate_fixture_draft` | only its listed root getters and canonical function |
| `ExpectedPolicyDocument` | `parse_policy` or `validate_policy_draft` | only its listed root getters and canonical function |
| `RunDocument` | `parse_run` or `validate_run_draft` | only its listed root getters and canonical function |
| `IndexEntryDocument` | `parse_index_entry` | only its listed root getters and canonical function |
| `ValidatedPolicyFixture` | `validate_policy_fixture` | no public getter; `Clone` is permitted |
| `ReferenceValidatedRunBundle` | `validate_run_references` | no public getter |
| `IndexValidatedRunBundle` | `validate_index_run` | no public getter |
| `ArtifactByteSource<'a>` | `ArtifactByteSource::from_reader` | no public getter |
| `ArtifactByteSources<'a>` | `ArtifactByteSources::try_from_iter` | no public getter |
| `ArtifactBoundRun<'a>` | `bind_artifact_byte_sources` | no public getter |
| `ValidatedRunPublication<'a>` | `prepare_publication` | no public getter |
| `ReferenceValidatedExportSet` | `build_reference_validated_export_set` | no public getter |
| `ValidatedExport` | `validate_repository_safe_export` | only `canonical_export_bytes` |
| `EvidencePublishCapability` | sealed future adapter profile; Windows production has none | no public getter |
| `EvidenceReadCapability` | sealed future adapter read profile | no public getter |
| `PublishedRunReceipt` | successful `publish` disposition only | none |
| `DurablePublishedRun` | `open_durable_published_run` only | `select_recorded_artifact` only |
| `RecordedArtifactSlot<'r>` | `DurablePublishedRun::select_recorded_artifact` only | consuming `verify_recorded_artifact` only |
| `ArtifactCommitCapability` | none in Phase 2; future sealed zero-residual profile only | none |
| `CommittedVerifiedArtifact` | successful `RecordedArtifactSlot::verify_recorded_artifact` only | none in Phase 2 |
| `ExportApprovalContext` | none in Phase 2; future authenticated governance adapter only | none |

`PublishDisposition` is the exact public closed enum shown above; it is non-`Clone`,
non-Serde, and has no inherent method. `ReferenceValidatedExportMember` is the exact three-variant public closed enum
shown in the validation API. All other storage states, markers, gate/lease handles,
sinks, approval records, export members after flattening, and canonical writer state
are private crate implementation types.

### Construction and visibility rules

- All document fields are private. Documents expose read-only accessors, no public
  struct literals, and no general builders. Only the listed draft/parser APIs construct
  them; they do not implement `Deserialize`.
- Drafts contain typed values only. `FixtureDraft` and `ExpectedPolicyDraft` mirror the
  matching document type catalog after the two injected fixed headers. `RunDraft`
  has the exact public ancestor graph above. Across that graph exactly three derived
  fields are absent: `SanitizedBuildRecipeDraft` omits only
  `canonical_recipe_sha256`; `ExecutionArtifactIdentityDraft` omits only
  `selected_artifact_content_set_sha256`; and `InvocationRecordDraft` omits only
  `sanitized_invocation_sha256`. The carrier ancestors omit nothing else, and no draft
  accepts those three fields. `validate_run_draft` first
  validates/canonicalizes child drafts, computes the three digests, constructs the
  private validated child values, and only then performs run-wide local validation.
- `ValidatedPolicyFixture` owns the exact documents, canonical bytes/hashes, and access
  join. It may implement `Clone`; cloning preserves the same owned proof and cannot
  weaken validation.
- `ReferenceValidatedRunBundle` owns the run and the exact selected policy-fixture
  joins, canonical run bytes/hash, and cross-document access join.
- `IndexValidatedRunBundle` owns the bundle and a five-field-validated index. It is
  reconstructible after restart but proves nothing about current storage until S14.
  It can enter durable read reopen and export-set construction, never `publish`.
- `ArtifactByteSource` is borrowed, exclusive, non-`Clone`, non-wire, non-Serde, and
  accepts neither path, URL, map, destination, nor serialization.
- `ArtifactByteSources` consumes at most 4,097 items, rejects item 4,097 before
  retention, and performs resource checks before duplicate checks.
- `ArtifactBoundRun` owns exact source coverage in canonical artifact-key order.
- `ValidatedRunPublication` owns that bound run and an internally derived index. It is
  non-`Clone`, non-serializable, and consuming. It can enter `publish`, never durable
  read reopen or export.
- `publish` consumes only the publication profile and returns only
  `PublishDisposition` plus its opaque `PublishedRunReceipt`; it neither requests a
  read profile nor manufactures a read-qualified handle. Receipt-to-read conversion,
  receipt member selection, and calling a read-profile primitive from a publish branch
  are compile-time impossible.
- `ReferenceValidatedExportMember` has exactly the three public tuple variants shown in
  the API manifest: `PolicyFixture(ValidatedPolicyFixture)`,
  `Run(ReferenceValidatedRunBundle)`, and
  `IndexedRun(IndexValidatedRunBundle)`. Its variants are its only constructors and
  exhaustive matching is its only accessor; it is non-Serde and there is no
  plain-document, byte, path, source, or publication variant.
- `ReferenceValidatedExportSet` and `ValidatedExport` have private representations, no
  public fields/getters/literals, and no `Serialize`/`Deserialize` implementation.
  `build_reference_validated_export_set` and
  `validate_repository_safe_export` are their only constructors. The sole external
  serializer is `canonical_export_bytes(&ValidatedExport)`; no generic serializer,
  alternate export envelope, pretty mode, stream prefix, or member-projection
  serializer is public. The four canonical-document functions remain validation/hash
  utilities and never claim export approval.
- `build_reference_validated_export_set` consumes a non-empty typed sequence, applies
  the 4,096-member ceiling, and constructs one canonical view sorted first by closed
  document-kind rank (`fixture`, `expected_policy`, `run`, `index_entry`) and then by
  the fixture `(fixture_id, fixture_version)` or run key and canonical element index.
  An index-validated bundle contributes its owned run bundle and index as one member.
  The same fixture-policy key or run key cannot occur twice, including through a run
  bundle and its index-validated form; even byte-identical repetition is
  `evidence.duplicate_identity` at `/$duplicate`. Construction recomputes and stores
  the join of every owned document and nested access class; no caller supplies it.
- The S13 `canonical_owner_coordinate` is exactly that document-kind, fixture/run-key,
  and canonical-element tuple. It precedes the registry row and owning-cell child rank
  under the ordinary S13 key. Thus simultaneous fixture and run class, rights, or
  digest defects have one result and pointer text cannot reorder them.
- Publication never accepts a plain run, parsed index, raw bytes, source map, or
  separate source collection. Durable reopen never accepts a raw source. Recorded
  content never returns a reader, buffer, callback, handle, path, or provisional bytes.
- Every storage/capability/transaction typestate has private representation, no Serde,
  no public literal, no raw-handle escape, and no caller-selected path.

`sha256_canonical_document` accepts only bytes already proven canonical by the matching
parser or produced by a canonical writer. Noncanonical input returns
`evidence.noncanonical_json`; writers return either the complete byte vector or
resource limit, never a prefix.

## Typed Domain Contract

### Fixture and policy

`FixtureDocument` contains, in declaration order:

```text
schema_version, document_kind, fixture_id, fixture_version, fixture_kind,
input_identity, source, privacy_class, access_class, expected_policy_ref
```

`FixtureKind` is `speech`, `silence`, `invalid_media`, `long_audio`, or
`cancel_boundary`. `InputIdentity` binds content digest, non-zero size, media class
(`audio` or `invalid_bytes`), duration bucket, and sorted unique language tags. The
duration vocabulary is `not_audio`, `under_30_seconds`,
`between_30_seconds_and_5_minutes`, `over_5_minutes`, and `not_recorded`.

The semantic matrix is closed:

| Fixture kind | Media | Duration | Languages |
|---|---|---|---|
| `speech` | `audio` | `under_30_seconds` or `between_30_seconds_and_5_minutes` | at least one non-`und` |
| `silence` | `audio` | `under_30_seconds` or `between_30_seconds_and_5_minutes` | exactly `und` |
| `invalid_media` | `invalid_bytes` | `not_audio` | exactly `und` |
| `long_audio` | `audio` | `over_5_minutes` | at least one non-`und` |
| `cancel_boundary` | `audio` | `under_30_seconds` or `between_30_seconds_and_5_minutes` | at least one non-`und` |

`ExpectedPolicyDocument` contains:

```text
schema_version, document_kind, fixture_id, fixture_version,
fixture_content_sha256, expectation, access_class
```

`PolicyExpectation` is either:

- `reference_comparison { assertion_kind, reference_state,
  normalization_policy_id, normalization_policy_revision, unit_kind,
  digest_encoding }`; or
- `structural { assertion_kind }`.

`ReferenceState` is `available { reference_content_sha256, source, rights,
privacy_class, access_class }` or `withheld { controlled_reference_id,
reference_content_sha256, source, rights, privacy_class, access_class }`. Reference
source, rights, privacy, and access are independent from the media fixture.

The state contract is closed. `available` requires a non-`withheld` privacy class and
access `controlled` or `repository_safe`; it normally remains `controlled` and may
claim `repository_safe` only when its own rights and authenticated digest-export review
pass. `withheld` requires privacy `consented_restricted` or `withheld` together with
access `withheld`.
`controlled_reference_id` is a `SafeReferenceId`, never a path or URL. Fixture
privacy, access, or rights never widens or approves the independent reference record.

The policy matrix is exact:

| Fixture | Expectation | Assertion |
|---|---|---|
| `speech` | `reference_comparison` | `recognize_speech` |
| `silence` | `reference_comparison` | `recognize_silence` |
| `long_audio` | `reference_comparison` | `handle_long_audio` |
| `invalid_media` | `structural` | `reject_invalid_media` |
| `cancel_boundary` | `structural` | `cancellation_boundary` |

Reference comparisons use unit `unicode_scalar`, `grapheme_cluster`, `word`, or
`segment`, and exact digest encoding
`{ kind: "canonical_json_string_array", encoding_version: 1 }`. The digest preimage is
one compact UTF-8 JSON string array: no BOM/whitespace/newline; mandatory JSON escapes
for quote, backslash, controls; lowercase `\u00xx` for remaining U+0000–U+001F; no
escaped slash; shortest UTF-8 for all other Unicode scalars; no surrogate or optional
Unicode escapes. No expected transcript, score, tolerance, or acceptance value exists.

Fixture and policy locations are derived only from validated segments:

```text
tests/fixtures/asr/<fixture-id>/<fixture-version>/fixture.json
tests/fixtures/asr/<fixture-id>/<fixture-version>/policy.json
```

### Rights and immutable identities

Every fixture/reference source, component, source, and individual artifact owns an
independent `RightsRecord`:

```text
license_id, review_reference_id,
redistribution_status: pending | approved | denied,
notice: not_required { review_reference_id }
      | pending { review_reference_id }
      | present { review_reference_id, notice_sha256 }
```

Parent approval never approves a child. `pending` grants no commit, export, or
redistribution authority.

`ComponentIdentity` contains `component_id`, `revision`, a non-empty sorted unique
artifact set, a derived content-set digest, own metadata access, and rights.
`ArtifactIdentity` contains portable ref, non-zero size, digest, metadata access, and
rights. `SourceIdentity` contains an immutable revision-or-content-digest identity,
its own artifact set/content-set digest, metadata access, and rights.

Component/source content-set SHA-256 hashes canonical sorted tuples
`[[artifact_ref,size_bytes,sha256],...]`; rights and access affect full document hashes
but not byte-content identity. Portable case aliases are rejected before hashing.

`LogicalModelIdentity` is `(component_id, component_revision,
artifact_content_set_sha256)`. `ExecutionArtifactIdentity` binds owner (`model` or
`conversion`), execution format, relevant quantization, a non-empty selected tuple set,
and a derived selected-set digest. A selected tuple is `(artifact_ref, sha256,
size_bytes, execution_role)` with role `model_payload`, `tokenizer`, `configuration`,
`adapter`, or `auxiliary`; at least one is `model_payload`. Every tuple must exactly
match one owner artifact, and the selected digest hashes the canonical tuple array.
Within one subject, `logical_model` must equal the complete model component's ID,
revision, and content-set digest. Execution owner `model` selects that model component;
owner `conversion` requires `conversion.used` and selects that exact conversion
component. Ref, digest, and size must all match the same selected owner artifact, and
one owner artifact may occur at most once.

`SubjectIdentity` contains, in order, `subject_id`, `logical_model`, complete `model`,
complete `runtime`, optional used conversion, execution-artifact identity, non-empty
sources, and `implementation_id`. Subject uniqueness is exact, case-sensitive
`subject_id` only. Different IDs, including case-distinct IDs, may own byte-identical
remaining fields; no reverse alias projection exists.

Across one run, equal immutable component `(component_id, revision)`, source
`(source_id, identity.kind, variant payload)`, and acquisition
`(component_role, component_id, component_revision,
component_artifact_content_set_sha256)` keys require byte-identical canonical facts.
The selected-execution consistency key is exactly `(owner role, owner component ID,
owner revision, owner component content-set digest, selected-artifact content-set
digest)`; equal keys require byte-identical `execution_format_id` and
`relevant_quantization_id`. The same selected-set digest under a different owner tuple
is not an alias. Unequal facts under one equal key are `IDENTITY-CONFLICT`. Exact
duplicates at one local set scope are `SET-UNIQUE`. When several conflicts map to the
same public outer owner, they all use `owning_cell_literal_child_rank = 0` by design.

### Acquisition, environment, and invocation

Every distinct runner/model/runtime/used-conversion identity has exactly one canonical
`ComponentAcquisitionFacts`. Allowed acquisition variants are:

- `source_build` for model/runtime/runner;
- `prebuilt` for model/runtime/runner/conversion; and
- `generated_conversion` only for conversion.

Source/generated variants bind a typed recipe, sorted toolchains, redacted build
environment, build outcome, observed clean duration, observed bundle size, and acquired
content digest. Recipe options are a closed allowlist (`feature`, `target`, `profile`,
`compile_mode`); toolchain revision is `pinned_source` or `release_only`; no flags,
commands, paths, or environment values exist. Build outcome is
`Observation<completed | failed { failure }>` and applicability belongs to
`PROVENANCE-ACQUISITION`; typed metric semantics belong to `MEASUREMENT`.

The acquisition predicates are exact:

- Model, runtime, and runner permit `source_build` or `prebuilt`; conversion permits
  `prebuilt` or `generated_conversion`. A used conversion has exactly one acquisition;
  `not_used` has none. Every complete acquisition key resolves to exactly one declared
  runner or subject component.
- A source/generated recipe has a non-empty sorted-unique input-digest set containing
  its acquisition source content-set digest. Generated conversion additionally names
  the exact input model and any used prior-conversion content sets. Every input digest
  resolves to that source or a declared run component. The recipe hash covers the
  first four recipe fields only.
- Source/generated acquisitions require a non-empty sorted-unique toolchain set.
  `same_as_run` means exact equality with the run's redacted OS, architecture, OS
  version, and CPU-family tuple; it is not an operator assertion.
- Observed `completed` requires observed clean-build duration, non-zero observed bundle
  bytes, and observed acquired content-set digest equal to the declared component.
  Observed `failed` requires category `build_failed`; duration, bundle, and digest may
  be independently observed, unavailable, or not attempted. A non-observed build
  outcome forbids an observed duration or acquired digest.
- `prebuilt` has no recipe, toolchains, build environment, outcome, or clean duration.
  Its bundle and acquired digest remain observations. Any observed bundle is non-zero;
  every observed acquired digest equals the declared component content-set digest.

These applicability and binding facts belong only to `PROVENANCE-ACQUISITION`.
Structurally valid duration/bundle units and numeric domains belong to `MEASUREMENT`;
S5--S7 retain missing, type/null, vocabulary, range, and lexical failures.

`RedactedEnvironment` contains only OS (`macos`, `windows`, `linux`), architecture
(`aarch64`, `x86_64`), version/family tokens, an observed accelerator inventory, and
sorted memory pools. Accelerators have run-local opaque ID, class, vendor/family, and
observed driver/runtime versions. Pools have run-local opaque ID, domain (`system`,
`unified`, `device_local`), exact accelerator members, and observed installed/usable
bytes. The schema has no dedicated UUID, serial, bus-address, host-name, or cross-run
identity field. The recorder must generate accelerator and pool IDs independently of
hardware attributes and must not interpret or reuse them across runs. Validation proves
only within-run exact uniqueness; `OpaqueId` grammar may accept a UUID-shaped
`SafeToken`, and the validator neither detects derivation/reuse nor adds a new lexical
rejection that would falsely claim non-linkability.

An observed accelerator inventory may be empty; a non-observed inventory carries no
array. A `system` pool has no accelerator IDs, a `device_local` pool has exactly one,
and a `unified` pool lists every sharing accelerator and may be empty for CPU-only
unified memory. Every listed ID resolves exactly once in an observed inventory.
`ENVIRONMENT-TOPOLOGY` owns those facts. `MEASUREMENT` alone owns vocabulary-valid
metric-unit semantics and, when both pool values are observed, `usable <= installed`.

An accelerator target requires an observed matching accelerator and a `unified` or
`device_local` selected pool containing that ID. A CPU target has no provider or
accelerator field and selects only `system` or `unified`. Every target pool resolves
exactly once. Resolution is `IDENTITY-LOCAL`; resolved membership/domain compatibility
is `ENVIRONMENT-TOPOLOGY`; measurement-payload pool equality stays `MEASUREMENT`.

`SanitizedInvocation` contains only typed, allowlisted facts:

```text
invocation_id, command_template_id, command_template_revision,
runner_artifact_content_set_sha256, subject_id, logical_model,
runtime_artifact_content_set_sha256, conversion, execution_artifact, target,
fixture_identity, options
```

Target is CPU plus memory pool, or accelerator plus accelerator/provider/pool.
Invocation options are `thread_count`, `feature`, or `operation_mode`; operation mode is
`file`, `batch`, `offline`, `simulated_streaming`, or `streaming`. Raw argv and
environment are discarded before `sanitized_invocation_sha256` is computed.

`thread_count` is exactly `1..=4_294_967_295`. Options sort by variant then canonical
payload. Their duplicate identity is not the full payload: `thread_count` and
`operation_mode` each use the variant kind as their logical key, while `feature` uses
the exact byte-sensitive `(kind, feature_id)` key. Any second occurrence of one key,
whether its payload is equal or different, is owned by `SET-UNIQUE` and reports
`evidence.duplicate_identity` at
`/invocations/<i>/invocation/options/$duplicate`; no option-key collision reaches
`IDENTITY-CONFLICT`. Target/provider and fixture identity cannot be duplicated as
options. The invocation's runner content set, subject ID,
logical model, runtime content set, conversion state/content set, and complete execution
artifact (including selected tuples and digest) must byte-exactly match the referenced
validated runner and subject. Every selected tuple has already been rebound to input
size and SHA-256 by the recorder; that fact is evidence, not backend-read attestation.
Only after these bindings, the target rules above, and the closed allowlist pass is the
canonical `SanitizedInvocation` hashed; `sanitized_invocation_sha256` is excluded from
its own preimage.

### Run, observation, scenario, measurement, and comparison

`RunDocument` contains:

```text
schema_version, document_kind, run_id, recorded_at_unix_ms, runner, subjects,
component_acquisitions, environment, invocations, scenarios, evidence_artifacts,
access_class
```

Every invocation belongs to exactly one execution leg. `EvidenceArtifact` has four
opaque variants (`event_digest`, `measurement_digest`, `build_manifest_digest`,
`notice_digest`) with digest, non-zero size, storage key, and access. The
`normalized_output_digest` variant additionally binds scenario, attempt, leg,
invocation, fixture content/document, policy document, normalization policy, unit,
encoding, normalized digest, review ID, artifact digest, size, key, and access.

Storage keys are unique by full portable identity and may not be strict segment-prefix
aliases after ASCII folding: `a` with `a/b` and `A` with `a/b` are invalid, while `a`
with `ab` is valid. This is S9 and performs zero filesystem work.

Every optional raw fact is exactly:

```text
observed { value }
not_attempted { reason: not_run | not_supported_by_runner | not_applicable }
unavailable { reason: setup_failed | measurement_failed | withheld_for_privacy }
```

There is no `Option`, `null`, or implicit default.

Scenarios are `probe`, `validate`, `load`, `infer`, `stream`, `cancel`, `metrics`,
`unload`, `invalid_media`, `long_audio`, `oom_simulation`, `corrupt_model`,
`crash_recovery`, `repeated_load_unload`, and `cpu_fallback`. Each scenario owns a
positive attempt number, `none` or exact fixture input, a closed setup variant, and one
or two ordered legs. Ordinary scenarios have one primary leg; CPU fallback has primary
then fallback; crash recovery has primary then recovery. Invocation reuse is invalid.

The input matrix is exact: `probe`, `validate`, `load`, `metrics`, `unload`,
`oom_simulation`, `corrupt_model`, and `repeated_load_unload` accept `none` only;
`infer`, `stream`, `cancel`, `invalid_media`, and `long_audio` accept `fixture` only;
`cpu_fallback` and `crash_recovery` accept `none` or `fixture`, explicitly selected by
the recorder. Cross-document fixture-kind legality is fixed: infer speech/silence;
stream speech/long-audio; cancel cancel-boundary; invalid-media invalid-media;
long-audio long-audio; fixture CPU fallback speech/silence/long-audio; fixture crash
recovery speech/long-audio. No other input or fixture-kind combination is legal.

The setup-to-scenario matrix is exhaustive and bidirectional:

- `none` is required for `probe`, `validate`, `load`, `infer`, `stream`, `cancel`,
  `metrics`, `unload`, `invalid_media`, `long_audio`, and `cpu_fallback`;
- `oom_injection` is required only for `oom_simulation`;
- `corrupt_artifact` is required only for `corrupt_model`;
- `crash_trigger` is required only for `crash_recovery`; and
- `repeated_lifecycle` is required only for `repeated_load_unload`.

No scenario accepts another setup variant. Repeated lifecycle has `1..=4_096`
samples, array cardinality equal to count, and at zero-based sample `n` requires
`iteration_number == n + 1`.

`ScenarioOutcome` is observed `completed`, `cancelled`, `failed { failure }`, or
`terminated { failure, termination }`. Failure category is one of
`input_rejected`, `artifact_invalid`, `artifact_missing`, `build_failed`, `load_failed`,
`out_of_memory`, `cancellation_failed`, `runtime_error`, `runner_crash`, `timeout`,
`unsupported_operation`, or `measurement_failed`; the scenario/leg matrix is closed.
Failure carries only category and bounded runner code. Termination is exit code,
signal, or `terminated_without_code`; no OS message is retained.

Measurement shapes are `Milliseconds`, `ByteCount`, `PoolMemoryBytes`, and
`RealTimeFactor`. The global unit vocabulary is `milliseconds`, `bytes`, and
`runtime_ms_per_audio_ms`; field-to-unit compatibility is semantic. `method_id` is an
opaque validated provenance ID only—there is no method catalog, compatibility inference,
or equality rule. Acquisition duration/bundle, memory-pool installed/usable, OOM
budget, lifecycle memory, leg durations, peak/steady memory, and RTF are all explicitly
typed. Missing/null/vocabulary/range errors remain structural; metric-unit, numeric,
sample order, domain, and selected-pool relations belong to `MEASUREMENT`.

Observed `ComparisonFacts` binds algorithm/revision, normalization/revision, unit,
encoding, selected execution set, reference/hypothesis digests, digest review, unit and
edit counts, and exact-match boolean. Checked edit identities are exact; no floating
score, rate, tolerance, or verdict exists. Comparison is observable only for a completed
fixture-backed infer/stream/long-audio primary, CPU-fallback fallback, or crash-recovery
recovery leg.

## Canonical JSON and Complete Wire Order

Schema v1 has exactly four document kinds: `fixture`, `expected_policy`, `run`, and
`index_entry`. Every root is one object with integer `schema_version: 1` and matching
`document_kind`. Maps, dynamically keyed objects, floats, exponent notation, nullable
fields, defaults, untagged unions, and same-version extensions are forbidden.

Canonical bytes are UTF-8 compact JSON with no BOM, insignificant whitespace, or
trailing newline. Object fields use the declaration order below. Ordered arrays retain
order; set arrays use their declared semantic key. All strings are already validated
ASCII tokens/enums/hex/language/path values, so the writer emits their bytes directly
between quotes and never chooses optional Unicode escapes. `Observation<T>` uses
`state` then `value` or `reason`; every other structural sum uses `kind` then its exact
variant fields.

### Document and plain-struct field order

| Type | Exact field order |
|---|---|
| `FixtureDocument` | `schema_version`, `document_kind`, `fixture_id`, `fixture_version`, `fixture_kind`, `input_identity`, `source`, `privacy_class`, `access_class`, `expected_policy_ref` |
| `ExpectedPolicyDocument` | `schema_version`, `document_kind`, `fixture_id`, `fixture_version`, `fixture_content_sha256`, `expectation`, `access_class` |
| `RunDocument` | `schema_version`, `document_kind`, `run_id`, `recorded_at_unix_ms`, `runner`, `subjects`, `component_acquisitions`, `environment`, `invocations`, `scenarios`, `evidence_artifacts`, `access_class` |
| `IndexEntryDocument` | `schema_version`, `document_kind`, `run_id`, `run_document_sha256`, `run_storage_ref`, `recorded_at_unix_ms`, `access_class` |
| `InputIdentity` | `content_sha256`, `size_bytes`, `media_class`, `duration_bucket`, `language_tags` |
| `FixtureSource` | `source_id`, `identity`, `rights` |
| `ReferenceSourceIdentity` | `source_id`, `identity` |
| `RightsRecord` | `license_id`, `review_reference_id`, `redistribution_status`, `notice` |
| `ArtifactIdentity` | `artifact_ref`, `size_bytes`, `sha256`, `metadata_access_class`, `rights` |
| `ComponentIdentity` | `component_id`, `revision`, `artifacts`, `artifact_content_set_sha256`, `own_metadata_access_class`, `rights` |
| `SourceIdentity` | `source_id`, `identity`, `artifacts`, `artifact_content_set_sha256`, `metadata_access_class`, `rights` |
| `LogicalModelIdentity` | `component_id`, `component_revision`, `artifact_content_set_sha256` |
| `ExecutionArtifactIdentity` | `owner`, `execution_format_id`, `relevant_quantization_id`, `selected_artifacts`, `selected_artifact_content_set_sha256` |
| `SelectedExecutionArtifact` | `artifact_ref`, `sha256`, `size_bytes`, `execution_role` |
| `SubjectIdentity` | `subject_id`, `logical_model`, `model`, `runtime`, `conversion`, `execution_artifact`, `sources`, `implementation_id` |
| `ComponentAcquisitionFacts` | `component_role`, `component_id`, `component_revision`, `component_artifact_content_set_sha256`, `acquisition` |
| `SanitizedBuildRecipe` | `recipe_template_id`, `recipe_template_revision`, `input_artifact_content_set_sha256s`, `options`, `canonical_recipe_sha256` |
| `SanitizedToolchainIdentity` | `tool_id`, `version_id`, `target_os`, `target_arch`, `revision_state` |
| `RedactedEnvironment` | `os`, `arch`, `os_version_id`, `cpu_family_id`, `accelerator_inventory`, `memory_pools` |
| `AcceleratorInventory` | `accelerators` |
| `AcceleratorRecord` | `accelerator_id`, `class`, `vendor_id`, `family_id`, `driver_version_id`, `runtime_version_id` |
| `MemoryPoolRecord` | `pool_id`, `domain`, `accelerator_ids`, `installed`, `usable` |
| `SanitizedInvocation` | `invocation_id`, `command_template_id`, `command_template_revision`, `runner_artifact_content_set_sha256`, `subject_id`, `logical_model`, `runtime_artifact_content_set_sha256`, `conversion`, `execution_artifact`, `target`, `fixture_identity`, `options` |
| `InvocationRecord` | `invocation`, `sanitized_invocation_sha256` |
| `ScenarioEvidence` | `scenario`, `attempt_number`, `input`, `setup`, `execution_legs` |
| `ExecutionLeg` | `leg_kind`, `invocation_id`, `outcome`, `measurements`, `comparison` |
| `ArtifactTarget` | `component_role`, `component_id`, `component_revision`, `artifact_ref`, `artifact_sha256` |
| `LifecycleIterationSample` | `iteration_number`, `post_load_memory`, `post_unload_memory` |
| `FailureObservation` | `category`, `runner_code` |
| `ScenarioMeasurements` | `cold_start_duration`, `load_duration`, `input_audio_duration`, `inference_duration`, `cancellation_latency`, `unload_duration`, `peak_memory`, `steady_memory`, `real_time_factor` |
| `Milliseconds` | `value`, `unit`, `method_id` |
| `ByteCount` | `value`, `unit`, `method_id` |
| `PoolMemoryBytes` | `pool_id`, `value`, `unit`, `method_id` |
| `RealTimeFactor` | `numerator_runtime_ms`, `denominator_audio_ms`, `unit`, `method_id` |
| `ComparisonFacts` | `algorithm_id`, `algorithm_revision`, `normalization_policy_id`, `normalization_policy_revision`, `unit_kind`, `digest_encoding`, `selected_artifact_content_set_sha256`, `reference_content_sha256`, `hypothesis_content_sha256`, `digest_export_review_id`, `reference_unit_count`, `hypothesis_unit_count`, `insertion_count`, `deletion_count`, `substitution_count`, `exact_match` |

### Structural sum order

| Sum | Variant wire name and fields after `kind` |
|---|---|
| `SourceRevision` | `immutable_revision`: `revision`; `content_digest`: `sha256` |
| `PolicyExpectation` | `reference_comparison`: `assertion_kind`, `reference_state`, `normalization_policy_id`, `normalization_policy_revision`, `unit_kind`, `digest_encoding`; `structural`: `assertion_kind` |
| `ReferenceState` | `available`: `reference_content_sha256`, `source`, `rights`, `privacy_class`, `access_class`; `withheld`: `controlled_reference_id`, `reference_content_sha256`, `source`, `rights`, `privacy_class`, `access_class` |
| `DigestEncoding` | `canonical_json_string_array`: `encoding_version` equal to integer `1` |
| `Notice` | `not_required`: `review_reference_id`; `pending`: `review_reference_id`; `present`: `review_reference_id`, `notice_sha256` |
| `ConversionIdentity` | `not_used`: no fields; `used`: `component` |
| `Acquisition` | `source_build`: `source`, `recipe`, `toolchains`, `build_environment`, `build_outcome`, `clean_build_duration`, `bundle_size`, `acquired_artifact_content_set_sha256`; `prebuilt`: `source`, `bundle_size`, `acquired_artifact_content_set_sha256`; `generated_conversion`: `source`, `recipe`, `toolchains`, `build_environment`, `build_outcome`, `clean_build_duration`, `bundle_size`, `acquired_artifact_content_set_sha256` |
| `BuildRecipeOption` | `feature`: `feature_id`, `enabled`; `target`: `os`, `arch`; `profile`: `profile_id`; `compile_mode`: `mode` |
| `ToolchainRevision` | `pinned_source`: `revision`; `release_only`: `review_reference_id` |
| `BuildEnvironment` | `same_as_run`: no fields; `redacted_build_host`: `os`, `arch`, `os_version_id`, `cpu_family_id` |
| `BuildOutcome` | `completed`: no fields; `failed`: `failure` |
| `InvocationConversion` | `not_used`: no fields; `used`: `artifact_content_set_sha256` |
| `InvocationTarget` | `cpu`: `memory_pool_id`; `accelerator`: `accelerator_id`, `provider_id`, `memory_pool_id` |
| `FixtureIdentity` | `none`: no fields; `fixture`: `fixture_id`, `fixture_version`, `content_sha256`, `fixture_document_sha256`, `expected_policy_sha256` |
| `InvocationOption` | `thread_count`: `value`; `feature`: `feature_id`, `enabled`; `operation_mode`: `mode` |
| `ScenarioInput` | `none`: no fields; `fixture`: `fixture_id`, `fixture_version`, `content_sha256`, `fixture_document_sha256`, `expected_policy_sha256` |
| `ScenarioSetup` | `none`; `oom_injection`: `method_id`, `method_revision`, `budget`; `corrupt_artifact`: `target`, `mutation_method_id`, `mutation_method_revision`, `corrupted_artifact_sha256`; `crash_trigger`: `trigger_method_id`, `trigger_method_revision`; `repeated_lifecycle`: `method_id`, `method_revision`, `iteration_count`, `iteration_samples` |
| `ScenarioOutcome` | `completed`; `cancelled`; `failed`: `failure`; `terminated`: `failure`, `termination` |
| `ProcessTermination` | `exit_code`: `code`; `signal`: `number`; `terminated_without_code`: no fields |
| `EvidenceArtifact` | `normalized_output_digest`: `scenario`, `attempt_number`, `leg_kind`, `invocation_id`, `fixture_id`, `fixture_version`, `fixture_content_sha256`, `fixture_document_sha256`, `policy_document_sha256`, `normalization_policy_id`, `normalization_policy_revision`, `unit_kind`, `digest_encoding`, `normalized_content_sha256`, `digest_review_id`, `artifact_sha256`, `size_bytes`, `storage_key`, `access_class`; `event_digest`, `measurement_digest`, `build_manifest_digest`, `notice_digest`: `sha256`, `size_bytes`, `storage_key`, `access_class` |
| `AccessClass` | `repository_safe`, `controlled`, or `withheld`; no payload |
| `PrivacyClass` | `public_non_sensitive`, `non_personal_controlled`, `consented_restricted`, or `withheld`; no payload |

### Exhaustive field-type and cardinality catalog

This catalog is normative together with the order tables above. `SortedUnique<T,a..=b>`
means a canonical set array with that inclusive cardinality; `Ordered<T,a..=b>` means
an order-preserving sequence. `Observation<T>` is always one of the three state-first
wire shapes already defined. Enum names below refer only to the closed scalar
vocabularies following this table. No field is optional unless a closed sum variant
omits it.

| Type | Exact wire field types and cardinality |
|---|---|
| `FixtureDocument` | `schema_version: literal integer 1`; `document_kind: literal "fixture"`; `fixture_id: PortablePathSegmentId`; `fixture_version: PortablePathSegmentId`; `fixture_kind: FixtureKind`; `input_identity: InputIdentity`; `source: FixtureSource`; `privacy_class: PrivacyClass`; `access_class: AccessClass`; `expected_policy_ref: PortableRelativeRef` |
| `ExpectedPolicyDocument` | `schema_version: literal integer 1`; `document_kind: literal "expected_policy"`; `fixture_id: PortablePathSegmentId`; `fixture_version: PortablePathSegmentId`; `fixture_content_sha256: Sha256Digest`; `expectation: PolicyExpectation`; `access_class: AccessClass` |
| `RunDocument` | `schema_version: literal integer 1`; `document_kind: literal "run"`; `run_id: PortablePathSegmentId`; `recorded_at_unix_ms: UnixMillis`; `runner: ComponentIdentity`; `subjects: SortedUnique<SubjectIdentity,1..=64>`; `component_acquisitions: SortedUnique<ComponentAcquisitionFacts,1..=256>`; `environment: RedactedEnvironment`; `invocations: SortedUnique<InvocationRecord,1..=4096>`; `scenarios: SortedUnique<ScenarioEvidence,1..=4096>`; `evidence_artifacts: SortedUnique<EvidenceArtifact,0..=4096>`; `access_class: AccessClass` |
| `IndexEntryDocument` | `schema_version: literal integer 1`; `document_kind: literal "index_entry"`; `run_id: PortablePathSegmentId`; `run_document_sha256: Sha256Digest`; `run_storage_ref: PortableRelativeRef`; `recorded_at_unix_ms: UnixMillis`; `access_class: AccessClass` |
| `InputIdentity` | `content_sha256: Sha256Digest`; `size_bytes: JsonSafeU64<1..=MAX>`; `media_class: MediaClass`; `duration_bucket: DurationBucket`; `language_tags: SortedUnique<LanguageTag,1..=64>` |
| `FixtureSource` | `source_id: SafeReferenceId`; `identity: SourceRevision`; `rights: RightsRecord` |
| `ReferenceSourceIdentity` | `source_id: SafeReferenceId`; `identity: SourceRevision` |
| `RightsRecord` | `license_id: SafeReferenceId`; `review_reference_id: SafeReferenceId`; `redistribution_status: RedistributionStatus`; `notice: Notice` |
| `ArtifactIdentity` | `artifact_ref: PortableRelativeRef`; `size_bytes: JsonSafeU64<1..=MAX>`; `sha256: Sha256Digest`; `metadata_access_class: AccessClass`; `rights: RightsRecord` |
| `ComponentIdentity` | `component_id: OpaqueId`; `revision: ImmutableRevision`; `artifacts: SortedUnique<ArtifactIdentity,1..=256>`; `artifact_content_set_sha256: Sha256Digest`; `own_metadata_access_class: AccessClass`; `rights: RightsRecord` |
| `SourceIdentity` | `source_id: SafeReferenceId`; `identity: SourceRevision`; `artifacts: SortedUnique<ArtifactIdentity,1..=256>`; `artifact_content_set_sha256: Sha256Digest`; `metadata_access_class: AccessClass`; `rights: RightsRecord` |
| `LogicalModelIdentity` | `component_id: OpaqueId`; `component_revision: ImmutableRevision`; `artifact_content_set_sha256: Sha256Digest` |
| `ExecutionArtifactIdentity` | `owner: ExecutionArtifactOwner`; `execution_format_id: SafeToken`; `relevant_quantization_id: SafeToken`; `selected_artifacts: SortedUnique<SelectedExecutionArtifact,1..=256>`; `selected_artifact_content_set_sha256: Sha256Digest` |
| `SelectedExecutionArtifact` | `artifact_ref: PortableRelativeRef`; `sha256: Sha256Digest`; `size_bytes: JsonSafeU64<1..=MAX>`; `execution_role: ExecutionRole` |
| `SubjectIdentity` | `subject_id: OpaqueId`; `logical_model: LogicalModelIdentity`; `model: ComponentIdentity`; `runtime: ComponentIdentity`; `conversion: ConversionIdentity`; `execution_artifact: ExecutionArtifactIdentity`; `sources: SortedUnique<SourceIdentity,1..=64>`; `implementation_id: SafeToken` |
| `ComponentAcquisitionFacts` | `component_role: ComponentRole`; `component_id: OpaqueId`; `component_revision: ImmutableRevision`; `component_artifact_content_set_sha256: Sha256Digest`; `acquisition: Acquisition` |
| `SanitizedBuildRecipe` | `recipe_template_id: SafeReferenceId`; `recipe_template_revision: ImmutableRevision`; `input_artifact_content_set_sha256s: SortedUnique<Sha256Digest,1..=256>`; `options: SortedUnique<BuildRecipeOption,0..=128>`; `canonical_recipe_sha256: Sha256Digest` |
| `SanitizedToolchainIdentity` | `tool_id: SafeToken`; `version_id: SafeToken`; `target_os: OperatingSystem`; `target_arch: Architecture`; `revision_state: ToolchainRevision` |
| `RedactedEnvironment` | `os: OperatingSystem`; `arch: Architecture`; `os_version_id: SafeToken`; `cpu_family_id: SafeToken`; `accelerator_inventory: Observation<AcceleratorInventory>`; `memory_pools: SortedUnique<MemoryPoolRecord,1..=64>` |
| `AcceleratorInventory` | `accelerators: SortedUnique<AcceleratorRecord,0..=32>` |
| `AcceleratorRecord` | `accelerator_id: OpaqueId`; `class: AcceleratorClass`; `vendor_id: SafeToken`; `family_id: SafeToken`; `driver_version_id: Observation<SafeToken>`; `runtime_version_id: Observation<SafeToken>` |
| `MemoryPoolRecord` | `pool_id: OpaqueId`; `domain: MemoryDomain`; `accelerator_ids: SortedUnique<OpaqueId,0..=32>`; `installed: Observation<ByteCount>`; `usable: Observation<ByteCount>` |
| `SanitizedInvocation` | `invocation_id: OpaqueId`; `command_template_id: SafeReferenceId`; `command_template_revision: ImmutableRevision`; `runner_artifact_content_set_sha256: Sha256Digest`; `subject_id: OpaqueId`; `logical_model: LogicalModelIdentity`; `runtime_artifact_content_set_sha256: Sha256Digest`; `conversion: InvocationConversion`; `execution_artifact: ExecutionArtifactIdentity`; `target: InvocationTarget`; `fixture_identity: FixtureIdentity`; `options: SortedUnique<InvocationOption,0..=64>` |
| `InvocationRecord` | `invocation: SanitizedInvocation`; `sanitized_invocation_sha256: Sha256Digest` |
| `ScenarioEvidence` | `scenario: ScenarioKind`; `attempt_number: AttemptNumber`; `input: ScenarioInput`; `setup: ScenarioSetup`; `execution_legs: Ordered<ExecutionLeg,1..=2>` |
| `ExecutionLeg` | `leg_kind: LegKind`; `invocation_id: OpaqueId`; `outcome: Observation<ScenarioOutcome>`; `measurements: ScenarioMeasurements`; `comparison: Observation<ComparisonFacts>` |
| `ArtifactTarget` | `component_role: ArtifactTargetRole` whose only wire values are `model` and `conversion`; `component_id: OpaqueId`; `component_revision: ImmutableRevision`; `artifact_ref: PortableRelativeRef`; `artifact_sha256: Sha256Digest` |
| `LifecycleIterationSample` | `iteration_number: JsonSafeU64<1..=4096>`; `post_load_memory: Observation<PoolMemoryBytes>`; `post_unload_memory: Observation<PoolMemoryBytes>` |
| `FailureObservation` | `category: FailureCategory`; `runner_code: SafeToken` |
| `ScenarioMeasurements` | each required field is present: `cold_start_duration`, `load_duration`, `input_audio_duration`, `inference_duration`, `cancellation_latency`, and `unload_duration: Observation<Milliseconds>`; `peak_memory` and `steady_memory: Observation<PoolMemoryBytes>`; `real_time_factor: Observation<RealTimeFactor>` |
| `Milliseconds` | `value: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `ByteCount` | `value: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `PoolMemoryBytes` | `pool_id: OpaqueId`; `value: JsonSafeU64`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `RealTimeFactor` | `numerator_runtime_ms: JsonSafeU64`; `denominator_audio_ms: JsonSafeU64<1..=MAX>`; `unit: MeasurementUnit`; `method_id: SafeReferenceId` |
| `ComparisonFacts` | `algorithm_id: SafeToken`; `algorithm_revision: ImmutableRevision`; `normalization_policy_id: SafeReferenceId`; `normalization_policy_revision: ImmutableRevision`; `unit_kind: UnitKind`; `digest_encoding: DigestEncoding`; `selected_artifact_content_set_sha256`, `reference_content_sha256`, and `hypothesis_content_sha256: Sha256Digest`; `digest_export_review_id: SafeReferenceId`; five counts `reference_unit_count`, `hypothesis_unit_count`, `insertion_count`, `deletion_count`, `substitution_count: JsonSafeU64`; `exact_match: bool` |
| `SourceRevision` | `immutable_revision { revision: ImmutableRevision }`; `content_digest { sha256: Sha256Digest }` |
| `PolicyExpectation` | `reference_comparison { assertion_kind: AssertionKind; reference_state: ReferenceState; normalization_policy_id: SafeReferenceId; normalization_policy_revision: ImmutableRevision; unit_kind: UnitKind; digest_encoding: DigestEncoding }`; `structural { assertion_kind: AssertionKind }` |
| `ReferenceState` | `available { reference_content_sha256: Sha256Digest; source: ReferenceSourceIdentity; rights: RightsRecord; privacy_class: PrivacyClass; access_class: AccessClass }`; `withheld { controlled_reference_id: SafeReferenceId; reference_content_sha256: Sha256Digest; source: ReferenceSourceIdentity; rights: RightsRecord; privacy_class: PrivacyClass; access_class: AccessClass }` |
| `DigestEncoding` | `canonical_json_string_array { encoding_version: literal integer 1 }` |
| `Notice` | `not_required { review_reference_id: SafeReferenceId }`; `pending { review_reference_id: SafeReferenceId }`; `present { review_reference_id: SafeReferenceId; notice_sha256: Sha256Digest }` |
| `ConversionIdentity` | `not_used {}`; `used { component: ComponentIdentity }` |
| `Acquisition` | `source_build` and `generated_conversion { source: SourceIdentity; recipe: SanitizedBuildRecipe; toolchains: SortedUnique<SanitizedToolchainIdentity,1..=64>; build_environment: BuildEnvironment; build_outcome: Observation<BuildOutcome>; clean_build_duration: Observation<Milliseconds>; bundle_size: Observation<ByteCount>; acquired_artifact_content_set_sha256: Observation<Sha256Digest> }`; `prebuilt { source: SourceIdentity; bundle_size: Observation<ByteCount>; acquired_artifact_content_set_sha256: Observation<Sha256Digest> }` |
| `BuildRecipeOption` | `feature { feature_id: SafeToken; enabled: bool }`; `target { os: OperatingSystem; arch: Architecture }`; `profile { profile_id: SafeToken }`; `compile_mode { mode: CompileMode }` |
| `ToolchainRevision` | `pinned_source { revision: ImmutableRevision }`; `release_only { review_reference_id: SafeReferenceId }` |
| `BuildEnvironment` | `same_as_run {}`; `redacted_build_host { os: OperatingSystem; arch: Architecture; os_version_id: SafeToken; cpu_family_id: SafeToken }` |
| `BuildOutcome` | `completed {}`; `failed { failure: FailureObservation }` |
| `InvocationConversion` | `not_used {}`; `used { artifact_content_set_sha256: Sha256Digest }` |
| `InvocationTarget` | `cpu { memory_pool_id: OpaqueId }`; `accelerator { accelerator_id: OpaqueId; provider_id: SafeToken; memory_pool_id: OpaqueId }` |
| `FixtureIdentity` | `none {}`; `fixture { fixture_id: PortablePathSegmentId; fixture_version: PortablePathSegmentId; content_sha256: Sha256Digest; fixture_document_sha256: Sha256Digest; expected_policy_sha256: Sha256Digest }` |
| `InvocationOption` | `thread_count { value: JsonSafeU64<1..=4_294_967_295> }`; `feature { feature_id: SafeToken; enabled: bool }`; `operation_mode { mode: OperationMode }` |
| `ScenarioInput` | `none {}`; `fixture { fixture_id: PortablePathSegmentId; fixture_version: PortablePathSegmentId; content_sha256: Sha256Digest; fixture_document_sha256: Sha256Digest; expected_policy_sha256: Sha256Digest }` |
| `ScenarioSetup` | `none {}`; `oom_injection { method_id: SafeReferenceId; method_revision: ImmutableRevision; budget: PoolMemoryBytes }`; `corrupt_artifact { target: ArtifactTarget; mutation_method_id: SafeReferenceId; mutation_method_revision: ImmutableRevision; corrupted_artifact_sha256: Sha256Digest }`; `crash_trigger { trigger_method_id: SafeReferenceId; trigger_method_revision: ImmutableRevision }`; `repeated_lifecycle { method_id: SafeReferenceId; method_revision: ImmutableRevision; iteration_count: JsonSafeU64<1..=4096>; iteration_samples: Ordered<LifecycleIterationSample,1..=4096> }` |
| `ScenarioOutcome` | `completed {}`; `cancelled {}`; `failed { failure: FailureObservation }`; `terminated { failure: FailureObservation; termination: ProcessTermination }` |
| `ProcessTermination` | `exit_code { code: ExitCode }`; `signal { number: SignalNumber }`; `terminated_without_code {}` |
| `EvidenceArtifact` | `normalized_output_digest { scenario: ScenarioKind; attempt_number: AttemptNumber; leg_kind: LegKind; invocation_id: OpaqueId; fixture_id: PortablePathSegmentId; fixture_version: PortablePathSegmentId; fixture_content_sha256: Sha256Digest; fixture_document_sha256: Sha256Digest; policy_document_sha256: Sha256Digest; normalization_policy_id: SafeReferenceId; normalization_policy_revision: ImmutableRevision; unit_kind: UnitKind; digest_encoding: DigestEncoding; normalized_content_sha256: Sha256Digest; digest_review_id: SafeReferenceId; artifact_sha256: Sha256Digest; size_bytes: JsonSafeU64<1..=MAX>; storage_key: EvidenceArtifactStorageKey; access_class: AccessClass }`; each opaque variant `{ sha256: Sha256Digest; size_bytes: JsonSafeU64<1..=MAX>; storage_key: EvidenceArtifactStorageKey; access_class: AccessClass }` |
| `AccessClass` | one `kind`-tagged payload-free variant whose literal is `repository_safe`, `controlled`, or `withheld` |
| `PrivacyClass` | one `kind`-tagged payload-free variant whose literal is `public_non_sensitive`, `non_personal_controlled`, `consented_restricted`, or `withheld` |

`MAX` in this table means the `JsonSafeU64` maximum. All tighter resource ceilings in
Fixed Resource Envelope still apply before semantic validation. Generated schema
checks require every wire field to appear exactly once in this type catalog, exactly
once in the order catalog, and exactly once in the owning parser/variant catalog.

Closed scalar vocabularies are exact JSON strings:

- document kind: `fixture`, `expected_policy`, `run`, `index_entry`;
- fixture kind: `speech`, `silence`, `invalid_media`, `long_audio`,
  `cancel_boundary`;
- media class: `audio`, `invalid_bytes`;
- duration bucket: `not_audio`, `under_30_seconds`,
  `between_30_seconds_and_5_minutes`, `over_5_minutes`, `not_recorded`;
- assertion: `recognize_speech`, `recognize_silence`, `reject_invalid_media`,
  `handle_long_audio`, `cancellation_boundary`;
- redistribution: `pending`, `approved`, `denied`;
- component role: `model`, `runtime`, `runner`, `conversion`;
- execution-artifact owner: `model`, `conversion`;
- artifact-target role: `model`, `conversion`;
- execution role: `model_payload`, `tokenizer`, `configuration`, `adapter`,
  `auxiliary`;
- OS: `macos`, `windows`, `linux`; architecture: `aarch64`, `x86_64`;
- memory domain: `system`, `unified`, `device_local`;
- accelerator class: `integrated_gpu`, `neural_processor`, `discrete_gpu`, `other`;
- scenario: `probe`, `validate`, `load`, `infer`, `stream`, `cancel`, `metrics`,
  `unload`, `invalid_media`, `long_audio`, `oom_simulation`, `corrupt_model`,
  `crash_recovery`, `repeated_load_unload`, `cpu_fallback`;
- leg kind: `primary`, `fallback`, `recovery`;
- failure category: `input_rejected`, `artifact_invalid`, `artifact_missing`,
  `build_failed`, `load_failed`, `out_of_memory`, `cancellation_failed`,
  `runtime_error`, `runner_crash`, `timeout`, `unsupported_operation`,
  `measurement_failed`;
- unit kind: `unicode_scalar`, `grapheme_cluster`, `word`, `segment`;
- operation mode: `file`, `batch`, `offline`, `simulated_streaming`, `streaming`;
- compile mode: `debug`, `release`;
- not-attempted reason: `not_run`, `not_supported_by_runner`, `not_applicable`;
- unavailable reason: `setup_failed`, `measurement_failed`,
  `withheld_for_privacy`; and
- measurement unit: `milliseconds`, `bytes`, `runtime_ms_per_audio_ms`.

Set sorting is fixed and exhaustive: language tags and digest arrays by ASCII bytes;
component/source artifacts by original validated `artifact_ref` after identity-key
dedup; selected artifacts by original validated ref after the same dedup; sources by
`(source_id, identity.kind, identity payload, artifact_content_set_sha256)`; subjects
by exact `subject_id`; acquisitions by `(component_role, component_id,
component_revision, component_artifact_content_set_sha256)`; recipe/invocation options
by variant order then canonical payload; toolchains by `(tool_id, version_id,
target_os, target_arch, revision_state)`; accelerators by exact `accelerator_id`; pools
by exact `pool_id`, with accelerator IDs by exact bytes; invocations by
`invocation_id`; scenarios by `(scenario, attempt_number, canonical input bytes)`; and
evidence artifacts by original validated `storage_key`. Execution legs and lifecycle
samples are ordered and never sorted.

Parsing preserves input set order through S9. A duplicate-free but unsorted set reaches
S10 and returns noncanonical JSON. Draft validation creates sorted canonical values.
A v1 reader rejects any extra field or variant; schema evolution requires a new version.

## Closed Validation Order and Error Contract

`EvidenceError` exposes only a stable code, the registry row's fixed public summary,
and one safe pointer. Its private source may retain an implementation diagnostic, but
that source is never formatted into the public value.

Safe pointers may contain only fixed schema field names, the sole contract-owned
non-wire API collection name `artifact_byte_sources`, canonical decimal indices, and
these sentinels: `$resource`, `$unknown`, `$duplicate`, `$extra`, `$cross_document`,
`$storage`, `@storage`, `@fixture`, `@policy`, `@fixtures`, and `@policies`. The
non-wire collection coordinate is a redacted diagnostic namespace, not a claim that
it occurs in JSON. Caller IDs, keys, paths, rejected values, entry names, and native
errors are never copied into a pointer.

### Fifteen stages

| Rank | Stage | Closed responsibility |
|---:|---|---|
| 0 | `S0_RAW_BYTES` | per-parser raw JSON input-byte ceiling before UTF-8/JSON work |
| 1 | `S1_STREAM` | bounded UTF-8/JSON tokenization, limits, duplicate keys, syntax |
| 2 | `S2_ROOT_HEADER` | root object, header presence/type, kind, schema |
| 3 | `S3_LAYER` | mixed document layers and prohibited vocabulary |
| 4 | `S4_UNKNOWN` | same-version unknown fields |
| 5 | `S5_MISSING` | required-field presence |
| 6 | `S6_TYPE` | recursive JSON kind/type |
| 7 | `S7_VALUE` | vocabulary, primitive range, primitive lexical form |
| 8 | `S8_MATERIALIZE` | infallible private typed materialization |
| 9 | `S9_LOCAL` | resource recheck and single-document semantic invariants |
| 10 | `S10_CANONICAL` | exact canonical byte equality |
| 11 | `S11_CROSS_DOCUMENT` | fixture/policy/run joins and derived access |
| 12 | `S12_INDEX_PUBLICATION` | source binding, index binding, publication typestate |
| 13 | `S13_EXPORT` | repository-safe export and authenticated approvals |
| 14 | `S14_STORAGE` | capability, lease, recovery, storage integrity, transaction, durability |

At S0, bytes win before syntax. Within S1, the earliest proving input byte wins; at
one byte, resource precedes duplicate key and duplicate precedes syntax. S8 cannot
fail. Typed drafts apply resource checks, execute the complete generated S7
field-equivalence pass, cross the infallible S8 materialization boundary, and only then
enter S9; earlier invalid wire shapes remain unrepresentable.

All ordinary S2–S10 candidates use the only ordinary total key:

```text
OrdinaryErrorKey = (
  stage_rank,
  document_role_rank,          # fixture, policy, run, index
  canonical_owner_coordinate,  # declaration-ranked owner plus canonical indices
  registry_row_rank,
  owning_cell_literal_child_rank,
)
```

Pointer spelling, caller text, and immutable-key bytes are not ordering inputs. An
owning registry cell enumerates every literal child rank. There is no nearest-field,
causality, dependency, equality, hash, or lexicographic-pointer fallback. A row whose
public pointer is an owner root intentionally collapses every covered nested invariant
to that root.

S12 and S13 use this same owner-before-row-before-child shape. Their
`canonical_owner_coordinate` is the owning cell's registered non-wire collection role,
canonical key, and canonical element/index rather than a JSON-only coordinate. The
registry row remains after that complete owner coordinate and before its literal child
rank. Pointer text, rejected caller values, and raw iterator order never participate.
The separately frozen S9 scenario key, standalone pair order, run-backed S11 key, and
S14 operational state machines are the only exceptions.

### Normative invariant registry

This six-column table is the sole code/summary/pointer authority. It has exactly 75
unique rows and uses exactly 34 stable codes. Adding or changing an invariant requires
changing its row and golden tests; an implementation may not choose a nearby row.

| Invariant ID | Closed invariant set | Stage | Exact code | Fixed public summary | Safe pointer template(s) |
|---|---|---|---|---|---|
| `RES-DOCUMENT` | Parser-specific raw JSON input-byte maximum, counting every supplied byte before UTF-8 decoding or parsing | S0 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/$resource` |
| `RES-STREAM` | Depth, node, member, generic-array, tighter schema collection/cardinality, string, number, and allocation bounds while parsing | S1 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | exact pointer algorithm in Fixed Resource Envelope |
| `JSON-SYNTAX` | UTF-8, token, escape, number grammar, delimiter, and EOF validity | S1 | `evidence.invalid_json` | `evidence JSON is invalid` | `/` |
| `JSON-DUPLICATE-KEY` | Duplicate key in any object | S1 | `evidence.invalid_json` | `evidence JSON is invalid` | nearest schema parent plus `/$duplicate` |
| `ROOT-OBJECT` | Root is one object | S2 | `evidence.invalid_root` | `evidence root must be an object` | `/` |
| `HEADER-PRESENCE` | `schema_version` and `document_kind` present with header types | S2 | `evidence.missing_header` | `evidence header is missing or malformed` | fixed child ranks 0 `/document_kind`, 1 `/schema_version` |
| `HEADER-KIND` | Parser and document kind agree | S2 | `evidence.wrong_document_kind` | `evidence document kind does not match parser` | `/document_kind` |
| `HEADER-SCHEMA` | Schema is exactly integer 1 | S2 | `evidence.unsupported_schema` | `evidence schema version is unsupported` | `/schema_version` |
| `LAYER-MIX` | No field from another document layer | S3 | `evidence.mixed_layers` | `evidence document layers are mixed` | the bounded visitor's containing-object schema coordinate followed by literal `/$unknown`; containing objects use Canonical JSON and Complete Wire Order depth-first declaration rank and never include the rejected key |
| `FIELD-PROHIBITED` | Recursive prohibited-key vocabulary | S3 | `evidence.prohibited_field` | `evidence contains a prohibited field` | the bounded visitor's containing-object schema coordinate followed by literal `/$unknown`; containing objects use Canonical JSON and Complete Wire Order depth-first declaration rank and never include the rejected key |
| `FIELD-UNKNOWN` | No same-version unknown field | S4 | `evidence.unknown_field` | `evidence contains an unknown field` | the bounded visitor's containing-object schema coordinate followed by literal `/$unknown`; containing objects use Canonical JSON and Complete Wire Order depth-first declaration rank and never include the rejected key |
| `FIELD-MISSING` | Every declared field is present | S5 | `evidence.missing_field` | `evidence is missing a required field` | the missing literal field template selected by Canonical JSON and Complete Wire Order depth-first object/variant declaration rank; no absent caller value contributes a segment |
| `FIELD-TYPE` | JSON kind matches the declared wire type | S6 | `evidence.invalid_type` | `evidence field has the wrong JSON type` | the present literal field template selected by Canonical JSON and Complete Wire Order depth-first object/variant declaration rank |
| `FIELD-VALUE` | Closed enum/fixed-literal vocabulary, integer and primitive scalar range, and primitive lexical rules; a vocabulary-valid value used by the wrong semantic metric is excluded | S7 | `evidence.invalid_value` | `evidence field value is invalid` | the present literal field template selected by Canonical JSON and Complete Wire Order depth-first object/variant declaration rank |
| `RES-DRAFT` | Every Fixed Resource Envelope document-equivalent, collection/cardinality, depth/node-equivalent, string, and allocation bound for typed drafts | S9 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | exact pointer algorithm in Fixed Resource Envelope |
| `RES-ARTIFACT-BYTES` | Per-artifact and aggregate declared evidence-artifact byte limits | S9 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/evidence_artifacts/$resource` |
| `PATH-PORTABLE` | `PortablePathSegmentId`, `PortableRelativeRef`, and `EvidenceArtifactStorageKey` path composition, segment, case-fold identity, and reserved-prefix rules after primitive token syntax; `SafeToken`, `OpaqueId`, `SafeReferenceId`, and digest lexical validity remain S7 | S9 | `evidence.invalid_portable_ref` | `evidence portable reference is invalid` | fixed owner-child ranks: fixture 0 `/fixture_id`, 1 `/fixture_version`, 2 `/expected_policy_ref`; policy 0 `/fixture_id`, 1 `/fixture_version`; run 0 `/run_id`, 1 `/runner`, 2 `/subjects/<i>`, 3 `/component_acquisitions/<i>`, 4 `/invocations/<i>`, 5 `/scenarios/<i>`, 6 `/evidence_artifacts/<i>/fixture_id`, 7 `/evidence_artifacts/<i>/fixture_version`, 8 `/evidence_artifacts/<i>/storage_key`; index sole `/run_storage_ref`. Runner/subject/acquisition/invocation/scenario owner roots deliberately own every nested portable ref in that record |
| `SET-UNIQUE` | Every declared set has neither a byte-identical duplicate identity nor two refs with one shared case-fold identity key. For an equal component, source, acquisition, or selected-execution immutable key registered by `IDENTITY-CONFLICT`, byte-identical facts create only this row's duplicate candidate while unequal facts create only `IDENTITY-CONFLICT`; that mutually exclusive local classification is not a global gate over unrelated owners or rows. `InvocationOption` is a closed exception: its logical keys are `thread_count` kind, exact `(feature, feature_id)`, and `operation_mode` kind, and any second occurrence belongs only to this row even when its payload differs. For `evidence_artifacts`, this row owns only duplicate or case-fold-alias `storage_key` identity; two distinct keys that locally name one normalized leg are excluded and belong to `EVIDENCE-ARTIFACT` | S9 | `evidence.duplicate_identity` | `evidence contains a duplicate identity` | fixed collection ranks: fixture `/input_identity/language_tags/$duplicate`; run `/runner/artifacts/$duplicate`, `/subjects/$duplicate`, `/subjects/<i>/$duplicate`, `/component_acquisitions/$duplicate`, `/component_acquisitions/<i>/$duplicate`, `/environment/accelerator_inventory/value/accelerators/$duplicate`, `/environment/memory_pools/$duplicate`, `/environment/memory_pools/<i>/accelerator_ids/$duplicate`, `/invocations/$duplicate`, `/invocations/<i>/invocation/execution_artifact/selected_artifacts/$duplicate`, `/invocations/<i>/invocation/options/$duplicate`, `/scenarios/$duplicate`, `/evidence_artifacts/$duplicate` in written order. The top-level invocation collection coordinate precedes every invocation element. For one canonical invocation index, selected-artifact child rank 0 precedes options child rank 1, matching their Canonical JSON and Complete Wire Order declaration order. The options pointer uses the registered logical-key projection above; an equal- or unequal-payload second occurrence creates its sole collection candidate, and option-key/payload bytes and occurrence order never enter `OrdinaryErrorKey`. Collapsed subject nested-set ranks, all reporting `/subjects/<i>/$duplicate`, are exactly: 0 `/subjects/<i>/model/artifacts`; 1 `/subjects/<i>/runtime/artifacts`; 2 used-conversion `/subjects/<i>/conversion/component/artifacts`; 3 `/subjects/<i>/execution_artifact/selected_artifacts`; 4 `/subjects/<i>/sources`; 5 `/subjects/<i>/sources/<j>/artifacts`. Collapsed acquisition nested-set ranks, all reporting `/component_acquisitions/<i>/$duplicate`, are exactly: 0 `/component_acquisitions/<i>/acquisition/source/artifacts`; 1 `/component_acquisitions/<i>/acquisition/recipe/input_artifact_content_set_sha256s`; 2 `/component_acquisitions/<i>/acquisition/recipe/options`; 3 `/component_acquisitions/<i>/acquisition/toolchains`. A path absent from the selected closed variant creates no candidate. `nested_set_rank` precedes a canonical nested source index; canonical subject/acquisition/invocation indices precede every nested rank |
| `STORAGE-KEY-NAMESPACE` | Only after every evidence-artifact `storage_key` passes `PATH-PORTABLE` and the full-key equal/case-alias `SET-UNIQUE` check, no two distinct storage keys may have ASCII-folded segment identity vectors for which one vector is a strict proper prefix of the other. Equality remains exclusively `SET-UNIQUE`; prefix comparison is segment-aware, so `a` is not a prefix of `ab` | S9 | `evidence.invalid_portable_ref` | `evidence portable reference is invalid` | for every strict-prefix pair, identify the descendant and ancestor in canonical `storage_key` artifact order and compare the fixed pair key `(canonical_descendant_index, canonical_ancestor_index)`; the first pair reports `/evidence_artifacts/<i>/storage_key`, where `<i>` is that pair's canonical descendant index |
| `DERIVED-HASH` | Component/source/content/recipe/invocation/selected-set derived hashes recompute exactly | S9 | `evidence.hash_mismatch` | `evidence digest does not match canonical content` | fixed owner-child ranks: 0 `/runner/artifact_content_set_sha256`; 1 `/subjects/<i>` for every nested component/source/selected-set digest in that subject; 2 `/component_acquisitions/<i>` for every nested source/recipe/acquired-content digest in that acquisition; 3 `/invocations/<i>/sanitized_invocation_sha256`. Subject/acquisition record roots are the final public pointers, so nested digest field order cannot change the result |
| `FIXTURE-LOCAL` | Fixture kind/media/duration/language and canonical policy-ref shape | S9 | `evidence.invalid_fixture_reference` | `evidence fixture contract is inconsistent` | fixed child ranks: 0 `/fixture_kind`, 1 `/input_identity/media_class`, 2 `/input_identity/duration_bucket`, 3 `/input_identity/language_tags`, 4 `/expected_policy_ref` |
| `POLICY-LOCAL` | Reference-state privacy/access/rights and structural/reference field exclusion | S9 | `evidence.invalid_policy` | `evidence policy contract is inconsistent` | fixed child ranks: 0 `/expectation/kind`, 1 `/expectation/reference_state/kind`, 2 `/expectation/reference_state/privacy_class`, 3 `/expectation/reference_state/access_class`, 4 `/expectation/reference_state/rights` |
| `PRIVACY-LOCAL` | Declared document/access/privacy class is no wider than nested local facts | S9 | `evidence.invalid_privacy` | `evidence privacy or access classification is invalid` | sole document-role pointers: fixture `/access_class`, policy `/access_class`, run `/access_class`; every nested local widening in that document reports its declared top-level class |
| `IDENTITY-LOCAL` | After S7 lexical and portable-path checks, role-specific ID/ref/digest placement, exact-one reference resolution (including target and measurement pool refs), component/logical owner and selected-execution membership/role, and non-conflicting immutable identity bindings for component, source, subject, invocation, acquisition, environment, and other non-`EvidenceArtifact` local records. It never revalidates primitive/path syntax and never owns any `EvidenceArtifact` variant-local ID/ref/digest, leg-owner, or payload binding. Every `ScenarioEvidence.execution_legs[*].invocation_id` resolution, coverage, and reuse fact is also excluded: `SCENARIO-A2-EDGE` alone owns exact-one edge/ghost resolution, `SCENARIO-A4-LEG` alone owns reuse at the second canonical leg, and `SCENARIO-INVOCATION-ORPHAN` alone owns the zero-reference invocation sweep. Resolved target/pool topology, provider/accelerator compatibility, metric-to-pool equality, and scenario fault-target membership are likewise excluded | S9 | `evidence.invalid_identity` | `evidence identity binding is invalid` | run fixed owner ranks: 0 `/runner`, 1 `/subjects/<i>`, 2 `/component_acquisitions/<i>`, 3 `/environment`, 4 `/invocations/<i>`, 5 `/scenarios/<i>`; the owner root is intentional and no nested field is inferred, and this handler must not read any execution-leg `invocation_id` |
| `IDENTITY-CONFLICT` | Same immutable component/source/acquisition key or same selected execution set has unequal canonical facts/labels | S9 | `evidence.identity_conflict` | `evidence immutable identities conflict` | its `OrdinaryErrorKey.canonical_owner_coordinate` is the fixed second-occurrence owner rank and index: 0 `/runner`, 1 `/subjects/<i>`, 2 `/component_acquisitions/<i>`, 3 `/invocations/<i>`; every candidate sharing one public outer owner fixes `owning_cell_literal_child_rank = 0`; immutable-key bytes and safe-pointer spelling never participate |
| `PROVENANCE-ACQUISITION` | Role/acquisition matrix, exact immutable acquisition key, source/recipe/toolchain/build bindings, build-outcome-to-field applicability, and acquired-output digest binding. Structurally valid observed `clean_build_duration` and `bundle_size` metric-unit semantics are excluded and belong to `MEASUREMENT` | S9 | `evidence.invalid_provenance` | `evidence provenance or acquisition is invalid` | sole owner pointer `/component_acquisitions/<i>`; canonical acquisition index selects the record |
| `ENVIRONMENT-TOPOLOGY` | After every target/pool reference resolves, accelerator/pool topology, inventory observation, resolved target kind/provider/accelerator membership, and CPU/accelerator-to-pool compatibility after generic set dedup. Missing refs remain exclusively `IDENTITY-LOCAL`; metric-to-owning-target-pool equality and the structurally valid `installed`/`usable` metric-unit and both-observed numeric relation remain exclusively `MEASUREMENT` | S9 | `evidence.invalid_identity` | `evidence identity binding is invalid` | fixed owner ranks: 0 `/environment`, 1 `/invocations/<i>/invocation/target`; canonical invocation index precedes child rank |
| `RUN-GRAPH` | Non-empty runner/subject/invocation/scenario sets plus runner/subject/component/invocation ownership and no orphan on those non-artifact ownership edges. Every `EvidenceArtifact` identity or binding is excluded. Scenario sequencing, scenario-to-leg edges, primary-dependent setup, remaining leg relations, and scenario-leg invocation coverage are also excluded and belong to the six following rows | S9 | `evidence.invalid_identity` | `evidence run graph is invalid` | fixed owner ranks: 0 `/runner`, 1 `/subjects`, 2 `/subjects/<i>`, 3 `/component_acquisitions`, 4 `/invocations`, 5 `/invocations/<i>`, 6 `/scenarios`; collection cardinality uses the collection pointer and ownership uses the canonical record pointer |
| `SCENARIO-A0-INTRINSIC` | For one canonical scenario at `scope_rank=0`: validate scenario/input semantics, the local `none`/`fixture` choice, setup tag-to-scenario matrix, corrupt original-versus-mutated digest inequality, and repeated-lifecycle `iteration_count` versus array cardinality. S5--S7 already own every missing/type/null/vocabulary/range/lexical failure (including `attempt_number` and opaque `method_id`); A0 owns no lifecycle or measurement primitive value, unit, sample-order/cadence/domain, primary invocation, subject, target membership, or pool relation | S9 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | fixed pointer ranks: 0 `/scenarios/<i>/scenario`, 1 `/scenarios/<i>/input`, 2 `/scenarios/<i>/setup/kind`; variant-local rank 3 corrupt `/scenarios/<i>/setup/corrupted_artifact_sha256`; lifecycle rank 3 `/scenarios/<i>/setup/iteration_count`, then rank 4 `/scenarios/<i>/setup/iteration_samples` |
| `SCENARIO-A1-TOPOLOGY` | Only after A0 for that scenario, at `scope_rank=1`: exact `execution_legs` cardinality and required ordered `primary`, `fallback`, or `recovery` role composition. Too few, too many, missing, or wrong roles always fail at the collection and never invent a leg coordinate | S9 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | sole pointer rank 0: `/scenarios/<i>/execution_legs` |
| `SCENARIO-A2-EDGE` | Only after A1 for that scenario, at `scope_rank=2`: scan actual legs by canonical index; this row alone resolves each `invocation_id` exactly once to an already `RUN-GRAPH`-validated invocation, subject, logical model, and selected execution identity, including an absent/ghost invocation; reject an unresolved edge at that leg before exposing any value to A3/A4. This resolver produces the private resolved-primary fact used by A3. The resolved invocation internals are already opaque valid facts and cannot create a second A2 failure; `IDENTITY-LOCAL` never reads or resolves this field | S9 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | per actual leg, sole pointer rank 0: `/scenarios/<i>/execution_legs/<j>/invocation_id` |
| `SCENARIO-A3-PRIMARY-SETUP` | Only after A2 resolved the required primary, at `scope_rank=3`: resolve the corrupt-artifact target tuple against that primary subject and validate the OOM input setup's declared `budget.pool_id` as the primary invocation target pool. A missing primary cannot reach this row, and an unresolved primary invocation already failed A2. Measurement payload value/unit/domain semantics and lifecycle/per-leg measurement-pool consistency are excluded and checked only by `MEASUREMENT`; opaque measurement `method_id` values have no S9 semantics | S9 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | `leg_rank_or_zero=0`; corrupt fixed pointer ranks `/scenarios/<i>/setup/target/component_role`, `/scenarios/<i>/setup/target/component_id`, `/scenarios/<i>/setup/target/component_revision`, `/scenarios/<i>/setup/target/artifact_ref`, `/scenarios/<i>/setup/target/artifact_sha256`; OOM final rank `/scenarios/<i>/setup/budget/pool_id` |
| `SCENARIO-A4-LEG` | Only after A3 for that scenario, at `scope_rank=4`: scan actual legs by canonical index; this row alone rejects invocation reuse at its second canonical leg; require byte-exact propagation of scenario input fixture/policy identities and hashes; and validate all remaining same-leg and cross-leg CPU-fallback/crash-recovery invocation relations from S9 Local Ownership and Total Order. Actual external fixture/policy resolution and fixture-kind legality remain S11 | S9 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | per actual leg, fixed pointer ranks: 0 `/scenarios/<i>/execution_legs/<j>/invocation_id`; then `/invocations/<k>/invocation/fixture_identity`, `/invocations/<k>/invocation/subject_id`, `/invocations/<k>/invocation/logical_model`, `/invocations/<k>/invocation/runtime_artifact_content_set_sha256`, `/invocations/<k>/invocation/conversion`, `/invocations/<k>/invocation/execution_artifact`, `/invocations/<k>/invocation/target`, `/invocations/<k>/invocation/command_template_id`, `/invocations/<k>/invocation/command_template_revision`, `/invocations/<k>/invocation/options` in that order |
| `SCENARIO-INVOCATION-ORPHAN` | Only after every canonical scenario passes A0--A4, this row alone scans canonical invocations by `invocation_id` for zero execution-leg references; the first such invocation is an orphan. Multiply referenced invocations already failed at their second canonical A4 leg and cannot reach this sweep | S9 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | `/invocations/<i>/invocation_id` |
| `OBSERVATION-OUTCOME` | Only after A0--A4 and the orphan sweep succeed: outcome observation state/reason, the complete observed outcome kind/failure-category/termination/recovery matrix, and outcome-to-measurement/lifecycle-observation/comparison presence-state compatibility. A normalized-output artifact participates only when its `(scenario,attempt_number,leg_kind,invocation_id)` exactly candidate-matches one already resolved leg; its mere presence then follows the same completed/applicable matrix as comparison. This row never validates an artifact identity/binding or inspects any observed measurement, comparison, or artifact payload | S9 | `evidence.invalid_observation` | `evidence observation state is invalid` | per canonical leg, fixed child ranks: 0 `/scenarios/<i>/execution_legs/<j>/outcome` for state/reason or any presence-state coupling; 1 `/scenarios/<i>/execution_legs/<j>/outcome/kind`; 2 `/scenarios/<i>/execution_legs/<j>/outcome/failure/category`; 3 `/scenarios/<i>/execution_legs/<j>/outcome/termination/kind` |
| `EVIDENCE-ARTIFACT` | Only after every outcome and presence-state coupling succeeds, scan artifacts in canonical `storage_key` order. Opaque variants have no leg owner and no remaining v1 S9 relation after their earlier generic checks. For `normalized_output_digest`, resolve `invocation_id` to the unique A4-validated owning leg, then compare `scenario`, `attempt_number`, and `leg_kind`; an absent invocation or first unequal field is the zero-match error. After a full tuple match, reject the second canonical artifact for the same leg-owner key, then validate all remaining run-local fixture, policy-copy, comparison-copy, digest, and review bindings. External fixture/policy facts remain S11. Resource, path, access, lexical digest, and actual-byte checks retain their earlier or S14 owners. This row never rechecks outcome/applicability | S9 | `evidence.invalid_identity` | `evidence artifact binding is invalid` | canonical artifact `<i>` normalized row-owned ranks: 0 `/evidence_artifacts/<i>/invocation_id`; 1 `/evidence_artifacts/<i>/scenario`; 2 `/evidence_artifacts/<i>/attempt_number`; 3 `/evidence_artifacts/<i>/leg_kind`; duplicate leg-owner rank 4 `/evidence_artifacts/<i>/invocation_id`; then conditional local-copy ranks 5--15 respectively `/evidence_artifacts/<i>/fixture_id`, `/evidence_artifacts/<i>/fixture_version`, `/evidence_artifacts/<i>/fixture_content_sha256`, `/evidence_artifacts/<i>/fixture_document_sha256`, `/evidence_artifacts/<i>/policy_document_sha256`, `/evidence_artifacts/<i>/normalization_policy_id`, `/evidence_artifacts/<i>/normalization_policy_revision`, `/evidence_artifacts/<i>/unit_kind`, `/evidence_artifacts/<i>/digest_encoding`, `/evidence_artifacts/<i>/normalized_content_sha256`, `/evidence_artifacts/<i>/digest_review_id`. The remaining normalized wire-only generic-owner order is `/evidence_artifacts/<i>/artifact_sha256`, `/evidence_artifacts/<i>/size_bytes`, `/evidence_artifacts/<i>/storage_key`, `/evidence_artifacts/<i>/access_class`; opaque-variant wire-only order is `/evidence_artifacts/<i>/sha256`, `/evidence_artifacts/<i>/size_bytes`, `/evidence_artifacts/<i>/storage_key`, `/evidence_artifacts/<i>/access_class`; neither wire-only list supplies a v1 pointer candidate for this row |
| `MEASUREMENT` | Only after all earlier local owners, outcome/presence-state coupling, and every artifact-local binding succeed: every structurally valid acquisition, memory-pool, setup, lifecycle, or leg metric payload, including field-specific unit compatibility, checked numeric/cross-field relations, lifecycle sample order/cadence, resolved memory-domain relation, and lifecycle/per-leg measurement-pool equality to the owning resolved target pool. When both memory-pool facts are observed, `usable` must not exceed `installed`. OOM budget value/unit/domain semantics are included, but its input-setup `budget.pool_id` compatibility remains A3. Acquisition build-outcome/applicability remains `PROVENANCE-ACQUISITION`. Opaque `method_id` meaning and cross-sample/leg variation are never inspected. This row never owns missing fields, null/wrong JSON kinds, vocabulary/range/lexical failures, field applicability/state, outcome coupling, or artifact binding | S9 | `evidence.invalid_measurement` | `evidence measurement is invalid` | fixed `measurement_group_rank` precedes every owner coordinate. Group 0 scans canonical acquisition `<i>`, then child 0 `/component_acquisitions/<i>/acquisition/clean_build_duration` for `source_build` and `generated_conversion` only, then child 1 `/component_acquisitions/<i>/acquisition/bundle_size` for every variant; a field absent from the selected closed variant creates no candidate. Group 1 scans canonical memory pool `<i>`, then child 0 `/environment/memory_pools/<i>/installed`, then child 1 `/environment/memory_pools/<i>/usable`; when both are observed, `usable > installed` reports `usable`. Group 2 scans setup budget, then canonical lifecycle samples, then canonical legs. Its first pointer is `/scenarios/<i>/setup/budget`. For zero-based lifecycle sample `<n>` with `0 <= n < iteration_count`, the expected wire value is exactly `iteration_number == n + 1`; the smallest failing `<n>` wins, and same-sample child ranks are 0 `/scenarios/<i>/setup/iteration_samples/<n>/iteration_number`, 1 `/scenarios/<i>/setup/iteration_samples/<n>/post_load_memory`, 2 `/scenarios/<i>/setup/iteration_samples/<n>/post_unload_memory`. After every lifecycle coordinate, the leg pointers are `/scenarios/<i>/execution_legs/<j>/measurements/cold_start_duration`, `/scenarios/<i>/execution_legs/<j>/measurements/load_duration`, `/scenarios/<i>/execution_legs/<j>/measurements/input_audio_duration`, `/scenarios/<i>/execution_legs/<j>/measurements/inference_duration`, `/scenarios/<i>/execution_legs/<j>/measurements/cancellation_latency`, `/scenarios/<i>/execution_legs/<j>/measurements/unload_duration`, `/scenarios/<i>/execution_legs/<j>/measurements/peak_memory`, `/scenarios/<i>/execution_legs/<j>/measurements/steady_memory`, `/scenarios/<i>/execution_legs/<j>/measurements/real_time_factor` in that order. A semantic defect reports the owning metric root or the registered lifecycle `iteration_number` child |
| `COMPARISON` | Only after all artifacts and measurements succeed and comparison presence/state coupling has already passed: canonical preimage/edit/count/exact-match rules, execution-set binding, and comparison-internal digest relations. It never owns comparison field applicability/state, outcome coupling, or an artifact-to-local-comparison copied field already owned by `EVIDENCE-ARTIFACT` | S9 | `evidence.invalid_comparison` | `evidence comparison is invalid` | sole per-leg semantic pointer `/scenarios/<i>/execution_legs/<j>/comparison`; all local comparison preimage/edit/count/digest defects intentionally share this pointer |
| `RES-CANONICAL` | Checked exact-size arithmetic, production canonical-output ceiling, bounded sort-view allocation, or the canonical writer's one `try_reserve` during reserialization; every failure occurs before any output prefix | S10 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/$resource` |
| `CANONICAL-BYTES` | Parse then serialize byte equality | S10 | `evidence.noncanonical_json` | `evidence JSON bytes are not canonical` | `/` |
| `RES-CROSS-DOCUMENT` | Fixture/policy input and retained-join collection maxima | S11 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/@fixtures/$resource`, `/@policies/$resource`, or `/$resource` |
| `PAIR-COVERAGE-DUPLICATE` | First subrow of the exclusive pair-coverage phase: duplicate fixture or policy collection key, including byte-identical duplicates. No later S11 row rechecks collection multiplicity | S11 | `evidence.duplicate_identity` | `evidence contains a duplicate identity` | `/@fixtures/$duplicate` or `/@policies/$duplicate` |
| `PAIR-COVERAGE` | Second subrow of the exclusive pair-coverage phase, only after duplicate-free collections: every referenced fixture/policy key has one collection member and every supplied member is referenced. It owns missing and extra members; no later row claims existence, multiplicity, or exact-one coverage | S11 | `evidence.invalid_fixture_reference` | `evidence fixture reference does not resolve` | Run-backed missing pointers use the S11 role/key/element coordinates, then fixed child ranks 0 fixture and 1 policy: scenario fixture `/scenarios/<i>/input/fixture_id`, scenario policy `/scenarios/<i>/input/expected_policy_sha256`; invocation fixture `/invocations/<i>/invocation/fixture_identity/fixture_id`, invocation policy `/invocations/<i>/invocation/fixture_identity/expected_policy_sha256`; normalized-artifact fixture `/evidence_artifacts/<i>/fixture_id`, normalized-artifact policy `/evidence_artifacts/<i>/policy_document_sha256`. Extra collection members use their own collection role/key/index and sole child rank 0: `/@fixtures/$cross_document` or `/@policies/$cross_document`. These written templates, not “first referring field,” are exhaustive |
| `FIXTURE-RESOLUTION` | Only after pair coverage passes, compare the already selected fixture/policy records with standalone or run-backed copies. This row exclusively owns fixture ID, version, media-content identity, and canonical expected-policy-ref agreement; it never owns collection existence/multiplicity or canonical document hashes | S11 | `evidence.invalid_fixture_reference` | `evidence fixture reference does not resolve` | standalone fixed ranks: `/@policy/fixture_id`, `/@policy/fixture_version`, `/@policy/fixture_content_sha256`, `/@fixture/expected_policy_ref`. Run-backed uses the S11 role/key/index first, then fixed child ranks: `/scenarios/<i>/input/fixture_id`, `/scenarios/<i>/input/fixture_version`, `/scenarios/<i>/input/content_sha256`; `/invocations/<i>/invocation/fixture_identity/fixture_id`, `/invocations/<i>/invocation/fixture_identity/fixture_version`, `/invocations/<i>/invocation/fixture_identity/content_sha256`; `/evidence_artifacts/<i>/fixture_id`, `/evidence_artifacts/<i>/fixture_version`, `/evidence_artifacts/<i>/fixture_content_sha256`; selected fixture `/@fixtures/<canonical-index>/expected_policy_ref` |
| `FIXTURE-DOCUMENT-HASH` | Only after resolution agreement passes, exact stored fixture-document and policy-document digests equal the canonical bytes of the already selected documents. It exclusively owns metadata-only source/rights/privacy/access substitution and every scenario, invocation, or normalized-artifact document-hash mismatch | S11 | `evidence.hash_mismatch` | `evidence digest does not match canonical content` | fixed listed child ranks: `/scenarios/<i>/input/fixture_document_sha256`, `/scenarios/<i>/input/expected_policy_sha256`, `/invocations/<i>/invocation/fixture_identity/fixture_document_sha256`, `/invocations/<i>/invocation/fixture_identity/expected_policy_sha256`, `/evidence_artifacts/<i>/fixture_document_sha256`, `/evidence_artifacts/<i>/policy_document_sha256` |
| `NORMALIZED-CROSS-REF` | Only after pair coverage, resolution agreement, and canonical document hashes pass, compare a normalized artifact or observed comparison with the resolved policy expectation/reference. This row exclusively owns structural-policy prohibition of normalized output or observed comparison; normalization-policy ID/revision, unit, and digest-encoding agreement; and comparison reference-content hash agreement. It never owns collection coverage, fixture ID/version/content/ref agreement, document hashes, run-local artifact bindings, or outcome applicability | S11 | `evidence.invalid_comparison` | `evidence comparison is invalid` | per canonical owning leg and resolved expectation: `structural` has one sole child, `/evidence_artifacts/<i>/kind` when an artifact is present, otherwise `/scenarios/<i>/execution_legs/<j>/comparison`. `reference_comparison` fixed child ranks are: 0 `/evidence_artifacts/<i>/normalization_policy_id` when an artifact is present, otherwise `/scenarios/<i>/execution_legs/<j>/comparison/normalization_policy_id`; 1 `/evidence_artifacts/<i>/normalization_policy_revision` or `/scenarios/<i>/execution_legs/<j>/comparison/normalization_policy_revision`; 2 `/evidence_artifacts/<i>/unit_kind` or `/scenarios/<i>/execution_legs/<j>/comparison/unit_kind`; 3 `/evidence_artifacts/<i>/digest_encoding` or `/scenarios/<i>/execution_legs/<j>/comparison/digest_encoding`; 4 always `/scenarios/<i>/execution_legs/<j>/comparison/reference_content_sha256`. Canonical leg/artifact order selects between records |
| `SCENARIO-FIXTURE-KIND` | After exact fixture resolution and document-hash agreement, every fixture-backed scenario uses one of the resolved fixture kinds allowed by the S9 Local Ownership and Total Order scenario/kind matrix | S11 | `evidence.invalid_scenario_input` | `evidence scenario input or setup is invalid` | `/scenarios/<i>/input` |
| `POLICY-FIXTURE` | Five-row expectation/assertion/reference matrix only after the four standalone pair-resolution fields or equivalent run-backed joins pass | S11 | `evidence.invalid_policy` | `evidence policy does not match its fixture` | standalone sole child rank 0 `/@policy/expectation`; run-backed uses the S11 policy-collection role, resolved `(fixture_id, fixture_version)` key, canonical policy index, and sole child rank 0 `/@policies/<canonical-index>/expectation` |
| `BUNDLE-ACCESS` | Run declared class covers exact joined fixture/policy classes | S11 | `evidence.invalid_privacy` | `evidence privacy or access classification is invalid` | `/access_class` |
| `RES-ARTIFACT-SOURCE-BINDING` | Opaque iterator collector item 4,097, collector/binding `try_reserve`, and bounded canonical binding-view allocation | S12 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/artifact_byte_sources/$resource` |
| `ARTIFACT-SOURCE-DUPLICATE` | Exact or case-fold source-key duplicate in the in-memory sequence | S12 | `evidence.duplicate_identity` | `evidence contains a duplicate identity` | `/artifact_byte_sources/$duplicate` |
| `ARTIFACT-SOURCE-COVERAGE` | Canonical expected/supplied source-key sets have a missing or extra member | S12 | `evidence.invalid_identity` | `evidence artifact byte-source coverage is invalid` | missing: `/evidence_artifacts/<i>/storage_key`; extra: `/artifact_byte_sources/$extra` |
| `RES-INDEX-PUBLICATION` | Bounded index validation or bound-publication construction allocation | S12 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/$resource` |
| `INDEX-RUN-ID` | Index and bundle run IDs agree | S12 | `evidence.invalid_identity` | `evidence index binding is invalid` | `/run_id` |
| `INDEX-RUN-HASH` | Index hash equals bundle canonical run hash | S12 | `evidence.hash_mismatch` | `evidence digest does not match canonical content` | `/run_document_sha256` |
| `INDEX-STORAGE` | Index storage ref is exact derived run location | S12 | `evidence.invalid_portable_ref` | `evidence portable reference is invalid` | `/run_storage_ref` |
| `INDEX-TIME` | Index and run timestamp agree | S12 | `evidence.invalid_identity` | `evidence index binding is invalid` | `/recorded_at_unix_ms` |
| `INDEX-ACCESS` | Index and bundle run access class agree | S12 | `evidence.invalid_privacy` | `evidence privacy or access classification is invalid` | `/access_class` |
| `RES-EXPORT` | Export-set and each approval-context set maximum; checked full-v1-envelope size arithmetic; `MAX_VALIDATED_EXPORT_CANONICAL_BYTES`; or the export writer's one `try_reserve`; every failure occurs before any output prefix | S13 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/$resource` |
| `EXPORT-SET` | Non-empty typed membership, canonical key order, and no duplicate fixture/run identity, including bundle/index-validated aliases | S13 | `evidence.duplicate_identity` | `evidence contains a duplicate identity` | `/$duplicate` |
| `EXPORT-CLASS-PRIVACY` | All exact joined classes repository-safe and privacy public | S13 | `evidence.export_forbidden` | `evidence is not approved for repository-safe export` | first access/privacy field in canonical document/key/element order, then owning-cell field order |
| `EXPORT-RIGHTS-NOTICE` | Rights approved, non-placeholder license, notice accepted, exact authenticated owner/record tuples | S13 | `evidence.export_forbidden` | `evidence is not approved for repository-safe export` | first rights/notice field in canonical document/key/element order, then owning-cell field order |
| `EXPORT-DIGEST` | Exact authority/review/fixture/policy/owner/role/digest tuple | S13 | `evidence.export_forbidden` | `evidence is not approved for repository-safe export` | first transcript-derived digest field in canonical document/key/element order, then owning-cell field order |
| `RECORDED-ARTIFACT-REFERENCE` | `DurablePublishedRun::select_recorded_artifact` receives a validated storage key that is not a member of that run's owned canonical evidence-artifact table | S14 | `evidence.invalid_identity` | `evidence recorded artifact reference does not resolve` | `/evidence_artifacts/$cross_document` |
| `STORAGE-UNSUPPORTED` | The selected sealed capability profile cannot prove one of its own exhaustive primitives: publication requires the private/stable local root, handle-relative safety, gate/crash-release lease, secure RNG, create/write, bounded temp recovery, non-replacing same-volume rename, and file/reopened-child/parent durability; read requires the private/stable local root, handle-relative reopen/open/read/stat, type/security/identity/hash verification, gate/crash-release read lease, and `NoContractMutation`, but never RNG/create/write/temp/recovery/rename/sync/durability. A primitive owned only by the other non-convertible profile is not probed and cannot select this row. Atomic sink commit lacking sealed `Committed` or `FailedNoVisibility`, any sink unable to prove zero residual bytes after abort/early-drop/`FailedNoVisibility`, gate-registry sticky poison, and commit-index `Unsupported` are included. Every Windows Phase 2 production `EvidencePublishCapability` construction is unconditionally this row before any storage operation because directory-entry durability is unproven; Windows read capability remains independently constructible when and only when its read profile passes. Ambient atime/last-access and optional no-atime hints never select this row | S14 | `evidence.storage_unsupported` | `evidence storage operation is unsupported` | `/$storage` |
| `RES-STORAGE-ROOT-GATES` | For publication, durable reopen, or recorded-content verification, a new distinct root would occupy live-or-poisoned slot 65, or the bounded root-identity table insertion `try_reserve` fails after expired healthy entries are removed; lookup of the same poisoned identity already selected `STORAGE-UNSUPPORTED` | S14 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/$storage/$resource` |
| `STORAGE-BUSY` | For publication, durable reopen, or recorded-content verification, the qualified nonblocking process-global root gate is held; a read-only Windows sealed lock-leaf reopen reports exact `STATUS_SHARING_VIOLATION`; or the one-shot OS lease reports only POSIX `F_SETLK` `EACCES` or `EAGAIN` or Windows `ERROR_LOCK_VIOLATION`. POSIX open-time `EACCES` is not contention, and no broader-access/share retry is permitted | S14 | `evidence.storage_busy` | `evidence storage recorder is busy` | fixed ranks: process gate `/$storage`; sealed lock-leaf share `/@storage/locks/recorder.lock`; acquired OS lease `/$storage` |
| `RES-STORAGE-TEMP` | The first or collection `tmp/v1` enumeration observes non-structural direct entry 4,097 before grammar classification, or the bounded matching-name collection/sort `try_reserve` fails; iterator consumption stops and no entry is validated, deleted, synchronized, named, or logged | S14 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/$storage/$resource` |
| `STORAGE-UNSAFE-PATH` | At every initial, current, or final successful safety observation, publication, durable reopen, or recorded-content verification observes on a root/global ancestor, lock chain, bounded recovery temp, or an artifact/run/index object-local parent or leaf--during create collision-reopen, exact reopen, durable reopen, recorded read, candidate-temp, collision-final, or post-rename-final handling--a link, forbidden hard-link count, reparse, mount/cross-volume escape, wrong type/owner, or non-private mode/ACL. A current value that independently violates any safety predicate remains this row even when the same handle or entry was safe earlier. The commit-index probe's `PresentUnsafe` outcome is included. Only a repeated fixed-security value that differs while every current safety predicate still passes is excluded and belongs to `STORAGE-INTEGRITY` | S14 | `evidence.storage_unsafe_path` | `evidence storage path is unsafe` | fixed object/status ranks: artifact parent segments shallow-to-deep, artifact leaf, artifact candidate/collision/post-rename handles -> `/evidence_artifacts/<i>/storage_key`; run parent segments, run leaf, run candidate/collision/post-rename handles -> `/run_storage_ref`; index parent segments, index leaf, index candidate/collision/post-rename handles -> `/run_storage_ref`; read-only lock chain/leaf -> `/@storage/locks/recorder.lock`; recovery matching temp or `tmp/v1` parent -> `/@storage/tmp/v1`; root/global ancestor -> `/$storage` |
| `STORAGE-TEMP-UNKNOWN` | Either bounded `tmp/v1` enumeration reaches EOF within 4,096 direct entries and observed at least one nonmatching name; this row runs before matching-entry validation or cleanup and requires zero deletion/sync/name output | S14 | `evidence.storage_integrity` | `evidence stored bytes failed integrity verification` | `/@storage/tmp/v1` |
| `RES-STORAGE-ARTIFACT-BYTES` | The publication candidate-source constant-memory read observes per-artifact or checked aggregate actual bytes `MAX + 1`, before EOF size/hash comparison; a committed read-branch artifact beyond its declared/schema ceiling is integrity instead | S14 | `evidence.resource_limit` | `evidence exceeds a schema-v1 resource limit` | `/evidence_artifacts/<i>/size_bytes` |
| `STORAGE-INTEGRITY` | Commit-index probe outcome `PresentMalformed`, `PresentOversized`, `PresentSelfOrBindingInvalid`, or its publication-specific `PresentUnreadable`; that initial closed classifier maps permission denial, open/non-`Interrupted` read failure, first `fstat`/handle-information failure, exhaustion of `MAX_COMMIT_INDEX_READ_CALLS` before EOF or byte 65,537, or any other inability to establish complete bounded index bytes to `PresentUnreadable`, terminates before mutation, and never enters the repeated-observation unavailable rule. A positive short read is progress and is never itself a failure. Other members are EOF-within-limit candidate-source size/hash mismatch; a candidate temp's exact read-only reopen observes a safe file-identity or byte/canonical mismatch after the write-only handle was synchronized and closed; any committed artifact/run/index object-local parent or leaf is safely missing; a successfully read stored artifact/run/index exceeds its ceiling or fails parser/canonical/self-binding/byte/size/hash verification; either read-only entrypoint observes exact safe not-found for the required existing `locks` directory or `recorder.lock` leaf; `DurableRunOpen` successfully reads but observes a non-exact index/run/member or artifact size/hash failure; or recorded-content verification successfully reads but observes short/extra/oversized/non-exact index/run or source size/hash/stable-handle-identity/fixed-security-field drift before sink commit, provided every repeated current safety value still satisfies every safety predicate. A repeated observation that now establishes an unsafe predicate remains `STORAGE-UNSAFE-PATH`; durable/recorded parent/leaf permission, transient, open, metadata-read, or byte-read I/O is excluded and belongs to `STORAGE-UNAVAILABLE` | S14 | `evidence.storage_integrity` | `evidence stored bytes failed integrity verification` | fixed object/status ranks: artifact safely missing parent/leaf, artifact candidate-temp safe identity/content mismatch, or successfully read stored artifact content/safe-fixed-field failure -> `/evidence_artifacts/<i>/storage_key`; run safely missing parent/leaf or successfully read stored run parse/canonical/self/hash failure -> `/run_storage_ref`; index safely missing parent/leaf, publication commit-index malformed/oversized/self-binding/unreadable outcome, or successfully read stored index parse/canonical/self/hash failure -> `/run_storage_ref`; read-only exact-safe-missing lock chain/leaf -> `/@storage/locks/recorder.lock`; other root/global integrity -> `/$storage` |
| `STORAGE-CONFLICT` | On the publication branch only: commit-index probe outcome `PresentValidAlternate`; or, only after `Absent` constructed `NoExactCommitMarker`, a safely opened and internally valid immutable artifact, run, or index final at the candidate identity has different candidate bytes during collision/no-replace reinspection and is not committed corruption. `ExactCommitMarker` and every exact-canonical verification path are excluded: any different candidate-bound artifact/run/index there is `STORAGE-INTEGRITY`. No Phase 2 object-local conflict falls through to a root pointer, and schema v1 declares no separate root/global conflict candidate | S14 | `evidence.storage_conflict` | `evidence storage destination conflicts` | fixed object/status ranks: `NoExactCommitMarker` artifact valid-different collision -> `/evidence_artifacts/<i>/storage_key`; `NoExactCommitMarker` run valid-different collision -> `/run_storage_ref`; index commit-probe `PresentValidAlternate` or `NoExactCommitMarker` index valid-different/no-replace collision -> `/run_storage_ref`. `/$storage` is reserved only for a separately registered future root/global conflict and is unreachable from this closed row |
| `STORAGE-UNAVAILABLE` | Qualified runtime failure not owned above: publication secure-RNG/temp collision/source/read/write/delete/cleanup I/O; publication artifact/run/index object-local parent or leaf create, create-collision reopen, or exact-marker reopen permission/transient/I/O; candidate-temp writer close or exact read-only reopen/read/consuming-close before rename; collision-state temp/final read-only open/read/close after a no-replace collision; and new final read-only open/read/close after a successful rename. It also owns every durable/recorded read object-local parent or leaf permission, transient, open, metadata-read, byte-read, `fstat`, or equivalent handle-information I/O failure after qualification; a failed observation establishes no safety or drift fact. For any site-specific classifier that already completed an initial successful safety observation, it owns a later repeated/current/final metadata or handle-information I/O failure. The publication `CommitIndexProbe` initial existence/bytes classifier is explicitly excluded: its permission/open/read/`fstat`/handle-information/incomplete-byte failures are `PresentUnreadable` under `STORAGE-INTEGRITY`, never unavailable. This row also owns a read-only lock-chain reopen permission/transient/I/O failure outside exact not-found, unsafe-path, unsupported, and busy/share outcomes; any one-shot lease acquire failure outside the exact busy set (`EINTR`, `ENOLCK`, other POSIX I/O, or Windows non-contention); explicit unlock/lease-handle-close failure; provisional transactional-sink write/finalize; or atomic visibility commit `FailedNoVisibility`. A candidate sealed-handle consuming-close failure occurs only before rename, performs zero final-namespace mutation, and is never retried. A collision-state failure has zero successful rename and terminates before any later object/index. A post-rename final-handle failure leaves an uncommitted immutable orphan, stops before generic current-temp reopen/delete/cleanup, every parent barrier, later objects, and index, and recovers only through a later exact-object-reuse call. Generic current-temp cleanup is owned only while the state still contains a named temp. With no earlier primary, lease release points to the lock sentinel; with an earlier primary it cannot replace that error and instead sticky-poisons the root. The spike-only Windows setup-close case retains its lock pointer but is unreachable from Phase 2 production publication | S14 | `evidence.storage_unavailable` | `evidence storage operation is unavailable` | fixed operation/object ranks: read-only lock-chain reopen or lease/setup close -> `/@storage/locks/recorder.lock`; for each canonical artifact, publication parent create/collision-reopen/exact-marker-reopen shallow-to-deep, leaf create/reopen, source, sink/content/atomic commit, secure-RNG/name collision, candidate/collision/post-rename lifecycle, plus durable/recorded parent/leaf permission/open/metadata-read/byte-read I/O -> `/evidence_artifacts/<i>/storage_key`; run publication parent/leaf and candidate lifecycle plus durable/recorded parent/leaf permission/open/metadata-read/byte-read I/O -> `/run_storage_ref`; index publication parent/leaf and candidate lifecycle plus durable/recorded parent/leaf permission/open/metadata-read/byte-read I/O -> `/run_storage_ref`; bounded stale-temp enumeration/pass-one/delete/cleanup -> `/@storage/tmp/v1`; acquired-lease or root/global I/O -> `/$storage`. Parent-chain depth and actual operation order break ties before the shared public pointer |
| `STORAGE-DURABILITY` | On a qualified Linux/macOS publication branch, a supported child/parent barrier in any create-success, collision-reopen, exact reopen-only, temp/final flush, temp-source-parent, destination-parent, cleanup-parent, or existing-final resynchronization step fails. A post-rename final-handle failure terminates before every source/destination/current-temp-cleanup parent barrier and cannot reach this row. Windows publication cannot reach this row in Phase 2 | S14 | `evidence.storage_durability` | `evidence storage durability requirement failed` | artifact candidate temp/final/object-local parent barrier `/evidence_artifacts/<i>/storage_key`; run candidate temp/final/object-local parent barrier `/run_storage_ref`; index candidate same barriers `/run_storage_ref`; stale-temp recovery or cleanup `tmp/v1` barrier `/@storage/tmp/v1`; any other root/lock/global directory barrier `/$storage` |

The closed code vocabulary is below. Its presentation order has no validation
semantics; only stage/total-key selection and the owning registry row determine
priority.

```text
evidence.resource_limit
evidence.invalid_json
evidence.invalid_root
evidence.missing_header
evidence.wrong_document_kind
evidence.unsupported_schema
evidence.mixed_layers
evidence.prohibited_field
evidence.unknown_field
evidence.missing_field
evidence.invalid_type
evidence.invalid_value
evidence.invalid_identity
evidence.invalid_portable_ref
evidence.invalid_observation
evidence.invalid_measurement
evidence.invalid_scenario_input
evidence.invalid_provenance
evidence.invalid_privacy
evidence.invalid_fixture_reference
evidence.invalid_policy
evidence.invalid_comparison
evidence.duplicate_identity
evidence.identity_conflict
evidence.noncanonical_json
evidence.hash_mismatch
evidence.export_forbidden
evidence.storage_unsupported
evidence.storage_busy
evidence.storage_unsafe_path
evidence.storage_integrity
evidence.storage_conflict
evidence.storage_unavailable
evidence.storage_durability
```

These are exactly the 34 distinct codes in the registry. Tests extract both sets and
require equality; there is no undocumented code. A single code may deliberately have
different fixed summaries at different rows, so the row—not a global code map—is the
summary authority.

The recursive prohibited-key set is exactly `pass`, `fail`, `threshold`, `verdict`,
`supported`, `certified`, `production_ready`, `raw_command`, `raw_arguments`,
`environment_variable`, `environment_variables`, `environment_value`, `raw_log`,
`transcript`, `prompt`, and `message`. A legal typed `environment` object is not
prohibited.

## S9 Local Ownership and Total Order

After the ordinary S9 rows through `RUN-GRAPH` pass, every local scenario candidate
uses:

```text
(scenario_rank, scope_rank, leg_rank_or_zero, pointer_rank)
```

The validator completes all scopes for scenario 0 before any scope for scenario 1.
A0/A1/A3 use leg rank zero; A2/A4 use the actual leg index.

1. `SCENARIO-A0-INTRINSIC` validates scenario/input semantics and only setup facts
   independent of a leg: setup tag/matrix, corrupt original-versus-mutated digest, and
   lifecycle count/cardinality. It owns no primitive, metric, sample-order, or pool
   semantic.
2. `SCENARIO-A1-TOPOLOGY` validates exact leg count and ordered primary/fallback/recovery
   roles. A cardinality/role failure always uses the collection pointer and never a
   fabricated leg.
3. `SCENARIO-A2-EDGE` scans actual legs and alone resolves each `invocation_id`,
   including a ghost. It constructs a private `ResolvedPrimaryInvocation` for A3.
   `IDENTITY-LOCAL` must not read this field.
4. `SCENARIO-A3-PRIMARY-SETUP` consumes that resolved primary to validate corrupt-target
   membership and the OOM input budget's declared pool binding.
5. `SCENARIO-A4-LEG` owns second use of an invocation, exact fixture/policy propagation,
   and all remaining same-leg and cross-leg CPU-fallback/crash-recovery relations.

Only after A0–A4 pass for every scenario does
`SCENARIO-INVOCATION-ORPHAN` scan canonical invocations for the first zero-reference
member. It alone owns that sweep. Then, in strict global order:

```text
OBSERVATION-OUTCOME
→ EVIDENCE-ARTIFACT
→ MEASUREMENT
→ COMPARISON
```

`OBSERVATION-OUTCOME` owns outcome state/reason, kind/category/termination, and all
measurement/lifecycle/comparison/exactly-matched-artifact presence-state coupling. A
coupling mismatch always reports the enabling leg `/outcome`, even if a dependent field
supplied the counterexample. It never inspects a payload. Later rows never reread the
outcome.

For normalized artifacts, the observation row may form a non-error candidate only from
an exact `(scenario, attempt_number, leg_kind, invocation_id)` match. Zero match creates
no observation error. `EVIDENCE-ARTIFACT` later checks `invocation_id`, `scenario`,
`attempt_number`, `leg_kind`, duplicate leg owner, and the remaining local copies in the
registry order. S11 retains all external fixture/policy ownership.

### Leg topology, binding, and observation coupling

Every ordinary scenario has exactly one `primary` leg. `cpu_fallback` has exactly two
ordered, distinct invocation IDs: `primary`, then `fallback`. The primary targets a
declared accelerator and has observed `failed` or `terminated`; the fallback targets
CPU and remains tri-state. Both invocation fixtures/policy hashes are byte-equal (or
both are `none`) and their `LogicalModelIdentity` values are exactly equal. Runtime,
conversion, execution artifact including format/quantization, implementation ID,
subject ID, command template/revision, pool, and typed options may differ. No smaller-
model relation is representable.

`crash_recovery` has exactly two ordered, distinct invocation IDs: `primary`, then
`recovery`. The primary is observed `terminated`; recovery remains tri-state. Both
invocations have byte-equal subject, fixture, target, command template/revision, and
options. The new invocation ID is the explicit restart-attempt identity; no restart
boolean exists. Every invocation fixture is exactly the scenario input, including both
document hashes, and a `none` input requires a `none` invocation fixture.

Observation coupling is exhaustive:

- for outcome `not_attempted(reason)`, every applicable leg measurement and comparison
  is `not_attempted` with the same reason, and every inapplicable field is
  `not_attempted/not_applicable`;
- for outcome `unavailable(reason)`, an applicable leg measurement/comparison is either
  `unavailable` with the same reason or `not_attempted/not_applicable`; none is
  `observed`;
- an observed failed/terminated leg may retain actually observed partial applicable
  measurements, but only an observed `completed` leg may own an observed comparison or
  an exactly tuple-matched normalized-output artifact; and
- lifecycle observations couple to the repeated-lifecycle primary under the same
  rules. Every inapplicable measurement is `not_attempted/not_applicable`.

The comparison/artifact exception is further limited to the exact comparison matrix
below. Any state mismatch reports the owning leg's `/outcome` and stops before payload
validation. Zero-match artifact tuples create no observation candidate; their identity
failure belongs to `EVIDENCE-ARTIFACT`.

### Observed outcome matrix

A blank category is forbidden. `build_failed` is acquisition-only and never legal in a
scenario leg.

| Scenario/leg | Outcome kinds | `failed` categories | `terminated` categories |
|---|---|---|---|
| `probe` primary | `completed`, `failed`, `terminated` | `unsupported_operation`, `runtime_error`, `measurement_failed`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `validate` primary | `completed`, `failed`, `terminated` | `artifact_invalid`, `artifact_missing`, `unsupported_operation`, `runtime_error`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `load` primary | `completed`, `failed`, `terminated` | `artifact_invalid`, `artifact_missing`, `load_failed`, `out_of_memory`, `unsupported_operation`, `runtime_error`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |
| `infer`/`stream`/`long_audio` primary | `completed`, `failed`, `terminated` | `input_rejected`, `load_failed`, `out_of_memory`, `unsupported_operation`, `runtime_error`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |
| `cancel` primary | `completed`, `cancelled`, `failed`, `terminated` | `input_rejected`, `cancellation_failed`, `unsupported_operation`, `runtime_error`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `metrics` primary | `completed`, `failed`, `terminated` | `unsupported_operation`, `runtime_error`, `measurement_failed`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `unload` primary | `completed`, `failed`, `terminated` | `unsupported_operation`, `runtime_error`, `measurement_failed`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `invalid_media` primary | `completed`, `failed`, `terminated` | `input_rejected`, `unsupported_operation`, `runtime_error`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `oom_simulation` primary | `completed`, `failed`, `terminated` | `out_of_memory`, `runtime_error`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |
| `corrupt_model` primary | `completed`, `failed`, `terminated` | `artifact_invalid`, `load_failed`, `runtime_error`, `timeout` | `runtime_error`, `runner_crash`, `timeout` |
| `repeated_load_unload` primary | `completed`, `failed`, `terminated` | `load_failed`, `out_of_memory`, `runtime_error`, `measurement_failed`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |
| `cpu_fallback` primary | `failed`, `terminated` | `unsupported_operation`, `load_failed`, `out_of_memory`, `runtime_error`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |
| `cpu_fallback` fallback | `completed`, `failed`, `terminated` | `artifact_invalid`, `artifact_missing`, `load_failed`, `out_of_memory`, `unsupported_operation`, `runtime_error`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |
| `crash_recovery` primary | `terminated` | — | `runner_crash`, `runtime_error`, `timeout` |
| `crash_recovery` recovery | `completed`, `failed`, `terminated` | `artifact_invalid`, `artifact_missing`, `load_failed`, `out_of_memory`, `unsupported_operation`, `runtime_error`, `timeout` | `out_of_memory`, `runtime_error`, `runner_crash`, `timeout` |

### Measurement coordinate

`measurement_group_rank` precedes every owner index:

1. canonical acquisitions: child 0 `clean_build_duration` for source/generated only,
   then child 1 `bundle_size` for every variant;
2. canonical memory pools: child 0 `installed`, child 1 `usable`; if both are observed,
   `usable > installed` reports `usable`;
3. canonical scenarios: setup budget; lifecycle samples; then legs.

At lifecycle sample zero-based index `n`, `0 <= n < iteration_count`, the expected wire
value is `iteration_number == n + 1`. The smallest failing `n` wins. Same-sample child
ranks are:

```text
0  /scenarios/<i>/setup/iteration_samples/<n>/iteration_number
1  /scenarios/<i>/setup/iteration_samples/<n>/post_load_memory
2  /scenarios/<i>/setup/iteration_samples/<n>/post_unload_memory
```

After lifecycle samples, leg metrics use declaration order:

```text
cold_start_duration
load_duration
input_audio_duration
inference_duration
cancellation_latency
unload_duration
peak_memory
steady_memory
real_time_factor
```

Known vocabulary used by the wrong metric, checked numeric relations, sample order,
memory domain, and target-pool equality are `evidence.invalid_measurement`. Missing,
wrong kind/null, unknown vocabulary/range/lexical errors remain S5, S6, and S7.
Measurement applicability remains observation coupling; acquisition applicability
remains provenance.

The field catalog and numeric ranges are closed:

| Field | Owner | Exact observed value | Range/domain |
|---|---|---|---|
| `clean_build_duration` | source/generated acquisition | `Milliseconds` | JSON-safe, zero allowed |
| `bundle_size` | every acquisition | `ByteCount` | `1..=9_007_199_254_740_991` |
| `cold_start_duration` | leg measurements | `Milliseconds` | JSON-safe |
| `load_duration` | leg measurements | `Milliseconds` | JSON-safe |
| `input_audio_duration` | leg measurements | `Milliseconds` | `1..=9_007_199_254_740_991` |
| `inference_duration` | leg measurements | `Milliseconds` | JSON-safe |
| `cancellation_latency` | leg measurements | `Milliseconds` | JSON-safe |
| `unload_duration` | leg measurements | `Milliseconds` | JSON-safe |
| `installed`, `usable` | memory pool | `ByteCount` | JSON-safe; `usable <= installed` when both observed |
| `budget` | OOM setup | `PoolMemoryBytes` | JSON-safe; primary target pool/domain |
| lifecycle post-load/post-unload | lifecycle sample | `PoolMemoryBytes` | JSON-safe; primary target pool/domain |
| `peak_memory`, `steady_memory` | leg measurements | `PoolMemoryBytes` | JSON-safe; owning leg target pool/domain |
| `real_time_factor` | leg measurements | `RealTimeFactor` | numerator JSON-safe; denominator `1..=9_007_199_254_740_991` |

`Milliseconds`, `ByteCount`, `PoolMemoryBytes`, and `RealTimeFactor` require respectively
`milliseconds`, `bytes`, `bytes`, and `runtime_ms_per_audio_ms`. The global vocabulary
is S7; a known unit on the wrong shape is MEASUREMENT. `method_id` is opaque
`SafeReferenceId` provenance only: no catalog, compatibility, equality, support,
quality, or verdict inference exists.

Per-leg applicability is exact. Cold start is applicable only to `probe`/`load`
primary and the primary of `cpu_fallback`/`crash_recovery`; load duration to
`load`/`repeated_load_unload` and fallback/recovery; input-audio duration, inference
duration, and RTF to fixture-backed `infer`/`stream`/`cancel`/`long_audio` primary and
fixture-backed fallback/recovery; cancellation latency only to `cancel` primary;
unload duration only to `unload`/`repeated_load_unload` or recovery. Peak and steady
memory are applicable to any executed leg. Lifecycle memory exists only in lifecycle
samples, never in `ScenarioMeasurements`.

### Threshold-free comparison semantics

An observed comparison is legal only on a completed fixture-backed primary of `infer`,
`stream`, or `long_audio`, the completed fallback of `cpu_fallback`, or the completed
recovery of `crash_recovery`. Every other leg/location and every `none` input uses
`not_attempted/not_applicable`. The same location/outcome rule governs an exactly
tuple-matched normalized-output artifact.

The reference and hypothesis hashes cover the exact canonical normalized string-array
preimage. Policy and comparison agree byte-for-byte on normalization ID and revision,
unit, digest kind, and encoding version. The selected execution-set digest equals the
owning leg's invocation/subject selected-set digest. With checked integer arithmetic:

```text
deletion_count + substitution_count <= reference_unit_count
insertion_count + substitution_count <= hypothesis_unit_count
reference_unit_count - deletion_count
  == hypothesis_unit_count - insertion_count
```

`exact_match = true` requires equal content hashes, equal unit counts, and zero
insertions/deletions/substitutions. `exact_match = false` requires different content
hashes and at least one non-zero edit count; unequal unit counts alone are insufficient.
No error rate, score, tolerance, threshold, pass/fail, or quality conclusion exists.

## S11 Cross-Document Contract

`validate_policy_fixture` receives two already locally valid documents and checks:

```text
fixture_id                       /@policy/fixture_id
fixture_version                  /@policy/fixture_version
fixture_content_sha256           /@policy/fixture_content_sha256
canonical expected_policy_ref    /@fixture/expected_policy_ref
expectation matrix               /@policy/expectation
```

The first four use `evidence.invalid_fixture_reference`; the last uses
`evidence.invalid_policy`. This order is not lexicographic.

Run-backed `validate_run_references` uses:

```text
(
  s11_phase_rank / registry_row_rank,
  document_role_rank,
  canonical_collection_key,
  element_or_canonical_index,
  owning_cell_child_rank,
)
```

Phase/row always dominates document, key, element, and child:

```text
resource
→ fixture/policy collection duplicate
→ missing/extra pair coverage
→ fixture identity/version/content/ref agreement
→ canonical fixture/policy document hash
→ normalized expectation/reference semantics
→ scenario fixture kind
→ policy-fixture expectation
→ bundle access join
```

Document roles are fixture collection, policy collection, run scenario/input, run
invocation, run owning-leg/artifact semantics, and bundle root. A normalized artifact
and comparison for one leg share the owning-leg role so the registry's artifact-first
child rank is authoritative rather than their textual `/evidence_artifacts` versus
`/scenarios` prefixes. Only when the entire registered key is equal and no finer rank
exists may ordinary pointer text break the final tie.

Pair coverage alone owns duplicate, missing, extra, and exact-one collection facts.
After duplicate-free coverage, the six missing-reference pointers are literal:

| Referring owner | Missing fixture | Missing policy |
|---|---|---|
| scenario | `/scenarios/<i>/input/fixture_id` | `/scenarios/<i>/input/expected_policy_sha256` |
| invocation | `/invocations/<i>/invocation/fixture_identity/fixture_id` | `/invocations/<i>/invocation/fixture_identity/expected_policy_sha256` |
| normalized artifact | `/evidence_artifacts/<i>/fixture_id` | `/evidence_artifacts/<i>/policy_document_sha256` |

Extras use `/@fixtures/$cross_document` or `/@policies/$cross_document`. After coverage,
resolution owns only ID/version/media-content/canonical-ref agreement. Then document
hash owns every metadata-only source/rights/privacy/access substitution. Only then may
normalized semantics inspect structural prohibition, normalization ID/revision, unit,
encoding, and comparison reference digest. Run-local artifact copies stay S9-owned.

The run-backed selected fixture pointer is
`/@fixtures/<canonical-index>/expected_policy_ref`; selected policy expectation is
`/@policies/<canonical-index>/expectation`. Canonical indices are assigned after key
sorting and never embed a caller key.

## S12 Source, Index, and Publication Preparation

`ArtifactByteSources::try_from_iter` calls `next` at most 4,097 times and checks item
4,097 before retention. At most 4,096 items are retained through fallible allocation.
Only after count/resource success does it sort and reject exact or folded storage-key
duplicates. Binding compares canonical expected and supplied keys: first missing
expected key wins at its artifact `storage_key`; only if none is missing may an extra
source win at `/artifact_byte_sources/$extra`.

`IndexEntryDocument` contains exactly:

```text
schema_version, document_kind, run_id, run_document_sha256, run_storage_ref,
recorded_at_unix_ms, access_class
```

`validate_index_run` consumes a `ReferenceValidatedRunBundle` and checks those five
bindings in registry order. `prepare_publication` instead consumes `ArtifactBoundRun`,
derives the index and canonical bytes internally, and returns opaque
`ValidatedRunPublication`; no caller-editable index crosses that boundary. The run has
no self-hash; its index stores the canonical run SHA-256.

## S14 Storage Contract

The contract crate validates storage identities and typestate but performs no
filesystem I/O. A future adapter receives an already-open root capability supplied by
trusted owner configuration and proven outside every repository/worktree. The root's
host path, OS identity, volume, ownership, and ACL never enter wire bytes, hashes,
errors, or logs.

The namespace is exact:

```text
locks/recorder.lock
tmp/v1/ni-tmp-v1-<32-lowercase-hex>.partial
runs/<run-id>/artifacts/<storage-key>
runs/<run-id>/run.json
index/<run-id>/entry.json
```

Resolution is handle-relative from retained parent capabilities. CWD, string-path
fallback, `canonicalize`-then-open, a second root, caller-selected temp names, and
caller-selected final paths are forbidden.

### Sealed capability profiles

`EvidencePublishCapability` and `EvidenceReadCapability` are distinct exhaustive,
sealed, non-`Clone`, non-convertible profiles. They have no `From`, `Into`, `AsRef`,
`Deref`, inheritance, downcast, common optional-feature supertype, or constructor cast.
Qualifying one neither probes nor partially satisfies the other.

The publication constructor first executes the unconditional Windows platform gate.
Only a non-Windows branch may perform the read-only publish-profile/root qualification;
only after that qualification succeeds may the publication call acquire the process
root gate. Capability construction neither creates nor reopens `locks`. All lock-chain
creation/reopen, verification, barriers, sealing, and lease operations are later
states under the acquired process gate, in the single order fixed by Publication state
machine.

Publication requires:

- private stable local root and handle-relative no-follow/type/owner/ACL/mount/volume
  checks;
- bounded process gate and crash-released exclusive OS lease;
- secure RNG, private create and write, create-or-verify and collision reopen;
- bounded temp recovery;
- same-volume no-replace rename; and
- supported file, reopened-child-directory, and parent-directory durability barriers.

Read requires only:

- private stable local root and root-relative no-follow reopen/open/read/stat;
- type/link/owner/private-ACL/mount/volume/stable-identity checks;
- bounded process gate and crash-released read lease;
- bounded canonical/hash/content verification; and
- the exact sealed read-handle surface plus `NoContractMutation`.

Read does not request or probe RNG, create, write, temp/recovery, rename/replace, sync,
or durability. Absence of a selected-profile primitive is
`evidence.storage_unsupported` at `/$storage`; absence of a primitive owned only by the
other profile is irrelevant. A successful observation of an unsafe root is
`storage_unsafe_path`; an otherwise qualified runtime I/O failure is unavailable.

For either profile, every POSIX root and owned child must be owned by the configured
effective UID, have zero group/other permission bits, and have no ACL grant to another
principal. Every Windows root and owned child must be owned by the configured service
identity and have a protected DACL granting access only to that identity and
LocalSystem. These predicates are exact qualification inputs, not adapter policy
choices; a successful observation that violates one is `storage_unsafe_path`.

`NoContractMutation` prohibits contract-issued create, `mkdir`, write, truncate,
metadata mutation, delete, rename, replace, repair, recovery, sync, durability, or
publication on the source root. It is not a physical-zero-write promise: ambient
atime, last-access, endpoint-security, and audit metadata are inside the owner-controlled
OS/root boundary and outside canonical evidence.

### OS publication semantics

Linux publication freezes:

```text
mkdirat(parent_fd, segment, 0700)
openat2(parent_fd, ..., O_DIRECTORY | O_CLOEXEC,
        RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS |
        RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV)
temp create: O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, mode 0600
temp/final compare: O_RDONLY | O_NOFOLLOW | O_CLOEXEC
renameat2(source_dir_fd, ..., destination_dir_fd, ..., RENAME_NOREPLACE)
fsync(reopened_child_fd), then fsync(parent_fd)
```

macOS publication freezes:

```text
mkdirat(parent_fd, segment, 0700)
openat(parent_fd, segment, O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
fstat + mount + ACL verification
temp create: O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, mode 0600
temp/final compare: O_RDONLY | O_NOFOLLOW | O_CLOEXEC
renameatx_np(source_dir_fd, ..., destination_dir_fd, ..., RENAME_EXCL)
fsync(reopened_child_fd), then fsync(parent_fd)
```

For both, create-or-verify is one closed transition: create from the verified parent;
on success or exact `EEXIST`/collision, reopen the child from that same parent; verify
directory/type/link/owner/private permissions/volume; then execute child and parent
barriers before returning the child capability. An existing child never skips either
barrier. Unsupported semantics fail qualification; create/reopen I/O is unavailable;
unsafe facts are unsafe-path; qualified barrier failure is durability.

Windows Phase 2 production publication is unconditionally unsupported at `/$storage`
before lock open, root mutation, temp recovery, source read, or any publication call.
Neither a successful rename nor `FlushFileBuffers` changes this result. Microsoft
[Directory Handles](https://learn.microsoft.com/en-us/windows/win32/fileio/obtaining-a-handle-to-a-directory)
does not establish a directory-entry durability transaction;
[`FlushFileBuffers`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers)
does not specify durable child/parent directory entries; and the former
`FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT` claim is prohibited under the
[`NtCreateFile`](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)
option rules. Windows read remains independently qualifiable.

### Root gate and lease lifecycle

The root registry key is the verified root's Unix device/inode or Windows volume/file
ID. It is process-private and never emitted. Under one mutex, acquisition removes
expired healthy weak slots, resolves an existing identity first, then reserves a new
slot. A live same-root gate is busy; new root 65 or `try_reserve(1)` failure is resource.
A clean final release clears the slot and increments its generation. Unlock/close/Drop
failure converts the existing slot to an in-arena `Poisoned` tombstone until restart;
same-root lookup is unsupported and the slot remains part of the 64 limit. No
allocation occurs while poisoning.

Registry-mutex poison is a distinct process-global sticky state: every future root
acquisition returns unsupported. Guard drop may take the poisoned mutex's inner value
only to remove its own exact healthy `(slot_index, generation)` and keep memory bounded;
it may never clear a per-root `Poisoned` tombstone or identity before process restart.
Lease-release poison remains sticky only for its retained root identity.

The lease-control handle exposes only identity/security verification,
`try_exclusive_lock`, `unlock`, and `close`; no Read/Write/Seek/truncate/sync/path/raw
handle escapes.

Only while holding the root gate may a qualified POSIX publication adapter create or
reopen `locks/recorder.lock` handle-relative. The leaf must be an owner-private,
link-count-one regular file at mode `0600`. Whether creation succeeds or exact
collision reopens the existing leaf, the adapter verifies that same descriptor,
synchronizes the verified file, then synchronizes the `locks` parent, and only then
seals the descriptor as `LeaseControlHandle`. Read-only entrypoints never create or
synchronize the leaf; they reopen the already-existing verified leaf directly into
the sealed handle.

POSIX then uses only that verified lock leaf with
`O_RDWR | O_CLOEXEC | O_NOFOLLOW`, then
`fcntl(F_SETLK, F_WRLCK)` with `SEEK_SET`, offset 0, length 1. `flock` is not an
alternative. No other data leaf receives `O_RDWR`, and no duplicate descriptor for the
lock inode may be opened/closed while leased.

Windows read uses exactly:

```text
DesiredAccess    = GENERIC_READ
ShareAccess      = FILE_SHARE_READ
                    # no FILE_SHARE_WRITE or FILE_SHARE_DELETE
CreateDisposition = FILE_OPEN
CreateOptions    = FILE_NON_DIRECTORY_FILE |
                   FILE_OPEN_REPARSE_POINT |
                   FILE_SYNCHRONOUS_IO_NONALERT
LockFileEx       = LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY
lock range       = offset 0, length 1
```

The sealed read tuple is justified by Microsoft's
[`LockFileEx`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-lockfileex)
contract and never implies publication support. The old writable Windows setup handle
is an unreachable executable-spike state only.

Read-only entrypoints classify the existing lock chain before lease acquisition:

| Condition | Result | Pointer |
|---|---|---|
| exact safe not-found | storage integrity | `/@storage/locks/recorder.lock` |
| wrong type/link/reparse/owner/private ACL/volume/fixed security | unsafe path | `/@storage/locks/recorder.lock` |
| exact Windows sealed-open sharing violation | busy | `/@storage/locks/recorder.lock` |
| other permission/transient/reopen I/O | unavailable | `/@storage/locks/recorder.lock` |

Only a verified sealed handle reaches the one-shot nonblocking lease call. POSIX
`F_SETLK` `EACCES`/`EAGAIN` and Windows `ERROR_LOCK_VIOLATION` are the complete
contention set and map to busy at `/$storage`. `EINTR`, `ENOLCK`, other POSIX I/O, and
Windows non-contention failures are unavailable at `/$storage`. There is no retry,
sleep, or broader access/share fallback.

Explicit release calls unlock once, closes once, then releases the process gate. With
no earlier error, unlock/close failure is unavailable at the lock sentinel. With an
earlier primary error, that primary remains public while the root becomes poisoned.
Drop cannot report another error; any release failure poisons and may emit only one
redacted internal diagnostic without identity/path/name/native text.

### Repeated safety observation

After a site-specific initial classifier successfully established a safe handle:

1. metadata/query I/O failure establishes no current fact and is unavailable;
2. a successful current observation that independently violates type, owner, private
   ACL, link/reparse/link-count, mount, volume, or another safety predicate is unsafe;
3. only when every current safety predicate still passes may stable identity or a
   fixed-security field differing from the initial value be integrity; and
4. unsafe current state ranks before still-safe drift and content mismatch.

This generic rule does not apply to the initial publication commit-index probe. That
closed classifier maps permission/open/non-`Interrupted` read/first-metadata/read-budget
exhaustion or another inability to establish EOF-bounded bytes to `PresentUnreadable`,
hence integrity at `/run_storage_ref`, with zero mutation. A positive short read is not
an error or EOF and is retried within the fixed call budget.

### Fail-bounded recovery

While holding both gates, publication create-or-verifies `tmp/v1`, then performs two
bounded enumerations:

1. Count every non-`.`/`..` entry before grammar or allocation. Consume at most 4,097.
2. At 4,097, stop as resource with zero safety check, delete, sync, or name output.
3. At at-most 4,096, test exact ASCII grammar
   `ni-tmp-v1-[0-9a-f]{32}.partial` without retaining names; a nonmatch sets one bit.
4. Reach EOF. Any unknown returns integrity with zero collection/reopen/delete/sync.
5. Only an all-matching first pass may `try_reserve` and repeat the same bounded scan.
6. Only an all-matching second pass may sort names by native code units, no-follow
   reopen every entry, verify same-volume/private/link-count-one regular files, delete
   in order, and synchronize `tmp/v1`, including the empty set.

Enumeration/delete I/O is unavailable, an unsafe matching entry is unsafe-path, and a
qualified final barrier failure is durability. After partial deletion, the required
parent sync is attempted without replacing the earlier primary.

### Commit-index classification

Before any final-object mutation, publication performs one bounded read-only no-follow
probe at the derived index leaf:

```text
CommitIndexProbeOutcome =
    Absent
  | ExactCanonical
  | PresentValidAlternate
  | PresentMalformed
  | PresentOversized
  | PresentSelfOrBindingInvalid
  | PresentUnreadable
  | PresentUnsafe
  | Unsupported
```

Only exact OS not-found is `Absent` and constructs `NoExactCommitMarker`.
`ExactCanonical` requires bytes equal to the candidate index and constructs
`ExactCommitMarker`. Every other outcome terminates before final mutation:

| Outcome | Public owner |
|---|---|
| `PresentValidAlternate` | storage conflict at `/run_storage_ref` |
| malformed/oversized/self-binding/unreadable | storage integrity at `/run_storage_ref` |
| unsafe | unsafe path at `/run_storage_ref` |
| unsupported | unsupported at `/$storage` |

The probe's read algorithm is normative and uses one verified index-leaf handle from
successful open through index byte acquisition and index classification; the alternate-
pair verifier may separately open the referenced run but never reopens the index.
`MAX_COMMIT_INDEX_READ_CALLS` is exactly 65,538. The byte-acquisition phase owns one
fixed stack buffer `[u8; MAX_INDEX_DOCUMENT_RAW_BYTES + 1]`, exactly `[u8; 65_537]`, and
performs zero dynamic allocation. Its first same-handle metadata query establishes
type, no-follow/reparse, owner/ACL, volume, stable identity, and the other initial safety
facts; failure of that
query is `PresentUnreadable`. Any reported file size is advisory and is ignored both as
an acceptance fact and as a read bound. No path reopen, second data handle, preallocation
from metadata size, seek-to-end shortcut, or adapter-owned accumulating buffer is
permitted.

After that initial classifier succeeds, the probe reads sequentially into the unused
suffix of the stack buffer until exactly one of these terminal events:

1. Before every OS/adapter read attempt, including one that returns `Interrupted`,
   increment the call count. If another attempt would exceed
   `MAX_COMMIT_INDEX_READ_CALLS`, return `PresentUnreadable` without issuing it.
   `Interrupted` consumes its attempt and may retry only while budget remains. Any other
   read error is immediately `PresentUnreadable`.
2. A positive read, even one byte, is progress and never EOF. Continue from the same
   verified handle. Once the cumulative count is exactly 65,536, the next request is the
   mandatory one-byte EOF probe into slot 65,536.
3. A zero-byte read is EOF. Only EOF with cumulative length at most 65,536 permits the
   bounded parser to inspect the populated stack slice. EOF before that limit is not by
   itself unreadable; malformed, noncanonical, or self/binding-invalid bytes select the
   corresponding closed outcome.
4. Observation of byte 65,537 immediately returns `PresentOversized`; no parser call or
   additional read occurs.

Thus 65,536 one-byte positive reads followed by EOF require 65,537 attempts and are
valid input to parsing; one intervening `Interrupted` uses the 65,538th permitted
attempt, while any further required attempt is `PresentUnreadable`. Growth after the
initial metadata observation is classified from the actual stream (byte 65,537 is
oversized), and shrinkage is classified from the actual EOF-bounded bytes; neither the
initial nor a changed metadata size may override those facts. Permission denial,
open failure, first metadata-query failure, a non-`Interrupted` read failure, call-budget
exhaustion before EOF/oversize, and any other inability to establish complete bounded
bytes are `PresentUnreadable`, not absent or unavailable. Every probe outcome performs
zero contract mutation.

Valid alternate requires a private locally canonical/self-consistent stored index/run
pair; that classifier cannot construct cross-document typestate. Parsing and any
bounded allocation it requires begin only after EOF at at most 65,536 bytes; the stack-
only acquisition phase itself never allocates.

`ExactCommitMarker` is verification-only for final namespace: missing or different
candidate-bound artifact/run/index is integrity; no create, rename, replace, repair, or
delete is allowed. `NoExactCommitMarker` permits no-replace publication only because
the index was proven absent. A safely valid same-identity but different object is
conflict only under this marker. Neither marker is a disposition.

### Publication state machine

The operational order is exact:

```text
Windows unconditional gate
→ publish-profile/root qualification
→ process root gate
→ locks create-or-reopen, same-descriptor verification, file barrier, parent barrier
→ seal the verified lock leaf and acquire the exclusive OS lease
→ tmp/v1 create-or-verify and bounded recovery
→ commit-index probe
→ canonical artifacts
→ canonical run
→ index last
→ release OS lease and process root gate
→ PublishDisposition with PublishedRunReceipt
```

This is the only publication ordering. The Windows gate runs before any root/profile
probe. Profile/root qualification is read-only and completes before the process gate;
it cannot create `locks` or any other namespace entry. The process gate is acquired
before the first `locks` create/reopen. Only a verified lock descriptor whose file and
parent barriers both succeeded may become `LeaseControlHandle`, and only that sealed
handle may attempt the one-shot OS lease. Recovery begins only while both the process
gate and OS lease are held. Every terminal result after process-gate acquisition,
including lock setup, sealing, lease acquisition, recovery, object, durability, and
release faults, executes the single lease/gate cleanup path: release the lease if it
was acquired, release or sticky-poison the exact gate slot under the lifecycle rules,
and never retain the gate in a returned receipt. A failure before process-gate
acquisition has no gate to release. No paragraph or adapter may reorder, fuse, or skip
these transitions.

The complete private **pre-receipt** publication typestate is:

```text
PublishPlatformAllowed
→ PublishRootQualified
→ PublishProcessGateHeld
→ PublishLockLeafDurable
→ PublishLeaseHeld
→ RecoveredRoot
→ CommitIndexClassified
→ Artifacts
→ Run
→ Index
```

Every type shown in that chain, including the terminal private `Index` state, is
crate-private and publicly unnameable; no caller can construct, clone, or convert one.
The “none public” rule applies only to these pre-receipt internal states. There is no
backward transition. A failure stops before every later object and consumes the current
state into the one cleanup path. Directory
parents are created/reopened just in time; artifact parents/leaves map to the artifact
key, run and index parents/leaves map to `/run_storage_ref`, never the root sentinel.

Only after the private `Index` state has completed the required index durability and the
OS lease/process gate release path has succeeded does `publish` consume that private
state and construct the already-manifested public `PublishDisposition`. Its selected
variant contains the one public terminal exception, opaque `PublishedRunReceipt`.
`PublishDisposition` is the public result wrapper, not a publication typestate and not a
way to name or recover any internal state. The receipt has private representation and
no public fields or methods, no `Clone`, Serde, conversion, capability, handle, lease,
member-selection, or read authority. It can only be moved, pattern-bound from the two
disposition variants, or dropped. No error or release-failure path constructs it.

For each object under `NoExactCommitMarker`:

1. create-or-verify parents and preflight final safety;
2. draw exactly 128 secure random bits and create one private central temp;
3. write/check bounded candidate bytes and SHA-256 through the `O_WRONLY` handle;
4. sync, explicitly close the writer, then handle-relative reopen exact
   `O_RDONLY | O_NOFOLLOW | O_CLOEXEC`;
5. verify recorded identity/security/size/content into private
   `SealedTempCompareHandle`;
6. rebind the exact temp directory entry; unsafe current state wins, otherwise still-safe
   drift is integrity;
7. consume-close the sealed read handle; failure is unavailable and performs zero rename;
8. close success creates `PreparedTempRename`, containing only parent, adapter-owned
   name, and recorded facts;
9. one no-replace rename consumes that state;
10. on success, open a new strict-read-only final handle, verify and close it; only then
    sync source `tmp/v1` and destination parent.

No temp/final data handle uses `O_RDWR`, no final handle is writable, and no string-path
fallback exists.

On no-replace collision, `CollisionTempReopen` is consuming and non-`Clone`. It cannot
return to `PreparedTempRename` or rename again. It opens/checks/closes temp first, then
final. Exact bytes permit object reuse; a valid different object is conflict; unsafe,
integrity, or unavailable uses the object's pointer. A collision path has zero
successful renames and no later object on failure.

On rename success, a new-final open/read/metadata/close failure leaves an unpublished
immutable orphan: exactly one rename, no disposition, no generic temp reopen/delete,
no `tmp/v1` or destination-parent barrier, no later object/index, and no final repair.
Only a later full exact-object-reuse call can recover it. Generic current-temp cleanup
is reachable only while a state still owns a named temp: pre-rename failure, retained
collision/conflict, or exact-reuse verification. Cleanup failure never replaces an
earlier primary.

Under `ExactCommitMarker`, each committed parent/leaf is reopen-only; candidate bytes
are still written to a central temp for exact comparison, then the temp is removed and
`tmp/v1`, existing final, and destination parent are resynchronized. Any difference
from candidate-bound bytes is integrity, even if current bytes are independently valid.

Index is the sole commit point. A newly installed and durably synchronized exact index
returns `Published(PublishedRunReceipt)`. `AlreadyPublished(PublishedRunReceipt)`
requires initial exact index plus canonical-order exact verification and
resynchronization of every artifact, the run, and the index. Mere object reuse,
matching run, or partial artifact match is not publication. Neither disposition is a
durable-read handle; a caller that needs recorded content must reconstruct an
`IndexValidatedRunBundle` and enter the independent read-profile reopen path.

### Durable cross-session reopen

`open_durable_published_run` is a read-only S14 entrypoint:

```text
consume EvidenceReadCapability + IndexValidatedRunBundle
→ read-profile/root qualification
→ process gate + classified existing lock chain + OS lease
→ exact stored canonical index and five bindings
→ exact stored canonical run, hash, access join, member table
→ every artifact in canonical key order: path/security/EOF/size/SHA-256
→ explicit lease and gate release
→ DurablePublishedRun
```

A new process reconstructs `IndexValidatedRunBundle` only by parsing stored canonical
run/index bytes and locally validating the fixture/policy catalog. The open call accepts
no raw source, performs no recovery/create/repair/sync, and returns no publication
disposition. Exact safe missing is integrity; a successfully observed unsafe fact is
unsafe path; other permission/open/metadata/byte I/O is unavailable; only successfully
read canonical/content/self/hash/ceiling mismatch is integrity. Any failure yields no
durable handle.

Process A publish-and-exit followed by process B metadata reconstruction, durable open,
and content verification is a required acceptance flow.

## Transactional Recorded-Content Verification

`DurablePublishedRun::select_recorded_artifact` compares the supplied validated key by
exact raw bytes with its owned canonical member table. A nonmember or case-only alias
returns `evidence.invalid_identity`, summary
`evidence recorded artifact reference does not resolve`, at
`/evidence_artifacts/$cross_document` before any storage operation.

`RecordedArtifactRead` is a separate S14 entrypoint, not a suffix of publication and
not a shortcut from a selected metadata record to an artifact path. Its closed private
construction chain is:

1. `select_recorded_artifact` constructs a slot borrowing its durable run and exact
   canonical member tuple; failure has already stopped before storage.
2. `verify_recorded_artifact` consumes both the slot and a sealed, slot-bindable
   `ArtifactCommitCapability`; no caller sink is accepted.
3. Requalify the durable run's owned root under the read profile and re-establish its
   stable root identity.
4. Acquire the bounded process gate; classify/reopen the existing `locks` chain and
   exact `recorder.lock` leaf with the read-only T4 rules; wrap only that verified leaf
   as `LeaseControlHandle`; acquire the one-shot exclusive OS lease. No publication
   setup handle, `FILE_OPEN_IF`, create, write, or barrier is reachable.
5. Reopen-only verify the exact canonical final index and construct private
   `RecordedReadExactCommitMarker`.
6. Under that marker, reopen-only verify exact index/run namespace, canonical run
   bytes/hash/self-bindings/member table, then the selected artifact's complete parent
   chain and one strict read-only regular-file leaf.
7. On that one leaf handle record stable volume/file identity plus type, owner/private
   ACL, link count, volume, fixed security, and size; construct the inaccessible
   slot-bound sink; execute the bounded stream/hash/EOF/finalize algorithm below; and
   repeat the same-handle fixed-field observations.
8. Consume the provisional verifier; explicitly unlock/close the lease and release the
   process gate. Any failure aborts before visibility. Only after successful release
   may the sealed atomic visibility operation run.
9. Only `Committed` constructs `CommittedVerifiedArtifact`; no fallible operation
   follows the commit.

The private typestate is therefore:

```text
RecordedArtifactSlot
→ RecordedReadRootQualified
→ RecordedReadLeased
→ RecordedReadExactCommitMarker
→ ProvisionalArtifactVerifier + inaccessible TransactionalArtifactSink
→ FinalizedUncommittedArtifact
→ ReleasedFinalizedArtifact
→ AtomicVisibilityCommitOutcome
→ CommittedVerifiedArtifact
```

`RecordedReadExactCommitMarker` is non-`Clone` and cannot convert to
`ExactCommitMarker`, `NoExactCommitMarker`, a publication state, or an ambient path.
All directories/index/run/artifact handles use the selected platform's already
qualified root-relative no-follow strict-read family. Linux uses handle-relative
`openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS |
RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV`; macOS uses component-local
`openat(O_RDONLY | O_NOFOLLOW | O_CLOEXEC)` followed by `fstat`, mount, and ACL
verification; Windows uses root-handle-relative `NtCreateFile` with `FILE_OPEN`,
read-only access, `FILE_OPEN_REPARSE_POINT`, and post-open reparse rejection. Only the
opaque lock leaf has the sealed lease-control access described in S14.

Linux/macOS perform sequential `read` and every repeated `fstat` on the same evidence
descriptor. Windows performs sequential `ReadFile` and every
`GetFileInformationByHandleEx` on the same evidence handle. An adapter unable to prove
these exact surfaces is profile-unsupported; it cannot use a string path, a second data
open, or the Windows publication setup handle as a fallback. Missing committed
parents/leaves are
integrity; current unsafe facts are unsafe path; other permission/open/metadata/read
I/O is unavailable; only successfully read canonical/hash/content/size/fixed-field
mismatch is integrity. The chain exposes no raw handle, path, source, sink, recovery,
sync, repair, mutation, or publication disposition.

`ProvisionalArtifactVerifier` owns one already-open regular-file handle and both lease
guards. It implements no `Read`, `Write`, `Seek`, `read_chunk`, callback, borrowed
slice, raw-handle, path, serialization, forwarding, or partial-result method.

The byte algorithm is exact for declared size `N`:

1. Read sequentially from the same handle. For offsets `[0,N)`, write each successful
   source chunk into inaccessible staging and hash it before another source read.
2. EOF before N is storage integrity. Source-read or sink-write I/O within the first N
   bytes is unavailable and stops before the EOF probe.
3. After exactly N staged/hashed bytes, issue one source read into a separate private
   one-byte probe buffer. EOF continues; a returned byte is extra-content integrity;
   probe I/O is unavailable.
4. Never pass, hash, retain, return, serialize, or log the probe byte. A sink configured
   to fail on a hypothetical N+1 write is never called.
5. Require exact digest and repeated same-handle type, owner/private ACL, link, volume,
   stable identity, fixed security, and size. Current unsafe facts are unsafe path;
   still-safe drift/content mismatch is integrity; query I/O is unavailable.
6. Finalize the still-invisible sink.
7. Explicitly unlock/close the OS lease and release the process gate. Any release
   failure aborts before commit and applies the sticky-poison rule.
8. Call the atomic visibility primitive exactly once. Its closed result is
   `Committed` or `FailedNoVisibility`.
9. `FailedNoVisibility` is unavailable at the artifact key and must leave zero
   residual bytes and zero visible bytes. `Committed` is the last fallible/result-selecting
   operation and constructs `CommittedVerifiedArtifact`; no later cleanup or Drop may
   change it to an error.

Every early drop, source/tamper/fixed-field error, sink write/finalize error, release
error, or failed atomic commit aborts. Phase 2 qualification requires abort to leave
**zero residual staging bytes**, not merely zero visible bytes. An adapter unable to
prove that property has no positive `ArtifactCommitCapability` constructor and returns
profile unsupported at `/$storage`. Drop can abort only; it can never commit.

`CommittedVerifiedArtifact` privately binds run, canonical storage key, size, digest,
and destination identity. It exposes no bytes, reader, raw handle, path, or Serde. A
future governed content-export path may consume only this value after a separate
content/privacy/rights review; Phase 2 supplies no such constructor.

## Privacy, Rights, and Export

The wire structurally excludes raw logs, transcripts, prompts, notes/messages,
commands/argv, environment values, URLs, absolute paths, host/user/network identifiers,
hardware serials, credentials, and model/audio/evidence bytes. Pattern scanning is
defense in depth, not a general content detector.

`AccessClass` is the ordered restriction lattice:

```text
repository_safe < controlled < withheld
```

Join selects the more restrictive value. A document's declared class must be equal to
or more restrictive than every nested/effective class and may be conservatively more
restrictive, never wider. Index access equals run access. Recorder policy writes raw
runs as `controlled`; parsing never defaults the field.

Component `own_metadata_access_class`, source metadata access, and artifact metadata
access classify only serialized identity/ref/hash/size/rights metadata. Effective
component/source access is a derived join with children and is not serialized again.
Metadata classification never authorizes underlying bytes.

`validate_repository_safe_export` accepts only `ReferenceValidatedExportSet`. It
requires every owned document and nested metadata class to be exactly
`repository_safe` and every privacy class to be `public_non_sensitive`. Any controlled,
withheld, non-personal-controlled, or consented-restricted fact rejects the complete
set.

The only externally visible export representation is versioned canonical JSON emitted
by `canonical_export_bytes(&ValidatedExport)`. Its object field order and literals are
exactly:

```text
export_schema_version : integer 1
export_kind           : "nativeinfer_phase2_asr_evidence"
documents             : array of canonical document objects
```

The byte envelope is therefore exactly
`{"export_schema_version":1,"export_kind":"nativeinfer_phase2_asr_evidence","documents":[...]}`
with no whitespace, BOM, trailing newline, extra field, alternate version tag, member
wrapper, quoted-document byte string, or map. Each `documents` element is the exact
canonical object bytes already owned by the validated typestate. Contributions are
closed: `PolicyFixture` contributes its fixture and expected-policy documents; `Run`
contributes its selected fixture/policy documents and run; `IndexedRun` contributes
that same validated run bundle followed by its index. The set's deduplication prevents
the same fixture-policy or run identity from contributing twice. The final flattened
array is sorted by the existing S13 coordinate: document-kind rank `fixture`,
`expected_policy`, `run`, `index_entry`; then canonical fixture `(fixture_id,
fixture_version)` or run key; then canonical element index. Neither input enum variant
order nor caller insertion order can change bytes.

This envelope is not a fifth evidence `document_kind`, has no public parser or draft,
and cannot re-enter fixture/policy/run/index validation. Its version governs only the
external metadata bundle framing; every embedded document retains its own exact
schema-version and document-kind contract.

`canonical_export_bytes` first performs a checked, non-allocating exact-size pass over
the **complete** version-1 envelope: every fixed envelope byte, comma/bracket, and every
owned canonical document byte in final flattened order. Arithmetic overflow or an exact
count greater than `MAX_VALIDATED_EXPORT_CANONICAL_BYTES` (1,048,576) returns
`RES-EXPORT` at `/$resource` before allocation. Only an accepted complete count may make
one `try_reserve_exact` for that length; reserve failure returns the same row. The writer
then emits either the complete vector of exactly the counted length or no vector at all;
it never exposes a prefix.

The same crate-private limit-injection seam used by root canonical writers is applied to
this full envelope counter and is unavailable through the public API. A reachable large
export-set fixture must succeed when the injected limit equals its actual full-envelope
length, return `RES-EXPORT` with zero allocation and zero prefix at `actual_len - 1`,
and separately cover production-limit and checked-overflow rejection. Allocation-failure
injection occurs only after a successful count and also yields zero prefix.
`ValidatedExport` itself implements neither Serde nor a second writer. A version or
envelope change requires a new design version and new golden bytes rather than an
implementation-selected serializer option.

Every reachable rights record requires:

- `redistribution_status: approved`;
- a license ID whose ASCII fold is not `unknown`, `pending`, `unreviewed`, `none`,
  `tbd`, or `placeholder`; and
- an exact authenticated approval tuple.

Notice must be `present` or `not_required`; `pending` rejects. Every accepted reachable
notice must have one exact `ApprovedNotice` member matching its authority and review,
governed object kind and identity, containing document, and canonical notice-record
hash. A parent, sibling, or other document's approval never approves a child or copied
notice. `ExportApprovalContext` is opaque, non-wire, non-serializable, and contains
three typed authenticated sets:

```text
ApprovedRights = (
  authority_id,
  review_reference_id,
  governed_object_kind,
  governed_object_identity_sha256,
  containing_document_sha256,
  canonical_rights_record_sha256,
)

ApprovedNotice = (
  authority_id,
  review_reference_id,
  governed_object_kind,
  governed_object_identity_sha256,
  containing_document_sha256,
  canonical_notice_record_sha256,
)

ApprovedTranscriptDigest = (
  authority_id,
  digest_review_id,
  fixture_id,
  fixture_version,
  fixture_document_sha256,
  policy_document_sha256,
  containing_document_sha256,
  digest_role,
  digest_owner_identity_sha256,
  normalized_content_sha256,
)
```

`authority_id`, `review_reference_id`, and `digest_review_id` are
`SafeReferenceId`; approval `fixture_id` and `fixture_version` are
`PortablePathSegmentId`; every field ending in `_sha256` is `Sha256Digest`.
`governed_object_kind` and `digest_role` are closed non-wire enums and cannot be a
caller string or locator. Each authenticated set remains subject to the 4,096-entry
resource ceiling.

Governed object kinds are exactly `fixture_source`, `expected_reference`, `component`,
`component_artifact`, `source`, and `source_artifact`. Their identity-digest preimages are compact JSON
arrays using the Canonical JSON and Complete Wire Order byte grammar:

```text
["fixture_source", fixture_id, fixture_version, fixture_content_sha256,
 source_id, source_revision_kind, source_revision_payload]

["expected_reference", fixture_id, fixture_version, policy_document_sha256,
 source_id, source_revision_kind, source_revision_payload,
 reference_content_sha256]

["component", component_role, component_id, component_revision,
 artifact_content_set_sha256]

["component_artifact", component_role, component_id, component_revision,
 artifact_content_set_sha256, artifact_ref, size_bytes, artifact_sha256]

["source", source_id, source_revision_kind, source_revision_payload,
 artifact_content_set_sha256]

["source_artifact", source_id, source_revision_kind, source_revision_payload,
 artifact_content_set_sha256, artifact_ref, size_bytes, artifact_sha256]
```

`containing_document_sha256` is the SHA-256 of the exact canonical bytes of the one
fixture, policy, run, or index document containing that governed occurrence; an equal
record copied into another document is a different approval binding.
`canonical_rights_record_sha256` hashes the exact canonical `RightsRecord` subobject
bytes at that occurrence, and `canonical_notice_record_sha256` hashes the exact
canonical `Notice` subobject bytes at that occurrence, using the field/variant order
and byte grammar in this specification. Neither hash is a projection or a whole-document
substitute.

`digest_role` is `policy_reference`, `comparison_reference`,
`comparison_hypothesis`, or `normalized_output_artifact`. Owner preimages are:

```text
["policy_reference", fixture_id, fixture_version, policy_document_sha256,
 reference_content_sha256]

[digest_role, run_id, scenario, attempt_number, scenario_input_sha256,
 leg_kind, invocation_id]

["normalized_output_artifact", run_id, scenario, attempt_number,
 scenario_input_sha256, leg_kind, invocation_id, storage_key, artifact_sha256]
```

Every governed-object and digest-owner projection uses that same compact-array grammar
and its written element order: no whitespace, BOM, or trailing newline; string elements
use the canonical string rules; and integer elements remain canonical JSON integers.
In particular, artifact `size_bytes` and scenario `attempt_number` are numbers, never
quoted strings or generic serializer choices. There is no alternate owner-array grammar.

`scenario_input_sha256` hashes the exact canonical `ScenarioInput`, including fixture
document SHA-256. Policy reference authority/review exists only in authenticated
context; comparison digest review must equal `digest_export_review_id`; normalized
artifact review must equal its `digest_review_id`. Every tuple field must match.

Phase 2 exposes no positive `ExportApprovalContext` constructor. Consequently export
validation is negative-only and cannot approve transcript-derived digests. Repository
metadata export never opens evidence bytes. Future content export may accept only
`CommittedVerifiedArtifact`; it may not accept a provisional verifier, transaction,
sink, source, map, bundle, or publication.

## Immutable Correction and Migration

Fixture and policy corrections create a new version-bearing path and new hashes; old
bytes remain immutable. A future schema migration strictly parses old canonical bytes,
emits a new version/kind with a new ID/hash, and writes a new index entry referencing
the predecessor hash. It never edits, replaces, or rehashes old bytes in place. A v1
reader never interprets a later schema as v1.

## Verification and Acceptance Evidence

Implementation is test-first. Tests must assert exact code, fixed summary, full safe
pointer, selected owner/rank, call order, and forbidden-operation spies—not only that an
error occurred.

### Static and canonical gates

- generated schema catalog covers all four documents, every plain struct, every sum
  variant, every field, every set, every sort key, and every declared owner exactly once;
- generated schema extraction proves the same 57 named wire types occur exactly once in
  the field-order catalog and exactly once in the field-type/cardinality catalog, and
  every field has exactly one declared type, cardinality, order, parser owner, and
  variant owner;
- generated public-surface extraction proves every constructible record, sum, scalar
  enum, variant, payload, field type/order, constructor form, and accessor occurs
  exactly once in the normative Rust manifest; every cataloged wire field maps either
  to that exact public construction field/variant or to one expressly private derived
  validated type, with no inferred identifier or extra public item. Publication-surface
  extraction additionally proves every pre-receipt state through private `Index` is
  publicly unnameable and that opaque `PublishedRunReceipt` is the sole public terminal
  type emitted from that chain, only inside the two exact `PublishDisposition` variants;
- compile/schema goldens pin the easy-to-confuse boundaries: `RunDocument.run_id` is a
  `PortablePathSegmentId`, `recorded_at_unix_ms` is `UnixMillis`, and `runner` is a
  `ComponentIdentity`; every `IndexEntryDocument` field uses the cataloged newtype;
  `FixtureSource` and `ReferenceSourceIdentity` retain their distinct shapes;
  `FailureObservation.runner_code` is `SafeToken`; and every `ScenarioSetup` method,
  revision, target, count, and sample field has the exact cataloged type;
- draft compile-fail cases prove callers cannot provide `canonical_recipe_sha256`,
  `selected_artifact_content_set_sha256`, or `sanitized_invocation_sha256`; the child
  draft canonicalize-and-compute steps precede run-wide local validation;
- a separate downstream-workspace compile fixture, using only the documented public
  crate surface and no test cfg, constructs every primitive at its boundaries, every
  cataloged construction record/sum variant, and one valid fixture, policy, and run
  draft, then promotes and canonicalizes all three; the run fixture includes a deep
  source-build recipe, subject execution artifact, and invocation execution artifact
  through every named ancestor draft. Compile-fail companions reject raw
  strings/integers in typed fields, document struct literals, derived-digest injection,
  draft serialization, and draft entry into cross-document/storage/export APIs. The
  compile-pass fixture calls every document and error accessor with its exact return
  type, every scalar `as_str`, every Foundation path/segment accessor, every
  `ReferenceValidatedExportMember` variant, and the one export serializer;
  compile-fail companions reject mutable/owned document-field access, generic field
  lookup, public error-source access, and any unregistered constructor/getter. The same
  downstream fixture borrows the path identity key and uses equality, ordering, and
  hashing only through that borrow; two independently owned paths or segments require
  two separately checked parse calls. Compile-fail cases reject `Clone`/`Copy` for all
  three nominal types, an owned identity-key return, path/segment equality or ordering,
  and every forbidden Debug/Display/Serde/`AsRef`/`Deref`/`From`/`TryFrom` surface;
- promotion spies prove all recipe and execution leaves are validated, canonicalized,
  and hashed before their exact private ancestors are built, and that no generic alias,
  validated-child substitution, or caller digest can skip that bottom-up order;
- primitive runtime goldens cover every invalid lexical/range/path boundary,
  allocation injection, fixed `PrimitiveBuildError` variant/message, and prove no raw
  value appears in `Debug`, `Display`, or an error source;
- a generated S7 differential corpus partitions context-free primitive construction
  from document validation. For every context-free invalid boundary, the wire parser
  returns the registered S7 triple while the direct constructor returns the exact
  corresponding `PrimitiveBuildError`; both reject the same predicate, and no typed
  draft, document candidate, or typed-path registry triple exists. For values that pass
  their primitive constructor but violate a field-specific tighter S7 constraint, the
  wire parser and constructible typed draft both reject and select the same S7 registry
  triple before S9. Positive values are accepted by both paths with the same canonical
  token;
- registry extraction proves exactly 75 unique six-cell rows and 34 distinct declared
  codes equal to the row code set;
- every row has reachable positive/negative runtime evidence or a compile-time typestate
  case;
- static review rejects any registry-cell ellipsis, nearest-field or
  exact-failing-field inference, lexicographic ordinary pointer selection,
  `stage/row -> owner`, or an unranked S9 child;
- `IDENTITY-CONFLICT` same-owner generated cases prove child rank is always zero;
- golden canonical bytes and hashes cover every document/variant and the normalized
  string-array preimage;
- a `serde_json` or SHA implementation lockfile change invalidates and reruns every
  canonical golden;
- UTF-8, duplicate-key preservation, number-token form, field order, sort order,
  unknown-field, and parse-reserialize byte equality are independently exercised.
- raw-wire S0 goldens use, for each root parser, a legal canonical document plus only
  trailing JSON whitespace: exact `*_RAW_BYTES` passes S0 and later returns only the
  expected S10 noncanonical result, while one extra whitespace byte returns
  `RES-DOCUMENT` before UTF-8/JSON/tokenizer/parser/allocation spies fire;
- canonical-root writer goldens do not require a naturally valid fixture, policy, run,
  or index to fill its production ceiling. The crate-private injected limit accepts each
  document at `actual_len`, rejects it at `actual_len - 1` with `RES-CANONICAL`, and
  proves the non-allocating exact counter has made zero allocation. The generated
  boundary catalog has exactly 403 rows. For 401 rows, witnesses vary each field,
  variant, and collection boundary separately at its schema maximum in the smallest
  schema-legal enclosing root and assert its independent exact count/owner behavior;
  they never combine unrelated maxima or claim a global product bound. A generated
  enclosure-selection golden recursively minimizes complete values by
  `(canonical_len, canonical_bytes, declaration_rank)`. It enumerates every eligible
  root/closed variant, every closed-sum variant, and every ordered target position;
  set goldens cover per-logical-key-class conditional minima, portable-fold
  raw-ASCII-earliest representatives, exact `OpaqueId` classes, forced-target-first
  `N - 1` selection, mandatory-below-cutoff classes, the complete equal-length cutoff
  pool, and direct subset comparison by the fully normatively sorted collection's
  `(total length, complete bytes, declaration/class vector)` key. Complete collection
  bytes precede the final vector; no element projection chooses the subset. An exhaustive
  reference oracle and an independent constructive frontier/lower-bound oracle must
  select the same complete collections and roots. Each emits exactly 897 eligible
  complete candidate records grouped under the same 403 literal boundary coordinates,
  plus the same declaration-ordered 19-ID `CollectionProofId` manifest with 17 set and
  two ordered records. Tests require byte-identical complete candidate keys/bytes, 403
  winners, all 17 frontier/selected-set records, and both ordered-position records
  between the two current oracles while changing none of the frozen byte/node/depth
  results. The oracles prove the unconditional minimum Run is 7,054 bytes/547
  nodes/depth 9 and that no unselected candidate is smaller. The two remaining goldens
  pin `invocations=4,096`
  to 4,700,053 bytes/254,437 nodes/depth 9 and `scenarios=4,096` to 3,523,312
  bytes/360,907 nodes/depth 9. Wire selects S1
  `RES-STREAM` at `/$resource`, typed-draft preflight selects `RES-DRAFT` at
  `/$resource`, and operation spies prove zero sort/writer/hash/output calls. Writer
  coverage pins the exact greatest independently derived S1-reachable counts:
  `invocations=2,106` is 2,419,323 bytes/131,057 nodes and 2,107 is 2,420,469
  bytes/131,119 nodes; `scenarios=1,484` is 1,279,604 bytes/131,051 nodes and 1,485 is
  1,280,463 bytes/131,139 nodes; all have depth 9. Only the normal `actual_len` and
  `actual_len - 1` assertions run at 2,106/1,484; no test labels those counts as the local
  4,096 maximum. Neither conflict golden is reusable as a validated S9/S10 input. The
  Task 5 handoff golden preserves the selected row/root/path/coordinate/cardinality,
  forced target, cutoff, mandatory/equal-length frontier, selected subset, writer order,
  complete collection key, lower-bound certificate, and Task 4 oracle results, then
  supplies real derived/coupled values, re-verifies the full-collection selection, and
  independently recounts before passing S9 at no greater count. The Task 13 conformance
  handoff consumes both independent oracle outputs and every per-set frontier
  certificate; a count other than 897 candidates/403 literal winners/17 set records/two
  ordered records, a missing/duplicate/extra/reordered/wrong-class proof ID or
  certificate, any complete-byte/key/winner disagreement, an element-projection
  fallback, or a public metric delta fails conformance. For the
  joint-local-max Run witness described in Fixed Resource
  Envelope, a binding golden first proves that the 1,536 refs in the six component/source
  artifact sets are mutually distinct while the 256 internally distinct selected refs
  exactly and bijectively reuse the used-conversion component's
  `(artifact_ref, sha256, size_bytes)` tuples. That proves the structural
  binding at the catalog layer; later S9 integration supplies the remaining real derived
  and coupled values before treating the witness as S9-valid. The seven maximized
  substructures then give the independent oracle a lower bound of
  8,591,274 bytes before required enclosing fields; the oracle must count the complete
  root, prove that it exceeds 8,388,608 bytes while its complete node/depth counts remain
  within their independent ceilings, and require S10 `RES-CANONICAL` at `/$resource`
  with zero sort/output allocation and zero prefix. Independent goldens also cover
  checked-size overflow, output `try_reserve` failure with no prefix, and escaped-string
  source bytes at the 4,096/4,097 boundary between quotes;
- validated-export writer goldens apply the same `actual_len`/`actual_len - 1` private-
  limit checks to the complete v1 envelope. A reachable large-member set whose counted
  envelope exceeds `MAX_VALIDATED_EXPORT_CANONICAL_BYTES`, checked arithmetic overflow,
  and post-count `try_reserve` failure each return `RES-EXPORT` at `/$resource` with zero
  allocation before count acceptance and zero prefix.

### Contract matrices

| Area | Required evidence |
|---|---|
| Primitives/path parity | exact boundary and max+1 cases; Foundation/evidence portable-path corpus parity; exact public nominal declarations, `ValidatedPortablePath::as_str`, `ValidatedPortablePathSegment::as_str`, borrowed identity accessor, and `PortablePathErrorKind`; no-Clone path/segment/key and identity-key-only Eq/Ord/Hash trait compile witnesses; forbidden trait/conversion and owned-key compile failures; syntax versus allocation variants and fixed redacted Display/Debug/source; exact versus folded identity types; context-free `EvidenceArtifactStorageKey::parse("r/x")` succeeds while a run whose ID is `r` rejects that key only at S9 `PATH-PORTABLE` with the registered artifact pointer/rank |
| Resources | every numeric ceiling; raw-root S0 exact/MAX+1 via legal JSON plus trailing whitespace; independent canonical-writer `actual_len`/`actual_len - 1` private-limit injection; an exact 403-row generated field/variant/collection boundary catalog, with 401 schema-max rows in the smallest schema-legal root (closed shape/type/cardinality plus earlier envelope, not S9 derived/coupling validity), selected by recursive complete `(canonical_len, canonical_bytes, declaration_rank)` minimization across every eligible root/path/closed variant; ordered repetitions and target positions; and set conditional minima per logical-key class, portable-fold raw-ASCII-earliest/exact-opaque identity, forced-target-first selection, mandatory-below-cutoff/equal-length frontiers, and direct minimization of the fully normatively sorted collection by total length→complete bytes→declaration/class vector, with a finite constructive frontier/lower-bound certificate and no element-projection selector; the exact declaration-ordered 19-ID `CollectionProofId` catalog consists of the listed 17 `SetFrontierProof` plus two `OrderedSequenceProof` records, including every owner occurrence and the single two-occurrence `AcquisitionToolchains` ID; two independent current-contract oracles emit byte-identical keys/bytes for exactly 897 eligible candidates, the same 403 literal winners, and every field of those exact 19 proof records while preserving all frozen metrics; unconditional minimum Run 7,054 bytes/547 nodes/depth 9; explicit `invocations=4,096` (4,700,053 bytes/254,437 nodes/depth 9) and `scenarios=4,096` (3,523,312 bytes/360,907 nodes/depth 9) local-max/global-node-conflict witnesses selecting wire S1 `RES-STREAM` or typed `RES-DRAFT` at `/$resource` with zero sort/writer/hash/output calls; exact maximum-S1-reachable writer-position checks at `invocations=2,106` (2,419,323 bytes/131,057 nodes; 2,107 gives 2,420,469/131,119) and `scenarios=1,484` (1,279,604 bytes/131,051 nodes; 1,485 gives 1,280,463/131,139), limited to `actual_len`/`actual_len - 1` and never labeled local-4,096 boundary tests; Task 5 preserves the Task 4 row/root/path/coordinate/cardinality plus forced target, cutoff, mandatory/equal-length frontier, selected subset, writer order, complete collection key, and proof certificate, then supplies real derived/coupled values, re-verifies the full-collection choice, and independently recounts before any S9/public-S10 claim; Task 13 consumes both oracle outputs and the exact 19-ID manifest and rejects any 897/403/17+2 count, ID/class/order/owner, or byte/key/winner disagreement; the separate joint-local-max Run whose six component/source sets contain 1,536 mutually distinct refs while its selected set bijectively reuses the used-conversion ref/digest/size tuples at the catalog layer, with Task 5 supplying all remaining real derived/coupled values before claiming S9 validity, and whose seven maximized substructures alone lower-bound the full root at 8,591,274 bytes, with an independent complete-root oracle proving bytes above 8,388,608 and complete nodes/depth within their ceilings before S10 `RES-CANONICAL` at `/$resource` with zero sort/output allocation or prefix; reachable full export envelope above `MAX_VALIDATED_EXPORT_CANONICAL_BYTES`, injected envelope `actual_len`/`actual_len - 1`, and checked overflow; `try_reserve` injection with zero prefix; infinite iterators; root-counted depth 32/33; node-count 131,072/131,073 including object keys; and 4,096/4,097 recovery and source cases |
| Fixture/policy | every fixture semantic combination, every expectation/assertion/reference row, standalone five-field order, exact virtual pointers |
| Identity/rights | component/source/selected-set digest goldens; exact duplicate versus unequal conflict; selected-execution equal-key format/quantization drift conflicts while the same selected digest under a different owner tuple does not; same-owner conflict child 0; parent/child rights isolation |
| Acquisition/environment | every role/variant; recipe input resolution; non-empty toolchains; same-as-run equality; completed/failed/non-observed/prebuilt applicability; digest/bundle relation; exact opaque-ID case sensitivity; UUID-shaped valid `SafeToken` remains a valid opaque ID while recorder non-derivation/non-reuse is reviewed separately; system/unified/device-local topology and measurement separation |
| Invocation | thread-count bounds; raw command/environment shapes unrepresentable; exact runner/subject/runtime/conversion/execution/target/fixture binding; sanitized hash; no backend-read attestation |
| Invocation-option identity | exact duplicate and unequal-payload duplicate `thread_count`; exact duplicate and unequal-mode `operation_mode`; exact and opposite-boolean `feature` with one `feature_id`; distinct feature IDs accepted; every rejected second logical key returns the `SET-UNIQUE` code, summary, and `/invocations/<i>/invocation/options/$duplicate`, never `IDENTITY-CONFLICT` |
| S9 scenario | per-scenario A0→A1→A2→A3→A4, all scenarios before orphan, then outcome→artifact→measurement→comparison; CPU fallback exact-logical equality with each permitted differing execution field; crash recovery exact same-set; every combined earlier/later defect |
| Observation | complete outcome/category/termination table; each not-attempted/unavailable/observed coupling for every measurement/lifecycle/comparison/artifact field; invalid outcome plus later payload defects selects outcome |
| Measurement | group 0→1→2, wrong vocabulary-valid unit, installed/usable, sample `n+1`, same-sample 0/1/2, target-pool/domain, opaque method positive cases |
| Comparison | each checked edit/count inequality and equality; both exact-match truth tables; execution-set binding; policy cross-reference; every allowed/forbidden scenario-leg location; no score/verdict |
| S11 | duplicate→coverage→resolution→document hash→normalized semantic phases, every literal pointer, cross-key phase precedence, standalone independence |
| S12 | iterator item 4,097; duplicate+coverage and missing+extra combinations; exact source coverage; pairwise five-index-binding defects using owner→row→child; caller-index/publication bypass compile failures |
| Export | exact three `ReferenceValidatedExportMember` variants and no fourth compile; invalid set cannot construct the class/rights/digest input typestate; within a valid set, pairwise class→rights→digest defects use document-kind→fixture/run-key→element as owner, then row→child; fixture-plus-run and bundle-plus-index-alias combinations pin exact code/summary/pointer; access/privacy cross-product; exact rights/notice/digest tuples; same rights record copied across documents fails the containing-document binding, and independent rights/notice field mutations change their exact subobject hashes; governed component/source-artifact projection hashes keep numeric `size_bytes`, and comparison/normalized owner hashes keep numeric `attempt_number`; replay/substitution negatives; golden bytes pin the version-1 envelope, three-field order, each member contribution, flattened canonical order, a reachable over-production-limit large set, injected `actual_len`/`actual_len - 1`, arithmetic overflow and allocation failure with `RES-EXPORT`/`/$resource` and no prefix, and absence of any alternate Serde/pretty/member serializer; no positive approval or byte export |
| Regression | existing core manifest/planner behavior and service readiness, health, and process contracts remain green and unchanged; dependency/route scans prove the contract crate does not enter service or OpenLess surfaces |

### Storage fault and operation matrices

Tests use deterministic fake adapters, compile-fail/UI cases, and executable platform
spikes. Required cases include:

- separate generated publish/read qualification matrices; removing one profile
  primitive affects only that constructor; read-pass plus publish-only primitive absent
  remains constructible for read;
- one publication operation spy pins the sole order Windows gate -> publish-profile/root
  qualification -> process root gate -> lock create/reopen/verify -> lock-file barrier
  -> `locks` parent barrier -> sealed handle -> OS lease -> recovery -> commit probe ->
  artifacts -> run -> index -> lease/gate release -> receipt. Every injected failure
  after gate acquisition proves one gate-release attempt (and the registered poison
  behavior on release failure); no lock operation occurs before the process gate;
- root/child security qualification covers POSIX configured-effective-UID ownership,
  zero group/other bits, and no foreign ACL grant, plus Windows configured-service
  ownership and a protected DACL containing only that identity and LocalSystem;
- compile-fail proof of no profile conversions and no raw handle/path/sink/byte escape;
  a downstream compile-pass fixture may exhaustively match `Published` and
  `AlreadyPublished`, bind the public opaque `PublishedRunReceipt`, move it, and drop it.
  Compile-fail companions cannot name any pre-receipt publication state, construct a
  receipt literal, access a receipt field or method, clone/serialize it, convert it to
  any bundle/capability/handle/typestate, select a member, or obtain read authority.
  Operation spies prove no failure or release-failure branch constructs a receipt and
  that it appears only after index durability plus successful lease/gate release.
  `publish` has zero read-profile primitive calls, and only
  `open_durable_published_run(EvidenceReadCapability, IndexValidatedRunBundle)` can
  produce the read-qualified handle;
- Windows publish returns unsupported before every other spy; Windows read is evaluated
  independently;
- root registry healthy reuse, same-root busy, root 64/65, reserve failure, poison,
  primary-plus-release failure, Drop failure, and redacted diagnostics; mutex poison
  is process-global for same and different roots, while release poison is root-local;
  poisoned-mutex guard cleanup may remove only its exact healthy slot/generation and
  never a per-root tombstone;
- exact pre-lease lock not-found/unsafe/share/unavailable four-way table, POSIX open
  `EACCES` versus lock `EACCES`/`EAGAIN`, non-contention acquire errors, and no retry;
- POSIX publication lock-leaf tests cover clean-root create and exact-collision reopen,
  require regular-file/type/owner/mode-`0600`/link-count-one verification, and spy the
  same-descriptor file barrier before the `locks` parent barrier and lease sealing;
  read-only entrypoints prove zero create and zero barrier calls;
- recovery counts 0, 4,096, 4,097; 4,095 matching plus one unknown; 4,096 unknown;
  dynamic injection; iterator consumption; reserve; malicious matching entry; delete
  and barrier failure; zero raw-name output;
- every commit-index outcome on one verified handle. Byte-acquisition spies prove a
  stack `[u8; 65_537]`, zero dynamic allocation, metadata size ignored, sequential reads
  only, exact 65,536 plus the mandatory one-byte EOF probe, byte 65,537 as
  `PresentOversized`, and parse only after EOF at at most 65,536. One-byte positive
  reads remain progress; 65,536 such reads plus EOF succeed within the call budget.
  Growth after initial metadata is decided by actual byte 65,537, shrinkage by actual
  EOF bytes, and neither metadata size is trusted. Permission/open/first-metadata/non-
  `Interrupted` read I/O and exhaustion of `MAX_COMMIT_INDEX_READ_CALLS = 65_538` are
  `PresentUnreadable`; every attempt including `Interrupted` counts. Isolated and
  combined spies assert the integrity code/summary, `/run_storage_ref`, zero mutation,
  exact read count, no hidden retry/reopen, and that later repeated-observation rules
  are not entered;
- artifact/run/index parent and leaf wrong-type/reparse/owner/ACL/volume, safe missing,
  permission, transient I/O, create/collision/exact reopen, with literal object pointer
  and shallow-parent-before-leaf order;
- temp write/sync/writer-close/read-only-reopen/rebind/consuming-close failures for all
  three objects; exact access masks; zero rename before `PreparedTempRename`;
- no-replace collision temp-before-final state, non-Clone/no-retry type surface, exact
  reuse versus NoExact conflict versus Exact integrity;
- post-rename new-final open/read/close/unsafe/integrity failures with exactly one
  rename and zero generic cleanup/barrier/later object/index/disposition/repair;
- crash checkpoints before/after temp sync, rename, source/destination barriers,
  child/parent directory barriers, run, and index;
- process A publish receives only a `PublishedRunReceipt` and exits; process B performs
  metadata reconstruction, independent read-profile qualification, exact durable open,
  and all-member verify, with no receipt conversion and no source/recovery/create/sync/
  publication disposition on the read branch;
- recorded-content verification must traverse read-profile requalification, bounded
  root gate, T4 lock classification and sealed lease, exact index marker, exact
  run/member table, and selected parent/leaf on one read handle before sink creation;
  compile-fail cases reject marker conversion, publication operations, and direct
  slot-to-artifact access;
- repeated observations: private-to-world-readable and wrong-owner are unsafe,
  still-safe drift is integrity, observation I/O is unavailable, and unsafe wins before
  hash/drift/later I/O;
- transactional N/N+1 byte counters, first-N source/sink failures, EOF-probe sink spy,
  early/extra EOF, late tamper, fixed-field drift, sink finalize, release, and atomic
  commit;
- every transactional failure, early drop, and `FailedNoVisibility` proves zero visible
  **and zero residual** bytes; success proves finalize→release→one commit and no later
  fallible operation.

### Cross-platform and hardware evidence separation

Portable contract tests and macOS/Windows/Linux CI prove serialization, validation,
ordering, type surfaces, and platform-independent logic only. They do not prove one
backend, device, driver, filesystem, quality threshold, or support tier.

The four disposable Qwen3-ASR spike families retain separate raw evidence. Each
hardware campaign records immutable model/runtime/build identities, redacted OS and
hardware facts, exact invocation, scenario, observations, and artifacts. Results from
Apple Silicon, Windows accelerator/CPU, Linux accelerator/CPU, one backend, or one
runner never merge into a support declaration. Same recorded facts still do not prove
future declaration identity; [ADR 0004](../../adr/0004-cpu-only-support-policy.md) and
[ADR 0005](../../adr/0005-certification-hardware-coverage.md) remain downstream owners
of support and hardware coverage.

Windows durable publication requires an independent executable campaign on Windows 11
24H2 x86_64 build 26100 or later, with NTFS and ReFS evaluated separately. It must
record exact OS build/UBR, SDK, volume/filesystem, cache/controller/VM/filter facts,
commands, raw evidence hashes, and official facts separately from observations. It must
prove exact access/share/disposition/options/security tuples, supported child and parent
directory-entry durability, same-volume no-replace rename/races, and process-crash, VM
hard-off, and physical-power-off checkpoints. An independent inspector checks states.
Failure on either filesystem requires a new storage architecture or continued
unsupported status, never an empirical flush fallback.

## Known Non-Goals and Deferred Decisions

- No production storage adapter or capability constructor is implemented by this
  design alone.
- No positive `ArtifactCommitCapability`, `ExportApprovalContext`, content-export, or
  repository-publication constructor exists in Phase 2.
- A bounded quarantine for failed transactional staging is not a Phase 2 alternative.
  If future requirements cannot meet zero residual, a new ADR must define a different
  storage/trust boundary before implementation resumes.
- No Windows production publication support exists until the independent durability
  campaign and a new ADR succeed.
- No backend-read attestation proves which native files were opened or consumed.
- `stream` records the runner's operation mode; it does not prove real-time partial
  result UX, latency, captions, or streaming support.
- No smaller-model fallback, support-declaration projection, threshold, verdict,
  certification, release, package, telemetry, service route, or OpenLess integration is
  defined here.

## Design Acceptance

The tracked design is complete only when:

1. a fresh clone can implement every public/private surface, field/variant order,
   invariant owner, pointer, resource ceiling, and state transition using this file
   alone;
2. generated checks prove the 75-row/34-code registry, complete schema/set catalogs,
   exact public Rust construction/opaque/API manifest, S7 wire-draft equivalence,
   version-1 export envelope, exact total keys, the 403-row boundary catalog with 401
   strict recursive complete-canonical minima plus the two earlier-preflight global-node
   conflicts, per-set conditional minima and forced-target/cutoff frontiers whose subset
   is selected only by the complete normatively sorted collection key with bytes before
   declaration/class rank, finite lower-bound certificates, and two independent oracle
   outputs that agree byte-for-byte on exactly 897 eligible candidates, the same 403
   literal winners, and the exact declaration-ordered 19-ID `CollectionProofId` catalog
   of 17 set-frontier/forced-target records plus two ordered-sequence records, with every
   ID/class/order/owner/field and frozen metric equal; the
   exact 7,054-byte/547-node/depth-9 minimum Run, exact maximum-S1-reachable writer-
   position checks at 2,106 invocations and 1,484 scenarios that make no local-4,096 or
   premature S9 claim, the complete Task 4-to-Task 5 and Task 13 handoffs plus independent
   post-coupling recount, and the distinct joint-local-max oversized Run's catalog-layer
   selected binding plus its later S9 and S10/zero-allocation behavior;
3. the two activation blockers are enforced: same-owner identity conflict child rank
   zero, and no positive artifact-commit capability without zero-residual abort;
4. security review finds no caller path/value/native-error/raw-byte leak or capability
   conversion;
5. API review confirms each invalid state is unrepresentable or has one registered
   runtime result, publication has the single gate/lock/lease order, all pre-receipt
   states through private `Index` remain publicly unnameable, the public opaque receipt
   is constructed only after successful release, and no receipt can become a durable-
   read handle;
6. Linux/macOS future adapter gates and Windows fail-closed behavior have the required
   executable evidence;
7. portable tests, formatter, Clippy, build, compile-fail suites, canonical goldens,
   fault matrices, privacy scans, and independent Validator/Reviewer reports pass; and
8. the result is still threshold-free evidence, not a Phase 2 completion or support
   claim.

## Evidence Basis and Limitations

This design follows the project vision, architecture, roadmap, long-term plan,
[ADR 0001](../../adr/0001-standalone-service-boundary.md) through
[ADR 0006](../../adr/0006-license-contribution-policy.md), and the current Foundation
contracts. The consolidated source was independently reviewed at frozen SHA-256
`96655d6bf9ad6909ae7736b99fc3dfb155cd4479469293d620f2375a3d91582c`; that hash is
provenance only and is not required to implement this tracked specification.

Qwen language coverage and performance remain upstream claims. OminiX API reuse is
unverified; the observed sherpa route is offline simulation; llama.cpp audio remains a
changing comparison target. No model, audio, backend, real device, remote provider,
external model API, production filesystem adapter, or approval authority was invoked
or implemented to establish this design. Passing the contract still leaves all four
real-hardware spikes and downstream governance decisions incomplete.
