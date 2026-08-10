use crate::primitives::{
    AttemptNumber, EvidenceArtifactStorageKey, ExitCode, ImmutableRevision, JsonSafeU64,
    LanguageTag, OpaqueId, PortablePathSegmentId, PortableRelativeRef, SafeReferenceId, SafeToken,
    Sha256Digest, SignalNumber, UnixMillis,
};

macro_rules! scalar_enum {
    ($name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }
        }
    };
}

scalar_enum!(DocumentKind {
    Fixture => "fixture",
    ExpectedPolicy => "expected_policy",
    Run => "run",
    IndexEntry => "index_entry",
});

scalar_enum!(FixtureKind {
    Speech => "speech",
    Silence => "silence",
    InvalidMedia => "invalid_media",
    LongAudio => "long_audio",
    CancelBoundary => "cancel_boundary",
});

scalar_enum!(MediaClass {
    Audio => "audio",
    InvalidBytes => "invalid_bytes",
});

scalar_enum!(DurationBucket {
    NotAudio => "not_audio",
    Under30Seconds => "under_30_seconds",
    Between30SecondsAnd5Minutes => "between_30_seconds_and_5_minutes",
    Over5Minutes => "over_5_minutes",
    NotRecorded => "not_recorded",
});

scalar_enum!(AssertionKind {
    RecognizeSpeech => "recognize_speech",
    RecognizeSilence => "recognize_silence",
    RejectInvalidMedia => "reject_invalid_media",
    HandleLongAudio => "handle_long_audio",
    CancellationBoundary => "cancellation_boundary",
});

scalar_enum!(RedistributionStatus {
    Pending => "pending",
    Approved => "approved",
    Denied => "denied",
});

scalar_enum!(ComponentRole {
    Model => "model",
    Runtime => "runtime",
    Runner => "runner",
    Conversion => "conversion",
});

scalar_enum!(ExecutionArtifactOwner {
    Model => "model",
    Conversion => "conversion",
});

scalar_enum!(ArtifactTargetRole {
    Model => "model",
    Conversion => "conversion",
});

scalar_enum!(ExecutionRole {
    ModelPayload => "model_payload",
    Tokenizer => "tokenizer",
    Configuration => "configuration",
    Adapter => "adapter",
    Auxiliary => "auxiliary",
});

scalar_enum!(OperatingSystem {
    Macos => "macos",
    Windows => "windows",
    Linux => "linux",
});

scalar_enum!(Architecture {
    Aarch64 => "aarch64",
    X86_64 => "x86_64",
});

scalar_enum!(MemoryDomain {
    System => "system",
    Unified => "unified",
    DeviceLocal => "device_local",
});

scalar_enum!(AcceleratorClass {
    IntegratedGpu => "integrated_gpu",
    NeuralProcessor => "neural_processor",
    DiscreteGpu => "discrete_gpu",
    Other => "other",
});

scalar_enum!(ScenarioKind {
    Probe => "probe",
    Validate => "validate",
    Load => "load",
    Infer => "infer",
    Stream => "stream",
    Cancel => "cancel",
    Metrics => "metrics",
    Unload => "unload",
    InvalidMedia => "invalid_media",
    LongAudio => "long_audio",
    OomSimulation => "oom_simulation",
    CorruptModel => "corrupt_model",
    CrashRecovery => "crash_recovery",
    RepeatedLoadUnload => "repeated_load_unload",
    CpuFallback => "cpu_fallback",
});

scalar_enum!(LegKind {
    Primary => "primary",
    Fallback => "fallback",
    Recovery => "recovery",
});

scalar_enum!(FailureCategory {
    InputRejected => "input_rejected",
    ArtifactInvalid => "artifact_invalid",
    ArtifactMissing => "artifact_missing",
    BuildFailed => "build_failed",
    LoadFailed => "load_failed",
    OutOfMemory => "out_of_memory",
    CancellationFailed => "cancellation_failed",
    RuntimeError => "runtime_error",
    RunnerCrash => "runner_crash",
    Timeout => "timeout",
    UnsupportedOperation => "unsupported_operation",
    MeasurementFailed => "measurement_failed",
});

