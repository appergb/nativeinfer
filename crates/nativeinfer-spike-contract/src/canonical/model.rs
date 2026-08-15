#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ScalarId {
    Sha256Digest,
    ImmutableRevision,
    SafeToken,
    OpaqueId,
    SafeReferenceId,
    PortablePathSegmentId,
    PortableRelativeRef,
    EvidenceArtifactStorageKey,
    LanguageTag,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum EnumId {
    FixtureKind,
    MediaClass,
    DurationBucket,
    RedistributionStatus,
    ExecutionArtifactOwner,
    ExecutionRole,
    ComponentRole,
    OperatingSystem,
    Architecture,
    AcceleratorClass,
    MemoryDomain,
    ScenarioKind,
    LegKind,
    ArtifactTargetRole,
    FailureCategory,
    MeasurementUnit,
    AssertionKind,
    UnitKind,
    CompileMode,
    OperationMode,
    NotAttemptedReason,
    UnavailableReason,
    DocumentKind,
}

impl EnumId {
    pub(super) const ALL: &'static [Self] = &[
        Self::FixtureKind,
        Self::MediaClass,
        Self::DurationBucket,
        Self::RedistributionStatus,
        Self::ExecutionArtifactOwner,
        Self::ExecutionRole,
        Self::ComponentRole,
        Self::OperatingSystem,
        Self::Architecture,
        Self::AcceleratorClass,
        Self::MemoryDomain,
        Self::ScenarioKind,
        Self::LegKind,
        Self::ArtifactTargetRole,
        Self::FailureCategory,
        Self::MeasurementUnit,
        Self::AssertionKind,
        Self::UnitKind,
        Self::CompileMode,
        Self::OperationMode,
        Self::NotAttemptedReason,
        Self::UnavailableReason,
        Self::DocumentKind,
    ];
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum IntegerId {
    LiteralOne,
    JsonSafeU64,
    PositiveJsonSafeU64,
    UnixMillis,
    AttemptNumber,
    ThreadCount,
    IterationCount,
    SignalNumber,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum RecordId {
    FixtureDocument,
    ExpectedPolicyDocument,
    RunDocument,
    IndexEntryDocument,
    InputIdentity,
    FixtureSource,
    ReferenceSourceIdentity,
    RightsRecord,
    ArtifactIdentity,
    ComponentIdentity,
    SourceIdentity,
    LogicalModelIdentity,
    ExecutionArtifactIdentity,
    SelectedExecutionArtifact,
    SubjectIdentity,
    ComponentAcquisitionFacts,
    SanitizedBuildRecipe,
    SanitizedToolchainIdentity,
    RedactedEnvironment,
    AcceleratorInventory,
    AcceleratorRecord,
    MemoryPoolRecord,
    SanitizedInvocation,
    InvocationRecord,
    ScenarioEvidence,
    ExecutionLeg,
    ArtifactTarget,
    FailureObservation,
    ScenarioMeasurements,
    Milliseconds,
    ByteCount,
    PoolMemoryBytes,
    RealTimeFactor,
    ComparisonFacts,
    LifecycleIterationSample,
}

impl RecordId {
    pub(super) const ALL: &'static [Self] = &[
        Self::FixtureDocument,
        Self::ExpectedPolicyDocument,
        Self::RunDocument,
        Self::IndexEntryDocument,
        Self::InputIdentity,
        Self::FixtureSource,
        Self::ReferenceSourceIdentity,
        Self::RightsRecord,
        Self::ArtifactIdentity,
        Self::ComponentIdentity,
        Self::SourceIdentity,
        Self::LogicalModelIdentity,
        Self::ExecutionArtifactIdentity,
        Self::SelectedExecutionArtifact,
        Self::SubjectIdentity,
        Self::ComponentAcquisitionFacts,
        Self::SanitizedBuildRecipe,
        Self::SanitizedToolchainIdentity,
        Self::RedactedEnvironment,
        Self::AcceleratorInventory,
        Self::AcceleratorRecord,
        Self::MemoryPoolRecord,
        Self::SanitizedInvocation,
        Self::InvocationRecord,
        Self::ScenarioEvidence,
        Self::ExecutionLeg,
        Self::ArtifactTarget,
        Self::FailureObservation,
        Self::ScenarioMeasurements,
        Self::Milliseconds,
        Self::ByteCount,
        Self::PoolMemoryBytes,
        Self::RealTimeFactor,
        Self::ComparisonFacts,
        Self::LifecycleIterationSample,
    ];
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum SumId {
    SourceRevision,
    PolicyExpectation,
    ReferenceState,
    DigestEncoding,
    Notice,
    ConversionIdentity,
    Acquisition,
    BuildRecipeOption,
    BuildEnvironment,
    BuildOutcome,
    ToolchainRevision,
    InvocationConversion,
    InvocationTarget,
    FixtureIdentity,
    InvocationOption,
    ScenarioInput,
    ScenarioSetup,
    ScenarioOutcome,
    ProcessTermination,
    EvidenceArtifact,
    AccessClass,
    PrivacyClass,
}

impl SumId {
    pub(super) const ALL: &'static [Self] = &[
        Self::SourceRevision,
        Self::PolicyExpectation,
        Self::ReferenceState,
        Self::DigestEncoding,
        Self::Notice,
        Self::ConversionIdentity,
        Self::Acquisition,
        Self::BuildRecipeOption,
        Self::BuildEnvironment,
        Self::BuildOutcome,
        Self::ToolchainRevision,
        Self::InvocationConversion,
        Self::InvocationTarget,
        Self::FixtureIdentity,
        Self::InvocationOption,
        Self::ScenarioInput,
        Self::ScenarioSetup,
        Self::ScenarioOutcome,
        Self::ProcessTermination,
        Self::EvidenceArtifact,
        Self::AccessClass,
        Self::PrivacyClass,
    ];
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum CollectionId {
    LanguageTags,
    ComponentArtifacts,
    SourceArtifacts,
    SelectedExecutionArtifacts,
    SubjectSources,
    RunSubjects,
    RunComponentAcquisitions,
    RecipeDigests,
    BuildRecipeOptions,
    AcquisitionToolchains,
    Accelerators,
    MemoryPools,
    AcceleratorIds,
    InvocationOptions,
    RunInvocations,
    RunScenarios,
    EvidenceArtifacts,
    ExecutionLegs,
    LifecycleIterationSamples,
}

impl CollectionId {
    pub(super) const ALL: &'static [Self] = &[
        Self::LanguageTags,
        Self::ComponentArtifacts,
        Self::SourceArtifacts,
        Self::SelectedExecutionArtifacts,
        Self::SubjectSources,
        Self::RunSubjects,
        Self::RunComponentAcquisitions,
        Self::RecipeDigests,
        Self::BuildRecipeOptions,
        Self::AcquisitionToolchains,
        Self::Accelerators,
        Self::MemoryPools,
        Self::AcceleratorIds,
        Self::InvocationOptions,
        Self::RunInvocations,
        Self::RunScenarios,
        Self::EvidenceArtifacts,
        Self::ExecutionLegs,
        Self::LifecycleIterationSamples,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CanonicalRoot {
    Fixture,
    ExpectedPolicy,
    Run,
    IndexEntry,
}

impl CanonicalRoot {
    pub(super) const fn production_limit(self) -> usize {
        match self {
            Self::Fixture | Self::ExpectedPolicy => 1_048_576,
            Self::Run => 8_388_608,
            Self::IndexEntry => 65_536,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ObservationState {
    Observed,
    NotAttempted,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CanonicalValue<'a> {
    Scalar {
        kind: ScalarId,
        value: &'a str,
    },
    Enumeration {
        kind: EnumId,
        variant: usize,
    },
    Unsigned {
        kind: IntegerId,
        value: u64,
    },
    Signed(i64),
    Boolean(bool),
    Record {
        kind: RecordId,
        fields: &'a [CanonicalValue<'a>],
    },
    Sum {
        kind: SumId,
        variant: usize,
        fields: &'a [CanonicalValue<'a>],
    },
    Observation {
        state: ObservationState,
        payload: &'a CanonicalValue<'a>,
    },
    Collection {
        kind: CollectionId,
        elements: &'a [CanonicalValue<'a>],
    },
}

impl<'a> CanonicalValue<'a> {
    pub(super) const fn scalar(kind: ScalarId, value: &'a str) -> Self {
        Self::Scalar { kind, value }
    }

    pub(super) const fn enumeration(kind: EnumId, variant: usize) -> Self {
        Self::Enumeration { kind, variant }
    }

    pub(super) const fn unsigned(kind: IntegerId, value: u64) -> Self {
        Self::Unsigned { kind, value }
    }

    pub(super) const fn signed(value: i64) -> Self {
        Self::Signed(value)
    }

    pub(super) const fn boolean(value: bool) -> Self {
        Self::Boolean(value)
    }

    pub(super) const fn record(kind: RecordId, fields: &'a [Self]) -> Self {
        Self::Record { kind, fields }
    }

    pub(super) const fn sum(kind: SumId, variant: usize, fields: &'a [Self]) -> Self {
        Self::Sum {
            kind,
            variant,
            fields,
        }
    }

    pub(super) const fn observation(state: ObservationState, payload: &'a Self) -> Self {
        Self::Observation { state, payload }
    }

    pub(super) const fn collection(kind: CollectionId, elements: &'a [Self]) -> Self {
        Self::Collection { kind, elements }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct CanonicalDocument<'a> {
    root: CanonicalRoot,
    fields: &'a [CanonicalValue<'a>],
}

impl<'a> CanonicalDocument<'a> {
    pub(super) const fn new(root: CanonicalRoot, fields: &'a [CanonicalValue<'a>]) -> Self {
        Self { root, fields }
    }

    pub(super) const fn root(&self) -> CanonicalRoot {
        self.root
    }

    pub(super) const fn fields(&self) -> &'a [CanonicalValue<'a>] {
        self.fields
    }
}
