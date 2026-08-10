use nativeinfer_spike_contract::{
    AcceleratorInventory, AcceleratorRecord, AcquisitionDraft, ArtifactIdentity, ArtifactTarget,
    BuildEnvironment, BuildOutcome, BuildRecipeOption, ByteCount, ComparisonFacts,
    ComponentAcquisitionFactsDraft, ComponentIdentity, ConversionIdentity, DigestEncoding,
    EvidenceArtifact, ExecutionArtifactIdentityDraft, ExecutionLeg, ExpectedPolicyDraft,
    FailureObservation, FixtureDraft, FixtureIdentity, FixtureSource, InputIdentity,
    InvocationConversion, InvocationOption, InvocationRecordDraft, InvocationTarget,
    LifecycleIterationSample, LogicalModelIdentity, MemoryPoolRecord, Milliseconds, Notice,
    Observation, PolicyExpectation, PoolMemoryBytes, RealTimeFactor, RedactedEnvironment,
    ReferenceSourceIdentity, ReferenceState, RightsRecord, RunDraft, SanitizedBuildRecipeDraft,
    SanitizedInvocationDraft, SanitizedToolchainIdentity, ScenarioEvidence, ScenarioInput,
    ScenarioMeasurements, ScenarioOutcome, ScenarioSetup, SelectedExecutionArtifact,
    SourceIdentity, SourceRevision, SubjectIdentityDraft, ToolchainRevision,
};

fn require_clone<T: Clone>() {}

fn require_copy<T: Copy>() {}

fn require_debug<T: std::fmt::Debug>() {}

fn require_display<T: std::fmt::Display>() {}

fn require_serialize<T: serde::Serialize>() {}

fn require_deserialize<T: for<'de> serde::Deserialize<'de>>() {}

fn require_default<T: Default>() {}

fn require_from_str<T: std::str::FromStr>() {}

fn require_as_ref<T: AsRef<str>>() {}

fn require_deref<T: std::ops::Deref>() {}

fn require_from_string<T: From<String>>() {}

fn require_try_from_string<T: TryFrom<String>>() {}

fn require_partial_eq<T: PartialEq>() {}

fn require_eq<T: Eq>() {}

fn require_partial_ord<T: PartialOrd>() {}

fn require_ord<T: Ord>() {}

fn require_hash<T: std::hash::Hash>() {}

macro_rules! require_forbidden_traits {
    ($($surface:ty),+ $(,)?) => {
        $(
            require_clone::<$surface>();
            require_copy::<$surface>();
            require_debug::<$surface>();
            require_display::<$surface>();
            require_serialize::<$surface>();
            require_deserialize::<$surface>();
            require_default::<$surface>();
            require_from_str::<$surface>();
            require_as_ref::<$surface>();
            require_deref::<$surface>();
            require_from_string::<$surface>();
            require_partial_eq::<$surface>();
            require_eq::<$surface>();
            require_partial_ord::<$surface>();
            require_ord::<$surface>();
            require_hash::<$surface>();
        )+
    };
}

macro_rules! require_forbidden_try_from_string {
    ($($surface:ty),+ $(,)?) => {
        $(
            require_try_from_string::<$surface>();
        )+
    };
}

fn main() {
    require_forbidden_traits!(
        FixtureDraft,
        ExpectedPolicyDraft,
        InputIdentity,
        FixtureSource,
        ReferenceSourceIdentity,
        RightsRecord,
        ArtifactIdentity,
        ComponentIdentity,
        SourceIdentity,
        LogicalModelIdentity,
        SelectedExecutionArtifact,
        SanitizedBuildRecipeDraft,
        ExecutionArtifactIdentityDraft,
        SubjectIdentityDraft,
        ComponentAcquisitionFactsDraft,
        SanitizedToolchainIdentity,
        RedactedEnvironment,
        AcceleratorInventory,
        AcceleratorRecord,
        MemoryPoolRecord,
        SanitizedInvocationDraft,
        InvocationRecordDraft,
        ScenarioEvidence,
        ExecutionLeg,
        ArtifactTarget,
        LifecycleIterationSample,
        FailureObservation,
        ScenarioMeasurements,
        Milliseconds,
        ByteCount,
        PoolMemoryBytes,
        RealTimeFactor,
        ComparisonFacts,
        RunDraft,
        Observation<()>,
        SourceRevision,
        PolicyExpectation,
        ReferenceState,
        DigestEncoding,
        Notice,
        ConversionIdentity,
        AcquisitionDraft,
        BuildRecipeOption,
        ToolchainRevision,
        BuildEnvironment,
        BuildOutcome,
        InvocationConversion,
        InvocationTarget,
        FixtureIdentity,
        InvocationOption,
        ScenarioInput,
        ScenarioSetup,
        ScenarioOutcome,
        nativeinfer_spike_contract::ProcessTermination,
        EvidenceArtifact,
    );
    require_forbidden_try_from_string!(
        FixtureDraft,
        ExpectedPolicyDraft,
        InputIdentity,
        FixtureSource,
        ReferenceSourceIdentity,
        RightsRecord,
        ArtifactIdentity,
        ComponentIdentity,
        SourceIdentity,
        LogicalModelIdentity,
        SelectedExecutionArtifact,
        SanitizedBuildRecipeDraft,
        ExecutionArtifactIdentityDraft,
        SubjectIdentityDraft,
        ComponentAcquisitionFactsDraft,
        SanitizedToolchainIdentity,
        RedactedEnvironment,
        AcceleratorInventory,
        AcceleratorRecord,
        MemoryPoolRecord,
        SanitizedInvocationDraft,
        InvocationRecordDraft,
        ScenarioEvidence,
        ExecutionLeg,
        ArtifactTarget,
        LifecycleIterationSample,
        FailureObservation,
        ScenarioMeasurements,
        Milliseconds,
        ByteCount,
        PoolMemoryBytes,
        RealTimeFactor,
        ComparisonFacts,
        RunDraft,
        Observation<()>,
        SourceRevision,
        PolicyExpectation,
        ReferenceState,
        DigestEncoding,
        Notice,
        ConversionIdentity,
        AcquisitionDraft,
        BuildRecipeOption,
        ToolchainRevision,
        BuildEnvironment,
        BuildOutcome,
        InvocationConversion,
        InvocationTarget,
        FixtureIdentity,
        InvocationOption,
        ScenarioInput,
        ScenarioSetup,
        ScenarioOutcome,
        nativeinfer_spike_contract::ProcessTermination,
        EvidenceArtifact,
    );
}