scalar_enum!(UnitKind {
    UnicodeScalar => "unicode_scalar",
    GraphemeCluster => "grapheme_cluster",
    Word => "word",
    Segment => "segment",
});

scalar_enum!(OperationMode {
    File => "file",
    Batch => "batch",
    Offline => "offline",
    SimulatedStreaming => "simulated_streaming",
    Streaming => "streaming",
});

scalar_enum!(CompileMode {
    Debug => "debug",
    Release => "release",
});

scalar_enum!(NotAttemptedReason {
    NotRun => "not_run",
    NotSupportedByRunner => "not_supported_by_runner",
    NotApplicable => "not_applicable",
});

scalar_enum!(UnavailableReason {
    SetupFailed => "setup_failed",
    MeasurementFailed => "measurement_failed",
    WithheldForPrivacy => "withheld_for_privacy",
});

scalar_enum!(MeasurementUnit {
    Milliseconds => "milliseconds",
    Bytes => "bytes",
    RuntimeMsPerAudioMs => "runtime_ms_per_audio_ms",
});

scalar_enum!(AccessClass {
    RepositorySafe => "repository_safe",
    Controlled => "controlled",
    Withheld => "withheld",
});

scalar_enum!(PrivacyClass {
    PublicNonSensitive => "public_non_sensitive",
    NonPersonalControlled => "non_personal_controlled",
    ConsentedRestricted => "consented_restricted",
    Withheld => "withheld",
});

scalar_enum!(GovernedObjectKind {
    FixtureSource => "fixture_source",
    ExpectedReference => "expected_reference",
    Component => "component",
    ComponentArtifact => "component_artifact",
    Source => "source",
    SourceArtifact => "source_artifact",
});

scalar_enum!(DigestRole {
    PolicyReference => "policy_reference",
    ComparisonReference => "comparison_reference",
    ComparisonHypothesis => "comparison_hypothesis",
    NormalizedOutputArtifact => "normalized_output_artifact",
});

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

pub struct InputIdentity {
    pub content_sha256: Sha256Digest,
    pub size_bytes: JsonSafeU64,
    pub media_class: MediaClass,
    pub duration_bucket: DurationBucket,
    pub language_tags: Vec<LanguageTag>,
}

pub struct FixtureSource {
    pub source_id: SafeReferenceId,
    pub identity: SourceRevision,
    pub rights: RightsRecord,
}

pub struct ReferenceSourceIdentity {
    pub source_id: SafeReferenceId,
    pub identity: SourceRevision,
}

pub struct RightsRecord {
    pub license_id: SafeReferenceId,
    pub review_reference_id: SafeReferenceId,
    pub redistribution_status: RedistributionStatus,
    pub notice: Notice,
}

pub struct ArtifactIdentity {
    pub artifact_ref: PortableRelativeRef,
    pub size_bytes: JsonSafeU64,
    pub sha256: Sha256Digest,
    pub metadata_access_class: AccessClass,
    pub rights: RightsRecord,
}

pub struct ComponentIdentity {
    pub component_id: OpaqueId,
    pub revision: ImmutableRevision,
    pub artifacts: Vec<ArtifactIdentity>,
    pub artifact_content_set_sha256: Sha256Digest,
    pub own_metadata_access_class: AccessClass,
    pub rights: RightsRecord,
}

pub struct SourceIdentity {
    pub source_id: SafeReferenceId,
    pub identity: SourceRevision,
    pub artifacts: Vec<ArtifactIdentity>,
    pub artifact_content_set_sha256: Sha256Digest,
    pub metadata_access_class: AccessClass,
    pub rights: RightsRecord,
}

pub struct LogicalModelIdentity {
    pub component_id: OpaqueId,
    pub component_revision: ImmutableRevision,
    pub artifact_content_set_sha256: Sha256Digest,
}

pub struct SelectedExecutionArtifact {
    pub artifact_ref: PortableRelativeRef,
    pub sha256: Sha256Digest,
    pub size_bytes: JsonSafeU64,
    pub execution_role: ExecutionRole,
}

pub struct SanitizedBuildRecipeDraft {
    pub recipe_template_id: SafeReferenceId,
    pub recipe_template_revision: ImmutableRevision,
    pub input_artifact_content_set_sha256s: Vec<Sha256Digest>,
    pub options: Vec<BuildRecipeOption>,
}

