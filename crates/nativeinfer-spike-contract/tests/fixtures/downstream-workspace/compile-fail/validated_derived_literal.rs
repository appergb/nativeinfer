use nativeinfer_spike_contract::{
    AcceleratorClass, AccessClass, Acquisition, Architecture, ArtifactTargetRole, AssertionKind,
    BuildEnvironment, BuildOutcome, BuildRecipeOption, ByteCount, CompileMode,
    ComponentAcquisitionFacts, ComponentIdentity, ComponentRole, ConversionIdentity, DigestRole,
    DocumentKind, DurationBucket, ExecutionArtifactIdentity, ExecutionArtifactOwner, ExecutionRole,
    FailureCategory, FixtureIdentity, FixtureKind, GovernedObjectKind, ImmutableRevision,
    InvocationConversion, InvocationOption, InvocationRecord, InvocationTarget, LegKind,
    LogicalModelIdentity, MeasurementUnit, MediaClass, MemoryDomain, Milliseconds,
    NotAttemptedReason, Observation, OpaqueId, OperatingSystem, OperationMode, PrivacyClass,
    RedistributionStatus, SafeReferenceId, SafeToken, SanitizedBuildRecipe, SanitizedInvocation,
    SanitizedToolchainIdentity, ScenarioKind, SelectedExecutionArtifact, Sha256Digest,
    SourceIdentity, SubjectIdentity, UnavailableReason, UnitKind,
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

macro_rules! require_scalar_forbidden_traits {
    ($($surface:ty),+ $(,)?) => {
        $(
            require_default::<$surface>();
            require_ord::<$surface>();
            require_display::<$surface>();
            require_serialize::<$surface>();
            require_deserialize::<$surface>();
            require_from_str::<$surface>();
            require_as_ref::<$surface>();
            require_deref::<$surface>();
            require_from_string::<$surface>();
        )+
    };
}

macro_rules! require_forbidden_partial_ord {
    ($($surface:ty),+ $(,)?) => {
        $(
            require_partial_ord::<$surface>();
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

fn construct_sanitized_build_recipe(
    recipe_template_id: SafeReferenceId,
    recipe_template_revision: ImmutableRevision,
    input_artifact_content_set_sha256s: Vec<Sha256Digest>,
    options: Vec<BuildRecipeOption>,
    canonical_recipe_sha256: Sha256Digest,
) {
    let _ = SanitizedBuildRecipe {
        recipe_template_id,
        recipe_template_revision,
        input_artifact_content_set_sha256s,
        options,
        canonical_recipe_sha256,
    };
}

fn construct_execution_artifact_identity(
    owner: ExecutionArtifactOwner,
    execution_format_id: SafeToken,
    relevant_quantization_id: SafeToken,
    selected_artifacts: Vec<SelectedExecutionArtifact>,
    selected_artifact_content_set_sha256: Sha256Digest,
) {
    let _ = ExecutionArtifactIdentity {
        owner,
        execution_format_id,
        relevant_quantization_id,
        selected_artifacts,
        selected_artifact_content_set_sha256,
    };
}

fn construct_subject_identity(
    subject_id: OpaqueId,
    logical_model: LogicalModelIdentity,
    model: ComponentIdentity,
    runtime: ComponentIdentity,
    conversion: ConversionIdentity,
    execution_artifact: ExecutionArtifactIdentity,
    sources: Vec<SourceIdentity>,
    implementation_id: SafeToken,
) {
    let _ = SubjectIdentity {
        subject_id,
        logical_model,
        model,
        runtime,
        conversion,
        execution_artifact,
        sources,
        implementation_id,
    };
}

fn construct_acquisition(
    source: SourceIdentity,
    recipe: SanitizedBuildRecipe,
    toolchains: Vec<SanitizedToolchainIdentity>,
    build_environment: BuildEnvironment,
    build_outcome: Observation<BuildOutcome>,
    clean_build_duration: Observation<Milliseconds>,
    bundle_size: Observation<ByteCount>,
    acquired_artifact_content_set_sha256: Observation<Sha256Digest>,
) {
    let _ = Acquisition::SourceBuild {
        source,
        recipe,
        toolchains,
        build_environment,
        build_outcome,
        clean_build_duration,
        bundle_size,
        acquired_artifact_content_set_sha256,
    };
}

fn construct_component_acquisition_facts(
    component_role: ComponentRole,
    component_id: OpaqueId,
    component_revision: ImmutableRevision,
    component_artifact_content_set_sha256: Sha256Digest,
    acquisition: Acquisition,
) {
    let _ = ComponentAcquisitionFacts {
        component_role,
        component_id,
        component_revision,
        component_artifact_content_set_sha256,
        acquisition,
    };
}

fn construct_sanitized_invocation(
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
) {
    let _ = SanitizedInvocation {
        invocation_id,
        command_template_id,
        command_template_revision,
        runner_artifact_content_set_sha256,
        subject_id,
        logical_model,
        runtime_artifact_content_set_sha256,
        conversion,
        execution_artifact,
        target,
        fixture_identity,
        options,
    };
}

fn construct_invocation_record(
    invocation: SanitizedInvocation,
    sanitized_invocation_sha256: Sha256Digest,
) {
    let _ = InvocationRecord {
        invocation,
        sanitized_invocation_sha256,
    };
}

fn access_sanitized_build_recipe_fields(value: &SanitizedBuildRecipe) {
    let _ = &value.recipe_template_id;
    let _ = &value.recipe_template_revision;
    let _ = &value.input_artifact_content_set_sha256s;
    let _ = &value.options;
    let _ = &value.canonical_recipe_sha256;
}

fn access_execution_artifact_identity_fields(value: &ExecutionArtifactIdentity) {
    let _ = &value.owner;
    let _ = &value.execution_format_id;
    let _ = &value.relevant_quantization_id;
    let _ = &value.selected_artifacts;
    let _ = &value.selected_artifact_content_set_sha256;
}

fn access_subject_identity_fields(value: &SubjectIdentity) {
    let _ = &value.subject_id;
    let _ = &value.logical_model;
    let _ = &value.model;
    let _ = &value.runtime;
    let _ = &value.conversion;
    let _ = &value.execution_artifact;
    let _ = &value.sources;
    let _ = &value.implementation_id;
}

fn access_acquisition_fields(value: &Acquisition) {
    let _ = &value.kind;
}

fn access_component_acquisition_facts_fields(value: &ComponentAcquisitionFacts) {
    let _ = &value.component_role;
    let _ = &value.component_id;
    let _ = &value.component_revision;
    let _ = &value.component_artifact_content_set_sha256;
    let _ = &value.acquisition;
}

fn access_sanitized_invocation_fields(value: &SanitizedInvocation) {
    let _ = &value.invocation_id;
    let _ = &value.command_template_id;
    let _ = &value.command_template_revision;
    let _ = &value.runner_artifact_content_set_sha256;
    let _ = &value.subject_id;
    let _ = &value.logical_model;
    let _ = &value.runtime_artifact_content_set_sha256;
    let _ = &value.conversion;
    let _ = &value.execution_artifact;
    let _ = &value.target;
    let _ = &value.fixture_identity;
    let _ = &value.options;
}

fn access_invocation_record_fields(value: &InvocationRecord) {
    let _ = &value.invocation;
    let _ = &value.sanitized_invocation_sha256;
}

fn construct_validated_derived_with_public_new() {
    let _ = SanitizedBuildRecipe::new();
    let _ = ExecutionArtifactIdentity::new();
    let _ = SubjectIdentity::new();
    let _ = Acquisition::new();
    let _ = ComponentAcquisitionFacts::new();
    let _ = SanitizedInvocation::new();
    let _ = InvocationRecord::new();
}

fn main() {
    require_forbidden_traits!(
        SanitizedBuildRecipe,
        ExecutionArtifactIdentity,
        SubjectIdentity,
        Acquisition,
        ComponentAcquisitionFacts,
        SanitizedInvocation,
        InvocationRecord,
    );
    require_forbidden_try_from_string!(
        SanitizedBuildRecipe,
        ExecutionArtifactIdentity,
        SubjectIdentity,
        Acquisition,
        ComponentAcquisitionFacts,
        SanitizedInvocation,
        InvocationRecord,
    );
    require_scalar_forbidden_traits!(
        DocumentKind,
        FixtureKind,
        MediaClass,
        DurationBucket,
        AssertionKind,
        RedistributionStatus,
        ComponentRole,
        ExecutionArtifactOwner,
        ArtifactTargetRole,
        ExecutionRole,
        OperatingSystem,
        Architecture,
        MemoryDomain,
        AcceleratorClass,
        ScenarioKind,
        LegKind,
        FailureCategory,
        UnitKind,
        OperationMode,
        CompileMode,
        NotAttemptedReason,
        UnavailableReason,
        MeasurementUnit,
        AccessClass,
        PrivacyClass,
        GovernedObjectKind,
        DigestRole,
    );
    require_forbidden_partial_ord!(
        DocumentKind,
        FixtureKind,
        MediaClass,
        DurationBucket,
        AssertionKind,
        RedistributionStatus,
        ComponentRole,
        ExecutionArtifactOwner,
        ArtifactTargetRole,
        ExecutionRole,
        OperatingSystem,
        Architecture,
        MemoryDomain,
        AcceleratorClass,
        ScenarioKind,
        LegKind,
        FailureCategory,
        UnitKind,
        OperationMode,
        CompileMode,
        NotAttemptedReason,
        UnavailableReason,
        MeasurementUnit,
        AccessClass,
        PrivacyClass,
        GovernedObjectKind,
        DigestRole,
    );
    require_forbidden_try_from_string!(
        DocumentKind,
        FixtureKind,
        MediaClass,
        DurationBucket,
        AssertionKind,
        RedistributionStatus,
        ComponentRole,
        ExecutionArtifactOwner,
        ArtifactTargetRole,
        ExecutionRole,
        OperatingSystem,
        Architecture,
        MemoryDomain,
        AcceleratorClass,
        ScenarioKind,
        LegKind,
        FailureCategory,
        UnitKind,
        OperationMode,
        CompileMode,
        NotAttemptedReason,
        UnavailableReason,
        MeasurementUnit,
        AccessClass,
        PrivacyClass,
        GovernedObjectKind,
        DigestRole,
    );
}