pub struct ExecutionArtifactIdentityDraft {
    pub owner: ExecutionArtifactOwner,
    pub execution_format_id: SafeToken,
    pub relevant_quantization_id: SafeToken,
    pub selected_artifacts: Vec<SelectedExecutionArtifact>,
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

pub struct ComponentAcquisitionFactsDraft {
    pub component_role: ComponentRole,
    pub component_id: OpaqueId,
    pub component_revision: ImmutableRevision,
    pub component_artifact_content_set_sha256: Sha256Digest,
    pub acquisition: AcquisitionDraft,
}

pub struct SanitizedToolchainIdentity {
    pub tool_id: SafeToken,
    pub version_id: SafeToken,
    pub target_os: OperatingSystem,
    pub target_arch: Architecture,
    pub revision_state: ToolchainRevision,
}

pub struct RedactedEnvironment {
    pub os: OperatingSystem,
    pub arch: Architecture,
    pub os_version_id: SafeToken,
    pub cpu_family_id: SafeToken,
    pub accelerator_inventory: Observation<AcceleratorInventory>,
    pub memory_pools: Vec<MemoryPoolRecord>,
}

pub struct AcceleratorInventory {
    pub accelerators: Vec<AcceleratorRecord>,
}

pub struct AcceleratorRecord {
    pub accelerator_id: OpaqueId,
    pub class: AcceleratorClass,
    pub vendor_id: SafeToken,
    pub family_id: SafeToken,
    pub driver_version_id: Observation<SafeToken>,
    pub runtime_version_id: Observation<SafeToken>,
}

pub struct MemoryPoolRecord {
    pub pool_id: OpaqueId,
    pub domain: MemoryDomain,
    pub accelerator_ids: Vec<OpaqueId>,
    pub installed: Observation<ByteCount>,
    pub usable: Observation<ByteCount>,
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
}

pub struct ScenarioEvidence {
    pub scenario: ScenarioKind,
    pub attempt_number: AttemptNumber,
    pub input: ScenarioInput,
    pub setup: ScenarioSetup,
    pub execution_legs: Vec<ExecutionLeg>,
}

pub struct ExecutionLeg {
    pub leg_kind: LegKind,
    pub invocation_id: OpaqueId,
    pub outcome: Observation<ScenarioOutcome>,
    pub measurements: ScenarioMeasurements,
    pub comparison: Observation<ComparisonFacts>,
}

pub struct ArtifactTarget {
    pub component_role: ArtifactTargetRole,
    pub component_id: OpaqueId,
    pub component_revision: ImmutableRevision,
    pub artifact_ref: PortableRelativeRef,
    pub artifact_sha256: Sha256Digest,
}

pub struct LifecycleIterationSample {
    pub iteration_number: JsonSafeU64,
    pub post_load_memory: Observation<PoolMemoryBytes>,
    pub post_unload_memory: Observation<PoolMemoryBytes>,
}

pub struct FailureObservation {
    pub category: FailureCategory,
    pub runner_code: SafeToken,
}

pub struct ScenarioMeasurements {
    pub cold_start_duration: Observation<Milliseconds>,
    pub load_duration: Observation<Milliseconds>,
    pub input_audio_duration: Observation<Milliseconds>,
    pub inference_duration: Observation<Milliseconds>,
    pub cancellation_latency: Observation<Milliseconds>,
    pub unload_duration: Observation<Milliseconds>,
    pub peak_memory: Observation<PoolMemoryBytes>,
    pub steady_memory: Observation<PoolMemoryBytes>,
    pub real_time_factor: Observation<RealTimeFactor>,
}

pub struct Milliseconds {
    pub value: JsonSafeU64,
    pub unit: MeasurementUnit,
    pub method_id: SafeReferenceId,
}

pub struct ByteCount {
    pub value: JsonSafeU64,
    pub unit: MeasurementUnit,
    pub method_id: SafeReferenceId,
}

pub struct PoolMemoryBytes {
    pub pool_id: OpaqueId,
    pub value: JsonSafeU64,
    pub unit: MeasurementUnit,
    pub method_id: SafeReferenceId,
}

pub struct RealTimeFactor {
    pub numerator_runtime_ms: JsonSafeU64,
    pub denominator_audio_ms: JsonSafeU64,
    pub unit: MeasurementUnit,
    pub method_id: SafeReferenceId,
}

pub struct ComparisonFacts {
    pub algorithm_id: SafeToken,
    pub algorithm_revision: ImmutableRevision,
    pub normalization_policy_id: SafeReferenceId,
    pub normalization_policy_revision: ImmutableRevision,
    pub unit_kind: UnitKind,
    pub digest_encoding: DigestEncoding,
    pub selected_artifact_content_set_sha256: Sha256Digest,
    pub reference_content_sha256: Sha256Digest,
    pub hypothesis_content_sha256: Sha256Digest,
    pub digest_export_review_id: SafeReferenceId,
    pub reference_unit_count: JsonSafeU64,
    pub hypothesis_unit_count: JsonSafeU64,
    pub insertion_count: JsonSafeU64,
    pub deletion_count: JsonSafeU64,
    pub substitution_count: JsonSafeU64,
    pub exact_match: bool,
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

pub enum Observation<T> {
    Observed(T),
    NotAttempted(NotAttemptedReason),
    Unavailable(UnavailableReason),
}

pub enum SourceRevision {
    ImmutableRevision { revision: ImmutableRevision },
    ContentDigest { sha256: Sha256Digest },
}

#[allow(
    clippy::large_enum_variant,
    reason = "exact public construction manifest requires inline payloads"
)]
pub enum PolicyExpectation {
    ReferenceComparison {
        assertion_kind: AssertionKind,
        reference_state: ReferenceState,
        normalization_policy_id: SafeReferenceId,
        normalization_policy_revision: ImmutableRevision,
        unit_kind: UnitKind,
        digest_encoding: DigestEncoding,
    },
    Structural {
        assertion_kind: AssertionKind,
    },
}

pub enum ReferenceState {
    Available {
        reference_content_sha256: Sha256Digest,
        source: ReferenceSourceIdentity,
        rights: RightsRecord,
        privacy_class: PrivacyClass,
        access_class: AccessClass,
    },
    Withheld {
        controlled_reference_id: SafeReferenceId,
        reference_content_sha256: Sha256Digest,
        source: ReferenceSourceIdentity,
        rights: RightsRecord,
        privacy_class: PrivacyClass,
        access_class: AccessClass,
    },
}

pub enum DigestEncoding {
    CanonicalJsonStringArray,
}

pub enum Notice {
    NotRequired {
        review_reference_id: SafeReferenceId,
    },
    Pending {
        review_reference_id: SafeReferenceId,
    },
    Present {
        review_reference_id: SafeReferenceId,
        notice_sha256: Sha256Digest,
    },
}

#[allow(
    clippy::large_enum_variant,
    reason = "exact public construction manifest requires inline payloads"
)]
pub enum ConversionIdentity {
    NotUsed,
    Used { component: ComponentIdentity },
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

pub enum BuildRecipeOption {
    Feature {
        feature_id: SafeToken,
        enabled: bool,
    },
    Target {
        os: OperatingSystem,
        arch: Architecture,
    },
    Profile {
        profile_id: SafeToken,
    },
    CompileMode {
        mode: CompileMode,
    },
}

pub enum ToolchainRevision {
    PinnedSource {
        revision: ImmutableRevision,
    },
    ReleaseOnly {
        review_reference_id: SafeReferenceId,
    },
}

pub enum BuildEnvironment {
    SameAsRun,
    RedactedBuildHost {
        os: OperatingSystem,
        arch: Architecture,
        os_version_id: SafeToken,
        cpu_family_id: SafeToken,
    },
}

pub enum BuildOutcome {
    Completed,
    Failed { failure: FailureObservation },
}

pub enum InvocationConversion {
    NotUsed,
    Used {
        artifact_content_set_sha256: Sha256Digest,
    },
}

pub enum InvocationTarget {
    Cpu {
        memory_pool_id: OpaqueId,
    },
    Accelerator {
        accelerator_id: OpaqueId,
        provider_id: SafeToken,
        memory_pool_id: OpaqueId,
    },
}

pub enum FixtureIdentity {
    None,
    Fixture {
        fixture_id: PortablePathSegmentId,
        fixture_version: PortablePathSegmentId,
        content_sha256: Sha256Digest,
        fixture_document_sha256: Sha256Digest,
        expected_policy_sha256: Sha256Digest,
    },
}

pub enum InvocationOption {
    ThreadCount {
        value: JsonSafeU64,
    },
    Feature {
        feature_id: SafeToken,
        enabled: bool,
    },
    OperationMode {
        mode: OperationMode,
    },
}

pub enum ScenarioInput {
    None,
    Fixture {
        fixture_id: PortablePathSegmentId,
        fixture_version: PortablePathSegmentId,
        content_sha256: Sha256Digest,
        fixture_document_sha256: Sha256Digest,
        expected_policy_sha256: Sha256Digest,
    },
}

pub enum ScenarioSetup {
    None,
    OomInjection {
        method_id: SafeReferenceId,
        method_revision: ImmutableRevision,
        budget: PoolMemoryBytes,
    },
    CorruptArtifact {
        target: ArtifactTarget,
        mutation_method_id: SafeReferenceId,
        mutation_method_revision: ImmutableRevision,
        corrupted_artifact_sha256: Sha256Digest,
    },
    CrashTrigger {
        trigger_method_id: SafeReferenceId,
        trigger_method_revision: ImmutableRevision,
    },
    RepeatedLifecycle {
        method_id: SafeReferenceId,
        method_revision: ImmutableRevision,
        iteration_count: JsonSafeU64,
        iteration_samples: Vec<LifecycleIterationSample>,
    },
}

pub enum ScenarioOutcome {
    Completed,
    Cancelled,
    Failed {
        failure: FailureObservation,
    },
    Terminated {
        failure: FailureObservation,
        termination: ProcessTermination,
    },
}

pub enum ProcessTermination {
    ExitCode { code: ExitCode },
    Signal { number: SignalNumber },
    TerminatedWithoutCode,
}

#[allow(
    clippy::large_enum_variant,
    reason = "exact public construction manifest requires inline payloads"
)]
pub enum EvidenceArtifact {
    NormalizedOutputDigest {
        scenario: ScenarioKind,
        attempt_number: AttemptNumber,
        leg_kind: LegKind,
        invocation_id: OpaqueId,
        fixture_id: PortablePathSegmentId,
        fixture_version: PortablePathSegmentId,
        fixture_content_sha256: Sha256Digest,
        fixture_document_sha256: Sha256Digest,
        policy_document_sha256: Sha256Digest,
        normalization_policy_id: SafeReferenceId,
        normalization_policy_revision: ImmutableRevision,
        unit_kind: UnitKind,
        digest_encoding: DigestEncoding,
        normalized_content_sha256: Sha256Digest,
        digest_review_id: SafeReferenceId,
        artifact_sha256: Sha256Digest,
        size_bytes: JsonSafeU64,
        storage_key: EvidenceArtifactStorageKey,
        access_class: AccessClass,
    },
    EventDigest {
        sha256: Sha256Digest,
        size_bytes: JsonSafeU64,
        storage_key: EvidenceArtifactStorageKey,
        access_class: AccessClass,
    },
    MeasurementDigest {
        sha256: Sha256Digest,
        size_bytes: JsonSafeU64,
        storage_key: EvidenceArtifactStorageKey,
        access_class: AccessClass,
    },
    BuildManifestDigest {
        sha256: Sha256Digest,
        size_bytes: JsonSafeU64,
        storage_key: EvidenceArtifactStorageKey,
        access_class: AccessClass,
    },
    NoticeDigest {
        sha256: Sha256Digest,
        size_bytes: JsonSafeU64,
        storage_key: EvidenceArtifactStorageKey,
        access_class: AccessClass,
    },
}

#[allow(
    dead_code,
    reason = "opaque until Task 5 promotion adds document accessors"
)]
pub struct FixtureDocument {
    schema_version: u64,
    document_kind: DocumentKind,
    fixture_id: PortablePathSegmentId,
    fixture_version: PortablePathSegmentId,
    fixture_kind: FixtureKind,
    input_identity: InputIdentity,
    source: FixtureSource,
    privacy_class: PrivacyClass,
    access_class: AccessClass,
    expected_policy_ref: PortableRelativeRef,
}

#[allow(
    dead_code,
    reason = "opaque until Task 5 promotion adds document accessors"
)]
pub struct ExpectedPolicyDocument {
    schema_version: u64,
    document_kind: DocumentKind,
    fixture_id: PortablePathSegmentId,
    fixture_version: PortablePathSegmentId,
    fixture_content_sha256: Sha256Digest,
    expectation: PolicyExpectation,
    access_class: AccessClass,
}

#[allow(
    dead_code,
    reason = "opaque until Task 5 promotion adds document accessors"
)]
pub struct RunDocument {
    schema_version: u64,
    document_kind: DocumentKind,
    run_id: PortablePathSegmentId,
    recorded_at_unix_ms: UnixMillis,
    runner: ComponentIdentity,
    subjects: Vec<SubjectIdentity>,
    component_acquisitions: Vec<ComponentAcquisitionFacts>,
    environment: RedactedEnvironment,
    invocations: Vec<InvocationRecord>,
    scenarios: Vec<ScenarioEvidence>,
    evidence_artifacts: Vec<EvidenceArtifact>,
    access_class: AccessClass,
}

#[allow(
    dead_code,
    reason = "opaque until Task 5 promotion adds document accessors"
)]
pub struct IndexEntryDocument {
    schema_version: u64,
    document_kind: DocumentKind,
    run_id: PortablePathSegmentId,
    run_document_sha256: Sha256Digest,
    run_storage_ref: PortableRelativeRef,
    recorded_at_unix_ms: UnixMillis,
    access_class: AccessClass,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct SanitizedBuildRecipe {
    recipe_template_id: SafeReferenceId,
    recipe_template_revision: ImmutableRevision,
    input_artifact_content_set_sha256s: Vec<Sha256Digest>,
    options: Vec<BuildRecipeOption>,
    canonical_recipe_sha256: Sha256Digest,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct ExecutionArtifactIdentity {
    owner: ExecutionArtifactOwner,
    execution_format_id: SafeToken,
    relevant_quantization_id: SafeToken,
    selected_artifacts: Vec<SelectedExecutionArtifact>,
    selected_artifact_content_set_sha256: Sha256Digest,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct SubjectIdentity {
    subject_id: OpaqueId,
    logical_model: LogicalModelIdentity,
    model: ComponentIdentity,
    runtime: ComponentIdentity,
    conversion: ConversionIdentity,
    execution_artifact: ExecutionArtifactIdentity,
    sources: Vec<SourceIdentity>,
    implementation_id: SafeToken,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct Acquisition {
    kind: AcquisitionKind,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
enum AcquisitionKind {
    SourceBuild {
        source: SourceIdentity,
        recipe: SanitizedBuildRecipe,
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
        recipe: SanitizedBuildRecipe,
        toolchains: Vec<SanitizedToolchainIdentity>,
        build_environment: BuildEnvironment,
        build_outcome: Observation<BuildOutcome>,
        clean_build_duration: Observation<Milliseconds>,
        bundle_size: Observation<ByteCount>,
        acquired_artifact_content_set_sha256: Observation<Sha256Digest>,
    },
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct ComponentAcquisitionFacts {
    component_role: ComponentRole,
    component_id: OpaqueId,
    component_revision: ImmutableRevision,
    component_artifact_content_set_sha256: Sha256Digest,
    acquisition: Acquisition,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct SanitizedInvocation {
    invocation_id: OpaqueId,
    command_template_id: SafeReferenceId,
    command_template_revision: ImmutableRevision,
    runner_artifact_content_set_sha256: Sha256Digest,
    subject_id: OpaqueId,
    logical_model: LogicalModelIdentity,
    runtime_artifact_content_set_sha256: Sha256Digest,
    conversion: InvocationConversion,
    execution_artifact: ExecutionArtifactIdentity,
    target: InvocationTarget,
    fixture_identity: FixtureIdentity,
    options: Vec<InvocationOption>,
}

#[allow(
    dead_code,
    reason = "validated value is constructed during Task 5 promotion"
)]
pub struct InvocationRecord {
    invocation: SanitizedInvocation,
    sanitized_invocation_sha256: Sha256Digest,
}
