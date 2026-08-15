use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, OnceLock};

static DOWNSTREAM_CHECK_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static DOWNSTREAM_TARGET: OnceLock<PathBuf> = OnceLock::new();

const DOCUMENT_SOURCE: &str = include_str!("../src/document.rs");
const LIB_SOURCE: &str = include_str!("../src/lib.rs");
const ERROR_SOURCE: &str = include_str!("../src/error.rs");
const LIMITS_SOURCE: &str = include_str!("../src/limits.rs");
const PRIMITIVES_SOURCE: &str = include_str!("../src/primitives.rs");
const WIRE_SOURCE: &str = include_str!("../src/wire.rs");

const AUXILIARY_SOURCE_MODULES: [(&str, &str); 4] = [
    ("error.rs", ERROR_SOURCE),
    ("limits.rs", LIMITS_SOURCE),
    ("primitives.rs", PRIMITIVES_SOURCE),
    ("wire.rs", WIRE_SOURCE),
];

const EXPECTED_SCALAR_ENUMS: [&str; 27] = [
    "DocumentKind",
    "FixtureKind",
    "MediaClass",
    "DurationBucket",
    "AssertionKind",
    "RedistributionStatus",
    "ComponentRole",
    "ExecutionArtifactOwner",
    "ArtifactTargetRole",
    "ExecutionRole",
    "OperatingSystem",
    "Architecture",
    "MemoryDomain",
    "AcceleratorClass",
    "ScenarioKind",
    "LegKind",
    "FailureCategory",
    "UnitKind",
    "OperationMode",
    "CompileMode",
    "NotAttemptedReason",
    "UnavailableReason",
    "MeasurementUnit",
    "AccessClass",
    "PrivacyClass",
    "GovernedObjectKind",
    "DigestRole",
];

const EXPECTED_PUBLIC_STRUCTS: [&str; 45] = [
    "FixtureDraft",
    "ExpectedPolicyDraft",
    "InputIdentity",
    "FixtureSource",
    "ReferenceSourceIdentity",
    "RightsRecord",
    "ArtifactIdentity",
    "ComponentIdentity",
    "SourceIdentity",
    "LogicalModelIdentity",
    "SelectedExecutionArtifact",
    "SanitizedBuildRecipeDraft",
    "ExecutionArtifactIdentityDraft",
    "SubjectIdentityDraft",
    "ComponentAcquisitionFactsDraft",
    "SanitizedToolchainIdentity",
    "RedactedEnvironment",
    "AcceleratorInventory",
    "AcceleratorRecord",
    "MemoryPoolRecord",
    "SanitizedInvocationDraft",
    "InvocationRecordDraft",
    "ScenarioEvidence",
    "ExecutionLeg",
    "ArtifactTarget",
    "LifecycleIterationSample",
    "FailureObservation",
    "ScenarioMeasurements",
    "Milliseconds",
    "ByteCount",
    "PoolMemoryBytes",
    "RealTimeFactor",
    "ComparisonFacts",
    "RunDraft",
    "FixtureDocument",
    "ExpectedPolicyDocument",
    "RunDocument",
    "IndexEntryDocument",
    "SanitizedBuildRecipe",
    "ExecutionArtifactIdentity",
    "SubjectIdentity",
    "Acquisition",
    "ComponentAcquisitionFacts",
    "SanitizedInvocation",
    "InvocationRecord",
];

const EXPECTED_PUBLIC_STRUCTURAL_ENUMS: [&str; 21] = [
    "Observation",
    "SourceRevision",
    "PolicyExpectation",
    "ReferenceState",
    "DigestEncoding",
    "Notice",
    "ConversionIdentity",
    "AcquisitionDraft",
    "BuildRecipeOption",
    "ToolchainRevision",
    "BuildEnvironment",
    "BuildOutcome",
    "InvocationConversion",
    "InvocationTarget",
    "FixtureIdentity",
    "InvocationOption",
    "ScenarioInput",
    "ScenarioSetup",
    "ScenarioOutcome",
    "ProcessTermination",
    "EvidenceArtifact",
];

const EXPECTED_CONSTRUCTION_RECORD_SCHEMAS: [&str; 34] = [
    "FixtureDraft|pub fixture_id:PortablePathSegmentId;pub fixture_version:PortablePathSegmentId;pub fixture_kind:FixtureKind;pub input_identity:InputIdentity;pub source:FixtureSource;pub privacy_class:PrivacyClass;pub access_class:AccessClass;pub expected_policy_ref:PortableRelativeRef",
    "ExpectedPolicyDraft|pub fixture_id:PortablePathSegmentId;pub fixture_version:PortablePathSegmentId;pub fixture_content_sha256:Sha256Digest;pub expectation:PolicyExpectation;pub access_class:AccessClass",
    "InputIdentity|pub content_sha256:Sha256Digest;pub size_bytes:JsonSafeU64;pub media_class:MediaClass;pub duration_bucket:DurationBucket;pub language_tags:Vec<LanguageTag>",
    "FixtureSource|pub source_id:SafeReferenceId;pub identity:SourceRevision;pub rights:RightsRecord",
    "ReferenceSourceIdentity|pub source_id:SafeReferenceId;pub identity:SourceRevision",
    "RightsRecord|pub license_id:SafeReferenceId;pub review_reference_id:SafeReferenceId;pub redistribution_status:RedistributionStatus;pub notice:Notice",
    "ArtifactIdentity|pub artifact_ref:PortableRelativeRef;pub size_bytes:JsonSafeU64;pub sha256:Sha256Digest;pub metadata_access_class:AccessClass;pub rights:RightsRecord",
    "ComponentIdentity|pub component_id:OpaqueId;pub revision:ImmutableRevision;pub artifacts:Vec<ArtifactIdentity>;pub artifact_content_set_sha256:Sha256Digest;pub own_metadata_access_class:AccessClass;pub rights:RightsRecord",
    "SourceIdentity|pub source_id:SafeReferenceId;pub identity:SourceRevision;pub artifacts:Vec<ArtifactIdentity>;pub artifact_content_set_sha256:Sha256Digest;pub metadata_access_class:AccessClass;pub rights:RightsRecord",
    "LogicalModelIdentity|pub component_id:OpaqueId;pub component_revision:ImmutableRevision;pub artifact_content_set_sha256:Sha256Digest",
    "SelectedExecutionArtifact|pub artifact_ref:PortableRelativeRef;pub sha256:Sha256Digest;pub size_bytes:JsonSafeU64;pub execution_role:ExecutionRole",
    "SanitizedBuildRecipeDraft|pub recipe_template_id:SafeReferenceId;pub recipe_template_revision:ImmutableRevision;pub input_artifact_content_set_sha256s:Vec<Sha256Digest>;pub options:Vec<BuildRecipeOption>",
    "ExecutionArtifactIdentityDraft|pub owner:ExecutionArtifactOwner;pub execution_format_id:SafeToken;pub relevant_quantization_id:SafeToken;pub selected_artifacts:Vec<SelectedExecutionArtifact>",
    "SubjectIdentityDraft|pub subject_id:OpaqueId;pub logical_model:LogicalModelIdentity;pub model:ComponentIdentity;pub runtime:ComponentIdentity;pub conversion:ConversionIdentity;pub execution_artifact:ExecutionArtifactIdentityDraft;pub sources:Vec<SourceIdentity>;pub implementation_id:SafeToken",
    "ComponentAcquisitionFactsDraft|pub component_role:ComponentRole;pub component_id:OpaqueId;pub component_revision:ImmutableRevision;pub component_artifact_content_set_sha256:Sha256Digest;pub acquisition:AcquisitionDraft",
    "SanitizedToolchainIdentity|pub tool_id:SafeToken;pub version_id:SafeToken;pub target_os:OperatingSystem;pub target_arch:Architecture;pub revision_state:ToolchainRevision",
    "RedactedEnvironment|pub os:OperatingSystem;pub arch:Architecture;pub os_version_id:SafeToken;pub cpu_family_id:SafeToken;pub accelerator_inventory:Observation<AcceleratorInventory>;pub memory_pools:Vec<MemoryPoolRecord>",
    "AcceleratorInventory|pub accelerators:Vec<AcceleratorRecord>",
    "AcceleratorRecord|pub accelerator_id:OpaqueId;pub class:AcceleratorClass;pub vendor_id:SafeToken;pub family_id:SafeToken;pub driver_version_id:Observation<SafeToken>;pub runtime_version_id:Observation<SafeToken>",
    "MemoryPoolRecord|pub pool_id:OpaqueId;pub domain:MemoryDomain;pub accelerator_ids:Vec<OpaqueId>;pub installed:Observation<ByteCount>;pub usable:Observation<ByteCount>",
    "SanitizedInvocationDraft|pub invocation_id:OpaqueId;pub command_template_id:SafeReferenceId;pub command_template_revision:ImmutableRevision;pub runner_artifact_content_set_sha256:Sha256Digest;pub subject_id:OpaqueId;pub logical_model:LogicalModelIdentity;pub runtime_artifact_content_set_sha256:Sha256Digest;pub conversion:InvocationConversion;pub execution_artifact:ExecutionArtifactIdentityDraft;pub target:InvocationTarget;pub fixture_identity:FixtureIdentity;pub options:Vec<InvocationOption>",
    "InvocationRecordDraft|pub invocation:SanitizedInvocationDraft",
    "ScenarioEvidence|pub scenario:ScenarioKind;pub attempt_number:AttemptNumber;pub input:ScenarioInput;pub setup:ScenarioSetup;pub execution_legs:Vec<ExecutionLeg>",
    "ExecutionLeg|pub leg_kind:LegKind;pub invocation_id:OpaqueId;pub outcome:Observation<ScenarioOutcome>;pub measurements:ScenarioMeasurements;pub comparison:Observation<ComparisonFacts>",
    "ArtifactTarget|pub component_role:ArtifactTargetRole;pub component_id:OpaqueId;pub component_revision:ImmutableRevision;pub artifact_ref:PortableRelativeRef;pub artifact_sha256:Sha256Digest",
    "LifecycleIterationSample|pub iteration_number:JsonSafeU64;pub post_load_memory:Observation<PoolMemoryBytes>;pub post_unload_memory:Observation<PoolMemoryBytes>",
    "FailureObservation|pub category:FailureCategory;pub runner_code:SafeToken",
    "ScenarioMeasurements|pub cold_start_duration:Observation<Milliseconds>;pub load_duration:Observation<Milliseconds>;pub input_audio_duration:Observation<Milliseconds>;pub inference_duration:Observation<Milliseconds>;pub cancellation_latency:Observation<Milliseconds>;pub unload_duration:Observation<Milliseconds>;pub peak_memory:Observation<PoolMemoryBytes>;pub steady_memory:Observation<PoolMemoryBytes>;pub real_time_factor:Observation<RealTimeFactor>",
    "Milliseconds|pub value:JsonSafeU64;pub unit:MeasurementUnit;pub method_id:SafeReferenceId",
    "ByteCount|pub value:JsonSafeU64;pub unit:MeasurementUnit;pub method_id:SafeReferenceId",
    "PoolMemoryBytes|pub pool_id:OpaqueId;pub value:JsonSafeU64;pub unit:MeasurementUnit;pub method_id:SafeReferenceId",
    "RealTimeFactor|pub numerator_runtime_ms:JsonSafeU64;pub denominator_audio_ms:JsonSafeU64;pub unit:MeasurementUnit;pub method_id:SafeReferenceId",
    "ComparisonFacts|pub algorithm_id:SafeToken;pub algorithm_revision:ImmutableRevision;pub normalization_policy_id:SafeReferenceId;pub normalization_policy_revision:ImmutableRevision;pub unit_kind:UnitKind;pub digest_encoding:DigestEncoding;pub selected_artifact_content_set_sha256:Sha256Digest;pub reference_content_sha256:Sha256Digest;pub hypothesis_content_sha256:Sha256Digest;pub digest_export_review_id:SafeReferenceId;pub reference_unit_count:JsonSafeU64;pub hypothesis_unit_count:JsonSafeU64;pub insertion_count:JsonSafeU64;pub deletion_count:JsonSafeU64;pub substitution_count:JsonSafeU64;pub exact_match:bool",
    "RunDraft|pub run_id:PortablePathSegmentId;pub recorded_at_unix_ms:UnixMillis;pub runner:ComponentIdentity;pub subjects:Vec<SubjectIdentityDraft>;pub component_acquisitions:Vec<ComponentAcquisitionFactsDraft>;pub environment:RedactedEnvironment;pub invocations:Vec<InvocationRecordDraft>;pub scenarios:Vec<ScenarioEvidence>;pub evidence_artifacts:Vec<EvidenceArtifact>;pub access_class:AccessClass",
];

const EXPECTED_DOCUMENT_SHELL_SCHEMAS: [&str; 4] = [
    "FixtureDocument|schema_version:u64;document_kind:DocumentKind;fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;fixture_kind:FixtureKind;input_identity:InputIdentity;source:FixtureSource;privacy_class:PrivacyClass;access_class:AccessClass;expected_policy_ref:PortableRelativeRef",
    "ExpectedPolicyDocument|schema_version:u64;document_kind:DocumentKind;fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;fixture_content_sha256:Sha256Digest;expectation:PolicyExpectation;access_class:AccessClass",
    "RunDocument|schema_version:u64;document_kind:DocumentKind;run_id:PortablePathSegmentId;recorded_at_unix_ms:UnixMillis;runner:ComponentIdentity;subjects:Vec<SubjectIdentity>;component_acquisitions:Vec<ComponentAcquisitionFacts>;environment:RedactedEnvironment;invocations:Vec<InvocationRecord>;scenarios:Vec<ScenarioEvidence>;evidence_artifacts:Vec<EvidenceArtifact>;access_class:AccessClass",
    "IndexEntryDocument|schema_version:u64;document_kind:DocumentKind;run_id:PortablePathSegmentId;run_document_sha256:Sha256Digest;run_storage_ref:PortableRelativeRef;recorded_at_unix_ms:UnixMillis;access_class:AccessClass",
];

const EXPECTED_DERIVED_SHELL_SCHEMAS: [&str; 7] = [
    "SanitizedBuildRecipe|recipe_template_id:SafeReferenceId;recipe_template_revision:ImmutableRevision;input_artifact_content_set_sha256s:Vec<Sha256Digest>;options:Vec<BuildRecipeOption>;canonical_recipe_sha256:Sha256Digest",
    "ExecutionArtifactIdentity|owner:ExecutionArtifactOwner;execution_format_id:SafeToken;relevant_quantization_id:SafeToken;selected_artifacts:Vec<SelectedExecutionArtifact>;selected_artifact_content_set_sha256:Sha256Digest",
    "SubjectIdentity|subject_id:OpaqueId;logical_model:LogicalModelIdentity;model:ComponentIdentity;runtime:ComponentIdentity;conversion:ConversionIdentity;execution_artifact:ExecutionArtifactIdentity;sources:Vec<SourceIdentity>;implementation_id:SafeToken",
    "Acquisition|kind:AcquisitionKind",
    "ComponentAcquisitionFacts|component_role:ComponentRole;component_id:OpaqueId;component_revision:ImmutableRevision;component_artifact_content_set_sha256:Sha256Digest;acquisition:Acquisition",
    "SanitizedInvocation|invocation_id:OpaqueId;command_template_id:SafeReferenceId;command_template_revision:ImmutableRevision;runner_artifact_content_set_sha256:Sha256Digest;subject_id:OpaqueId;logical_model:LogicalModelIdentity;runtime_artifact_content_set_sha256:Sha256Digest;conversion:InvocationConversion;execution_artifact:ExecutionArtifactIdentity;target:InvocationTarget;fixture_identity:FixtureIdentity;options:Vec<InvocationOption>",
    "InvocationRecord|invocation:SanitizedInvocation;sanitized_invocation_sha256:Sha256Digest",
];

const EXPECTED_ACQUISITION_KIND_SCHEMA: &str = "AcquisitionKind|SourceBuild{source:SourceIdentity,recipe:SanitizedBuildRecipe,toolchains:Vec<SanitizedToolchainIdentity>,build_environment:BuildEnvironment,build_outcome:Observation<BuildOutcome>,clean_build_duration:Observation<Milliseconds>,bundle_size:Observation<ByteCount>,acquired_artifact_content_set_sha256:Observation<Sha256Digest>};Prebuilt{source:SourceIdentity,bundle_size:Observation<ByteCount>,acquired_artifact_content_set_sha256:Observation<Sha256Digest>};GeneratedConversion{source:SourceIdentity,recipe:SanitizedBuildRecipe,toolchains:Vec<SanitizedToolchainIdentity>,build_environment:BuildEnvironment,build_outcome:Observation<BuildOutcome>,clean_build_duration:Observation<Milliseconds>,bundle_size:Observation<ByteCount>,acquired_artifact_content_set_sha256:Observation<Sha256Digest>}";

const EXPECTED_STRUCTURAL_SUM_SCHEMAS: [&str; 21] = [
    "Observation<T>|Observed(T);NotAttempted(NotAttemptedReason);Unavailable(UnavailableReason)",
    "SourceRevision|ImmutableRevision{revision:ImmutableRevision};ContentDigest{sha256:Sha256Digest}",
    "PolicyExpectation|ReferenceComparison{assertion_kind:AssertionKind,reference_state:ReferenceState,normalization_policy_id:SafeReferenceId,normalization_policy_revision:ImmutableRevision,unit_kind:UnitKind,digest_encoding:DigestEncoding};Structural{assertion_kind:AssertionKind}",
    "ReferenceState|Available{reference_content_sha256:Sha256Digest,source:ReferenceSourceIdentity,rights:RightsRecord,privacy_class:PrivacyClass,access_class:AccessClass};Withheld{controlled_reference_id:SafeReferenceId,reference_content_sha256:Sha256Digest,source:ReferenceSourceIdentity,rights:RightsRecord,privacy_class:PrivacyClass,access_class:AccessClass}",
    "DigestEncoding|CanonicalJsonStringArray",
    "Notice|NotRequired{review_reference_id:SafeReferenceId};Pending{review_reference_id:SafeReferenceId};Present{review_reference_id:SafeReferenceId,notice_sha256:Sha256Digest}",
    "ConversionIdentity|NotUsed;Used{component:ComponentIdentity}",
    "AcquisitionDraft|SourceBuild{source:SourceIdentity,recipe:SanitizedBuildRecipeDraft,toolchains:Vec<SanitizedToolchainIdentity>,build_environment:BuildEnvironment,build_outcome:Observation<BuildOutcome>,clean_build_duration:Observation<Milliseconds>,bundle_size:Observation<ByteCount>,acquired_artifact_content_set_sha256:Observation<Sha256Digest>};Prebuilt{source:SourceIdentity,bundle_size:Observation<ByteCount>,acquired_artifact_content_set_sha256:Observation<Sha256Digest>};GeneratedConversion{source:SourceIdentity,recipe:SanitizedBuildRecipeDraft,toolchains:Vec<SanitizedToolchainIdentity>,build_environment:BuildEnvironment,build_outcome:Observation<BuildOutcome>,clean_build_duration:Observation<Milliseconds>,bundle_size:Observation<ByteCount>,acquired_artifact_content_set_sha256:Observation<Sha256Digest>}",
    "BuildRecipeOption|Feature{feature_id:SafeToken,enabled:bool};Target{os:OperatingSystem,arch:Architecture};Profile{profile_id:SafeToken};CompileMode{mode:CompileMode}",
    "ToolchainRevision|PinnedSource{revision:ImmutableRevision};ReleaseOnly{review_reference_id:SafeReferenceId}",
    "BuildEnvironment|SameAsRun;RedactedBuildHost{os:OperatingSystem,arch:Architecture,os_version_id:SafeToken,cpu_family_id:SafeToken}",
    "BuildOutcome|Completed;Failed{failure:FailureObservation}",
    "InvocationConversion|NotUsed;Used{artifact_content_set_sha256:Sha256Digest}",
    "InvocationTarget|Cpu{memory_pool_id:OpaqueId};Accelerator{accelerator_id:OpaqueId,provider_id:SafeToken,memory_pool_id:OpaqueId}",
    "FixtureIdentity|None;Fixture{fixture_id:PortablePathSegmentId,fixture_version:PortablePathSegmentId,content_sha256:Sha256Digest,fixture_document_sha256:Sha256Digest,expected_policy_sha256:Sha256Digest}",
    "InvocationOption|ThreadCount{value:JsonSafeU64};Feature{feature_id:SafeToken,enabled:bool};OperationMode{mode:OperationMode}",
    "ScenarioInput|None;Fixture{fixture_id:PortablePathSegmentId,fixture_version:PortablePathSegmentId,content_sha256:Sha256Digest,fixture_document_sha256:Sha256Digest,expected_policy_sha256:Sha256Digest}",
    "ScenarioSetup|None;OomInjection{method_id:SafeReferenceId,method_revision:ImmutableRevision,budget:PoolMemoryBytes};CorruptArtifact{target:ArtifactTarget,mutation_method_id:SafeReferenceId,mutation_method_revision:ImmutableRevision,corrupted_artifact_sha256:Sha256Digest};CrashTrigger{trigger_method_id:SafeReferenceId,trigger_method_revision:ImmutableRevision};RepeatedLifecycle{method_id:SafeReferenceId,method_revision:ImmutableRevision,iteration_count:JsonSafeU64,iteration_samples:Vec<LifecycleIterationSample>}",
    "ScenarioOutcome|Completed;Cancelled;Failed{failure:FailureObservation};Terminated{failure:FailureObservation,termination:ProcessTermination}",
    "ProcessTermination|ExitCode{code:ExitCode};Signal{number:SignalNumber};TerminatedWithoutCode",
    "EvidenceArtifact|NormalizedOutputDigest{scenario:ScenarioKind,attempt_number:AttemptNumber,leg_kind:LegKind,invocation_id:OpaqueId,fixture_id:PortablePathSegmentId,fixture_version:PortablePathSegmentId,fixture_content_sha256:Sha256Digest,fixture_document_sha256:Sha256Digest,policy_document_sha256:Sha256Digest,normalization_policy_id:SafeReferenceId,normalization_policy_revision:ImmutableRevision,unit_kind:UnitKind,digest_encoding:DigestEncoding,normalized_content_sha256:Sha256Digest,digest_review_id:SafeReferenceId,artifact_sha256:Sha256Digest,size_bytes:JsonSafeU64,storage_key:EvidenceArtifactStorageKey,access_class:AccessClass};EventDigest{sha256:Sha256Digest,size_bytes:JsonSafeU64,storage_key:EvidenceArtifactStorageKey,access_class:AccessClass};MeasurementDigest{sha256:Sha256Digest,size_bytes:JsonSafeU64,storage_key:EvidenceArtifactStorageKey,access_class:AccessClass};BuildManifestDigest{sha256:Sha256Digest,size_bytes:JsonSafeU64,storage_key:EvidenceArtifactStorageKey,access_class:AccessClass};NoticeDigest{sha256:Sha256Digest,size_bytes:JsonSafeU64,storage_key:EvidenceArtifactStorageKey,access_class:AccessClass}",
];

const EXPECTED_CRATE_ROOT_REEXPORTS: [&str; 3] = [
    "pubuseerror::EvidenceError;",
    "pubuseprimitives::{AttemptNumber,EvidenceArtifactStorageKey,ExitCode,ImmutableRevision,JsonSafeU64,LanguageTag,OpaqueId,PortablePathSegmentId,PortableRelativeRef,PrimitiveBuildError,SafeReferenceId,SafeToken,Sha256Digest,SignalNumber,UnixMillis};",
    "pubusedocument::*;",
];

const EXPECTED_PRIVATE_MODULES: [&str; 6] = [
    "canonical",
    "document",
    "error",
    "limits",
    "primitives",
    "wire",
];

const EXPECTED_DOCUMENT_OUTER_ATTRIBUTES: [&str; 15] = [
    "#[allow(dead_code,reason=\"opaque until Task 5 promotion adds document accessors\")]->pubstructFixtureDocument",
    "#[allow(dead_code,reason=\"opaque until Task 5 promotion adds document accessors\")]->pubstructExpectedPolicyDocument",
    "#[allow(dead_code,reason=\"opaque until Task 5 promotion adds document accessors\")]->pubstructRunDocument",
    "#[allow(dead_code,reason=\"opaque until Task 5 promotion adds document accessors\")]->pubstructIndexEntryDocument",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructSanitizedBuildRecipe",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructExecutionArtifactIdentity",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructSubjectIdentity",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructAcquisition",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->enumAcquisitionKind",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructComponentAcquisitionFacts",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructSanitizedInvocation",
    "#[allow(dead_code,reason=\"validated value is constructed during Task 5 promotion\")]->pubstructInvocationRecord",
    "#[allow(clippy::large_enum_variant,reason=\"exact public construction manifest requires inline payloads\")]->pubenumPolicyExpectation",
    "#[allow(clippy::large_enum_variant,reason=\"exact public construction manifest requires inline payloads\")]->pubenumConversionIdentity",
    "#[allow(clippy::large_enum_variant,reason=\"exact public construction manifest requires inline payloads\")]->pubenumEvidenceArtifact",
];

const EXPECTED_SCALAR_ENUM_MACRO: &str = r#"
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
"#;

#[test]
fn document_public_surface_matches_independent_exact_allowlist() {
    let violations = document_surface_violations(DOCUMENT_SOURCE);
    assert!(
        violations.is_empty(),
        "document.rs public surface diverged from the independent allowlist:\n{}",
        violations.join("\n")
    );
}

#[test]
fn document_public_surface_scanner_rejects_missing_and_extra_exports() {
    let missing = DOCUMENT_SOURCE.replacen("pub struct FixtureDraft", "struct FixtureDraft", 1);
    assert_surface_violation(&missing, "public structs allowlist mismatch");

    let extra_type = format!("{DOCUMENT_SOURCE}\npub struct ExtraSurface {{}}\n");
    assert_surface_violation(&extra_type, "public structs allowlist mismatch");

    let extra_alias = format!("{DOCUMENT_SOURCE}\npub type ExtraAlias = ();\n");
    assert_surface_violation(&extra_alias, "unexpected public item `pub type`");

    let extra_function = format!("{DOCUMENT_SOURCE}\npub fn extra_function() {{}}\n");
    assert_surface_violation(&extra_function, "unexpected public item `pub fn`");

    let extra_impl =
        format!("{DOCUMENT_SOURCE}\nimpl FixtureDraft {{ pub fn extra_method(&self) {{}} }}\n");
    assert_surface_violation(&extra_impl, "unexpected explicit impl");

    let extra_derive = DOCUMENT_SOURCE.replacen(
        "pub struct FixtureDraft",
        "#[derive(Clone)]\npub struct FixtureDraft",
        1,
    );
    assert_surface_violation(&extra_derive, "outer attributes allowlist mismatch");

    let broad_dead_code_allow = format!("#![allow(dead_code)]\n{DOCUMENT_SOURCE}");
    assert_surface_violation(
        &broad_dead_code_allow,
        "outer attributes allowlist mismatch",
    );

    let broad_large_enum_allow =
        format!("#![allow(clippy::large_enum_variant)]\n{DOCUMENT_SOURCE}");
    assert_surface_violation(
        &broad_large_enum_allow,
        "outer attributes allowlist mismatch",
    );

    let misplaced_large_enum_allow = DOCUMENT_SOURCE.replacen(
        "pub struct FixtureDraft",
        "#[allow(clippy::large_enum_variant, reason = \"exact public construction manifest requires inline payloads\")]\npub struct FixtureDraft",
        1,
    );
    assert_surface_violation(
        &misplaced_large_enum_allow,
        "outer attributes allowlist mismatch",
    );

    let changed_macro = DOCUMENT_SOURCE.replacen(
        "pub const fn as_str",
        "pub const fn unregistered_accessor",
        1,
    );
    assert_surface_violation(&changed_macro, "scalar_enum macro template mismatch");

    let nested_item_macro_invocation =
        format!("{DOCUMENT_SOURCE}\nconst _: () = {{ catalog_item_generator!(FixtureDraft); }};\n");
    assert_surface_violation(
        &nested_item_macro_invocation,
        "unexpected macro invocation `catalog_item_generator!`",
    );

    let changed_record_field = DOCUMENT_SOURCE.replacen(
        "pub fixture_id: PortablePathSegmentId,",
        "pub fixture_id: SafeToken,",
        1,
    );
    assert_surface_violation(
        &changed_record_field,
        "construction record schemas allowlist mismatch",
    );

    let reordered_record_fields = DOCUMENT_SOURCE.replacen(
        "    pub fixture_id: PortablePathSegmentId,\n    pub fixture_version: PortablePathSegmentId,",
        "    pub fixture_version: PortablePathSegmentId,\n    pub fixture_id: PortablePathSegmentId,",
        1,
    );
    assert_surface_violation(
        &reordered_record_fields,
        "construction record schemas allowlist mismatch",
    );

    let generic_record_header = DOCUMENT_SOURCE.replacen(
        "pub struct FixtureDraft {",
        "pub struct FixtureDraft<const N: usize = 0> {",
        1,
    );
    assert_surface_violation(
        &generic_record_header,
        "public struct headers allowlist mismatch",
    );

    let changed_sum_payload = DOCUMENT_SOURCE.replacen("Observed(T),", "Observed(Vec<T>),", 1);
    assert_surface_violation(
        &changed_sum_payload,
        "structural sum schemas allowlist mismatch",
    );

    let reordered_sum_variants = DOCUMENT_SOURCE.replacen(
        "    Observed(T),\n    NotAttempted(NotAttemptedReason),",
        "    NotAttempted(NotAttemptedReason),\n    Observed(T),",
        1,
    );
    assert_surface_violation(
        &reordered_sum_variants,
        "structural sum schemas allowlist mismatch",
    );

    let changed_document_field =
        DOCUMENT_SOURCE.replacen("schema_version: u64,", "schema_version: JsonSafeU64,", 1);
    assert_surface_violation(
        &changed_document_field,
        "document shell schemas allowlist mismatch",
    );

    let changed_derived_field =
        DOCUMENT_SOURCE.replacen("kind: AcquisitionKind,", "kind: BuildEnvironment,", 1);
    assert_surface_violation(
        &changed_derived_field,
        "derived shell schemas allowlist mismatch",
    );
}

#[test]
fn crate_root_document_reexports_match_independent_exact_allowlist() {
    let violations = lib_surface_violations(LIB_SOURCE);
    assert!(
        violations.is_empty(),
        "lib.rs public surface diverged from the independent allowlist:\n{}",
        violations.join("\n")
    );

    for (module_name, source) in AUXILIARY_SOURCE_MODULES {
        let violations = catalog_impl_violations(module_name, source);
        assert!(
            violations.is_empty(),
            "{module_name} added an implementation for a Task 3 catalog type:\n{}",
            violations.join("\n")
        );
    }
}

#[test]
fn crate_root_scanner_rejects_reexport_alias_function_and_impl_bypasses() {
    let missing_document_reexport = LIB_SOURCE.replace("pub use document::*;", "");
    assert_lib_surface_violation(
        &missing_document_reexport,
        "crate-root reexports allowlist mismatch",
    );

    let extra_alias =
        format!("{LIB_SOURCE}\npub use document::FixtureDraft as ExtraDocumentAlias;\n");
    assert_lib_surface_violation(&extra_alias, "crate-root reexports allowlist mismatch");

    let extra_type = format!("{LIB_SOURCE}\npub type ExtraRootType = ();\n");
    assert_lib_surface_violation(&extra_type, "unexpected crate-root public item `pub type`");

    let extra_function = format!("{LIB_SOURCE}\npub fn extra_root_function() {{}}\n");
    assert_lib_surface_violation(
        &extra_function,
        "unexpected crate-root public item `pub fn`",
    );

    let extra_impl =
        format!("{LIB_SOURCE}\nimpl document::FixtureDraft {{ pub fn extra(&self) {{}} }}\n");
    assert_lib_surface_violation(&extra_impl, "unexpected crate-root explicit impl");

    let extra_module = format!("{LIB_SOURCE}\nmod document_impl_escape;\n");
    assert_lib_surface_violation(&extra_module, "private modules allowlist mismatch");

    let cross_module_inherent_impl = format!(
        "{WIRE_SOURCE}\nimpl crate::document::FixtureDraft {{ pub fn extra(&self) {{}} }}\n"
    );
    assert_catalog_impl_violation("wire.rs", &cross_module_inherent_impl, "FixtureDraft");

    let cross_module_trait_impl = format!(
        "{ERROR_SOURCE}\nimpl std::fmt::Display for crate::document::RunDocument {{\n    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{ Ok(()) }}\n}}\n"
    );
    assert_catalog_impl_violation("error.rs", &cross_module_trait_impl, "RunDocument");
}

#[test]
fn cross_module_scanner_rejects_catalog_aliases_parenthesized_impls_and_item_macros() {
    let use_alias_only = format!("{WIRE_SOURCE}\nuse crate::document::FixtureDraft as Escape;\n");
    assert_catalog_impl_violation("wire.rs", &use_alias_only, "FixtureDraft");

    let type_alias_only =
        format!("{ERROR_SOURCE}\ntype Escape = (crate::document::RunDocument);\n");
    assert_catalog_impl_violation("error.rs", &type_alias_only, "RunDocument");

    let use_alias_escape = format!(
        "{WIRE_SOURCE}\nuse crate::document::FixtureDraft as Escape;\nimpl Escape {{ pub fn extra(&self) {{}} }}\n"
    );
    assert_catalog_impl_violation("wire.rs", &use_alias_escape, "FixtureDraft");

    let type_alias_escape = format!(
        "{ERROR_SOURCE}\ntype Escape = crate::document::RunDocument;\nimpl Escape {{ pub fn extra(&self) {{}} }}\n"
    );
    assert_catalog_impl_violation("error.rs", &type_alias_escape, "RunDocument");

    let parenthesized_impl_escape = format!(
        "{WIRE_SOURCE}\n#[allow(unused_parens)]\nimpl (crate::document::FixtureDraft) {{ pub fn extra(&self) {{}} }}\n"
    );
    assert_catalog_impl_violation("wire.rs", &parenthesized_impl_escape, "FixtureDraft");

    let item_macro_escape = format!(
        "{WIRE_SOURCE}\nmacro_rules! add_impl {{ ($surface:ty) => {{ impl $surface {{ pub fn extra(&self) {{}} }} }} }}\nadd_impl!(crate::document::FixtureDraft);\n"
    );
    assert_catalog_impl_violation("wire.rs", &item_macro_escape, "FixtureDraft");

    let type_macro_alias_escape = format!(
        "{WIRE_SOURCE}\nmacro_rules! catalog_ty {{ () => {{ crate::document::FixtureDraft }} }}\ntype Escape = catalog_ty!();\nimpl Escape {{ pub fn extra(&self) {{}} }}\n"
    );
    assert_catalog_impl_violation("wire.rs", &type_macro_alias_escape, "FixtureDraft");

    let direct_type_macro_escape = format!(
        "{ERROR_SOURCE}\nmacro_rules! catalog_ty {{ () => {{ crate::document::RunDocument }} }}\nimpl catalog_ty!() {{ pub fn extra(&self) {{}} }}\n"
    );
    assert_catalog_impl_violation("error.rs", &direct_type_macro_escape, "RunDocument");

    let expression_macro_control = format!(
        "{WIRE_SOURCE}\nmacro_rules! identity_expression {{ ($value:expr) => {{ $value }} }}\nfn macro_control() {{ let _ = identity_expression!(1_u8); }}\n"
    );
    let control_violations = catalog_impl_violations("wire.rs", &expression_macro_control);
    assert!(
        control_violations.is_empty(),
        "expression-only macro control must remain allowed:\n{}",
        control_violations.join("\n")
    );
}

#[test]
fn cross_module_scanner_rejects_macro_export_from_private_modules() {
    let exported_macro = format!(
        "{LIMITS_SOURCE}\n#[macro_export]\nmacro_rules! extra_public {{ () => {{ 1 }} }}\n"
    );
    let violations = catalog_impl_violations("limits.rs", &exported_macro);
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains("macro_export")),
        "cross-module scanner did not reject exported macro API:\n{}",
        violations.join("\n")
    );
}

#[test]
fn every_configuration_reuses_one_target_nested_under_the_outer_cargo_target() {
    let executable = std::env::current_exe().expect("current test executable must resolve");
    let artifact_target = executable
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("test executable must be nested below the outer Cargo target")
        .to_path_buf();
    let outer_target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .filter(|target| target.is_absolute())
        .unwrap_or(artifact_target);
    let expected = outer_target.join("nativeinfer-phase2-task-02-downstream");
    let configurations = [
        ("downstream-public-surface", "default"),
        ("raw-scalar", "default"),
        ("raw-portable-path", "default"),
        ("raw-portable-path", "raw-portable-privacy"),
        ("portable-value-traits", "default"),
        ("portable-identity-serde", "default"),
        ("portable-error-detail", "default"),
        ("document-literal", "default"),
        ("validated-derived-literal", "default"),
        ("derived-digest", "default"),
        ("draft-serde", "default"),
    ];

    for (bin, configuration) in configurations {
        let actual = downstream_target(bin, configuration);
        assert_eq!(
            actual, expected,
            "unexpected target for {bin}/{configuration}"
        );
        assert!(actual.starts_with(&outer_target));
    }
}

#[test]
fn primitive_surface() {
    let _guard = downstream_lock();
    let output = cargo_check("downstream-public-surface", &[]);
    assert!(
        output.status.success(),
        "downstream public surface failed:\n{}",
        combined_output(&output)
    );
}

#[test]
fn construction_catalog() {
    let _guard = downstream_lock();
    let output = cargo_check("downstream-public-surface", &[]);
    assert!(
        output.status.success(),
        "downstream construction catalog failed:\n{}",
        combined_output(&output)
    );
}

#[test]
fn scalar_enum_as_str_runtime_golden() {
    let _guard = downstream_lock();
    let output = cargo_run("downstream-public-surface", &[]);
    assert!(
        output.status.success(),
        "downstream scalar as_str runtime golden failed:\n{}",
        combined_output(&output)
    );
}

#[test]
fn forbidden_construction_boundaries_are_rejected_with_specific_diagnostics() {
    let _guard = downstream_lock();
    let cases = [
        CompileFailCase {
            bin: "document-literal",
            cargo_args: &[],
            anchors: &[
                "field `schema_version` of struct `FixtureDocument` is private",
                "field `schema_version` of struct `ExpectedPolicyDocument` is private",
                "field `schema_version` of struct `RunDocument` is private",
                "field `schema_version` of struct `IndexEntryDocument` is private",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "validated-derived-literal",
            cargo_args: &[],
            anchors: &[
                "field `recipe_template_id` of struct `SanitizedBuildRecipe` is private",
                "field `owner` of struct `ExecutionArtifactIdentity` is private",
                "field `subject_id` of struct `SubjectIdentity` is private",
                "ambiguous associated type",
                "Acquisition::SourceBuild",
                "field `component_role` of struct `ComponentAcquisitionFacts` is private",
                "field `invocation_id` of struct `SanitizedInvocation` is private",
                "field `invocation` of struct `InvocationRecord` is private",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "derived-digest",
            cargo_args: &[],
            anchors: &[
                "struct `SanitizedBuildRecipeDraft` has no field named `canonical_recipe_sha256`",
                "struct `ExecutionArtifactIdentityDraft` has no field named `selected_artifact_content_set_sha256`",
                "struct `InvocationRecordDraft` has no field named `sanitized_invocation_sha256`",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "draft-serde",
            cargo_args: &[],
            anchors: &[],
            repeated_anchors: &[],
        },
    ];

    for case in cases {
        let output = cargo_check(case.bin, case.cargo_args);
        assert!(
            !output.status.success(),
            "{} unexpectedly compiled",
            case.bin
        );
        let diagnostics = combined_output(&output);
        for anchor in case.anchors {
            assert!(
                diagnostics.contains(anchor),
                "{} lacked diagnostic anchor {anchor:?}:\n{diagnostics}",
                case.bin
            );
        }
        match case.bin {
            "document-literal" => assert_document_boundaries(&diagnostics),
            "validated-derived-literal" => {
                assert_validated_derived_boundaries(&diagnostics);
                assert_scalar_trait_matrix(&diagnostics);
            }
            "draft-serde" => assert_construction_trait_matrix(&diagnostics),
            _ => {}
        }
    }
}

#[test]
fn forbidden_nominal_contract_is_rejected_with_specific_diagnostics() {
    let _guard = downstream_lock();
    let cases = [
        CompileFailCase {
            bin: "raw-scalar",
            cargo_args: &[],
            anchors: &[
                "expected `JsonSafeU64`, found integer",
                "expected `UnixMillis`, found integer",
                "expected `Sha256Digest`, found `&str`",
                "expected `ImmutableRevision`, found `&str`",
                "expected `SafeToken`, found `&str`",
                "expected `OpaqueId`, found `&str`",
                "expected `SafeReferenceId`, found `&str`",
                "expected `PortablePathSegmentId`, found `&str`",
                "expected `PortableRelativeRef`, found `&str`",
                "expected `EvidenceArtifactStorageKey`, found `&str`",
                "expected `LanguageTag`, found `&str`",
                "expected `AttemptNumber`, found integer",
                "expected `ExitCode`, found integer",
                "expected `SignalNumber`, found integer",
                "cannot initialize a tuple struct which contains private fields",
                "let _ = JsonSafeU64(1);",
                "let _ = UnixMillis(1);",
                "let _ = Sha256Digest(String::new());",
                "let _ = ImmutableRevision(String::new());",
                "let _ = SafeToken(String::new());",
                "let _ = OpaqueId(String::new());",
                "let _ = SafeReferenceId(String::new());",
                "let _ = PortablePathSegmentId(String::new());",
                "let _ = PortableRelativeRef(String::new());",
                "let _ = EvidenceArtifactStorageKey(String::new());",
                "let _ = LanguageTag(String::new());",
                "let _ = AttemptNumber(1);",
                "let _ = ExitCode(0);",
                "let _ = SignalNumber(1);",
            ],
            repeated_anchors: &[(
                "cannot initialize a tuple struct which contains private fields",
                14,
            )],
        },
        CompileFailCase {
            bin: "raw-portable-path",
            cargo_args: &[],
            anchors: &[
                "expected `ValidatedPortablePath`, found `String`",
                "expected `ValidatedPortablePathSegment`, found `&str`",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "raw-portable-path",
            cargo_args: &[
                "--no-default-features",
                "--features",
                "raw-portable-privacy",
            ],
            anchors: &[
                "fields `spelling` and `identity_key` of struct `ValidatedPortablePath` are private",
                "field `spelling` of struct `ValidatedPortablePathSegment` is private",
                "field `folded_spelling` of struct `PortablePathIdentityKey` is private",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "portable-value-traits",
            cargo_args: &[],
            anchors: &[
                "ValidatedPortablePath: Clone",
                "ValidatedPortablePath: Copy",
                "ValidatedPortablePath` doesn't implement `Debug",
                "ValidatedPortablePath` doesn't implement `std::fmt::Display",
                "ValidatedPortablePath: serde::Serialize",
                "ValidatedPortablePath: serde::Deserialize",
                "ValidatedPortablePath: AsRef<str>",
                "ValidatedPortablePath: Deref",
                "ValidatedPortablePath: From<String>",
                "ValidatedPortablePath: TryFrom<String>",
                "ValidatedPortablePath: Eq",
                "ValidatedPortablePath: Ord",
                "ValidatedPortablePath: Hash",
                "ValidatedPortablePathSegment: Clone",
                "ValidatedPortablePathSegment: Copy",
                "ValidatedPortablePathSegment` doesn't implement `Debug",
                "ValidatedPortablePathSegment` doesn't implement `std::fmt::Display",
                "ValidatedPortablePathSegment: serde::Serialize",
                "ValidatedPortablePathSegment: serde::Deserialize",
                "ValidatedPortablePathSegment: AsRef<str>",
                "ValidatedPortablePathSegment: Deref",
                "ValidatedPortablePathSegment: From<String>",
                "ValidatedPortablePathSegment: TryFrom<String>",
                "ValidatedPortablePathSegment: Eq",
                "ValidatedPortablePathSegment: Ord",
                "ValidatedPortablePathSegment: Hash",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "portable-identity-serde",
            cargo_args: &[],
            anchors: &[
                "PortablePathIdentityKey: Clone",
                "PortablePathIdentityKey: Copy",
                "PortablePathIdentityKey` doesn't implement `std::fmt::Debug",
                "PortablePathIdentityKey` doesn't implement `std::fmt::Display",
                "PortablePathIdentityKey: serde::Serialize",
                "PortablePathIdentityKey: serde::Deserialize",
                "PortablePathIdentityKey: AsRef<str>",
                "PortablePathIdentityKey: Deref",
                "PortablePathIdentityKey: From<String>",
                "PortablePathIdentityKey: TryFrom<String>",
                "no method named `as_str` found for reference `&PortablePathIdentityKey`",
                "no method named `to_path` found for reference `&PortablePathIdentityKey`",
                "expected `PortablePathIdentityKey`, found `&PortablePathIdentityKey`",
            ],
            repeated_anchors: &[(
                "expected `PortablePathIdentityKey`, found `&PortablePathIdentityKey`",
                2,
            )],
        },
        CompileFailCase {
            bin: "portable-error-detail",
            cargo_args: &[],
            anchors: &[
                "field `kind` of struct `PortablePathError` is private",
                "no method named `input` found for struct `PortablePathError`",
                "no method named `path` found for struct `PortablePathError`",
                "no method named `segment` found for struct `PortablePathError`",
                "no method named `native_source` found for struct `PortablePathError`",
                "no method named `detail` found for struct `PortablePathError`",
                "no method named `input` found for enum `PrimitiveBuildError`",
                "no method named `path` found for enum `PrimitiveBuildError`",
                "no method named `value` found for enum `PrimitiveBuildError`",
                "no method named `native_source` found for enum `PrimitiveBuildError`",
                "no method named `detail` found for enum `PrimitiveBuildError`",
                "field `code` of struct `EvidenceError` is private",
                "field `summary` of struct `EvidenceError` is private",
                "field `pointer` of struct `EvidenceError` is private",
                "no method named `input` found for reference `&EvidenceError`",
                "no method named `path` found for reference `&EvidenceError`",
                "no method named `value` found for reference `&EvidenceError`",
                "no method named `native_source` found for reference `&EvidenceError`",
                "no method named `detail` found for reference `&EvidenceError`",
                "no method named `diagnostic` found for reference `&EvidenceError`",
            ],
            repeated_anchors: &[],
        },
    ];

    for case in cases {
        let output = cargo_check(case.bin, case.cargo_args);
        assert!(
            !output.status.success(),
            "{} unexpectedly compiled",
            case.bin
        );
        let diagnostics = combined_output(&output);
        for anchor in case.anchors {
            assert!(
                diagnostics.contains(anchor),
                "{} lacked diagnostic anchor {anchor:?}:\n{diagnostics}",
                case.bin
            );
        }
        for (anchor, minimum_count) in case.repeated_anchors {
            let actual_count = diagnostics.matches(anchor).count();
            assert!(
                actual_count >= *minimum_count,
                "{} contained {actual_count} occurrences of diagnostic anchor {anchor:?}; expected at least {minimum_count}:\n{diagnostics}",
                case.bin
            );
        }
        if case.bin == "raw-scalar" {
            assert_evidence_nominal_trait_matrix(&diagnostics);
        }
    }
}

struct CompileFailCase {
    bin: &'static str,
    cargo_args: &'static [&'static str],
    anchors: &'static [&'static str],
    repeated_anchors: &'static [(&'static str, usize)],
}

fn downstream_lock() -> std::sync::MutexGuard<'static, ()> {
    DOWNSTREAM_CHECK_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .expect("downstream check lock must not be poisoned")
}

fn cargo_check(bin: &str, extra_args: &[&str]) -> Output {
    let manifest = downstream_manifest();
    let configuration = extra_args.last().copied().unwrap_or("default");
    let target = downstream_target(bin, configuration);
    let mut command = Command::new(env!("CARGO"));
    command.args([
        "check",
        "--manifest-path",
        manifest
            .to_str()
            .expect("downstream manifest path must be UTF-8"),
        "--bin",
        bin,
        "--locked",
        "--offline",
    ]);
    command
        .args(extra_args)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("nested Cargo check must start")
}

fn cargo_run(bin: &str, extra_args: &[&str]) -> Output {
    let manifest = downstream_manifest();
    let configuration = extra_args.last().copied().unwrap_or("default");
    let target = downstream_target(bin, configuration);
    let mut command = Command::new(env!("CARGO"));
    command.args([
        "run",
        "--manifest-path",
        manifest
            .to_str()
            .expect("downstream manifest path must be UTF-8"),
        "--bin",
        bin,
        "--locked",
        "--offline",
        "--quiet",
    ]);
    command
        .args(extra_args)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("nested Cargo run must start")
}

fn downstream_manifest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/downstream-workspace/Cargo.toml")
}

fn downstream_target(bin: &str, configuration: &str) -> PathBuf {
    let _ = (bin, configuration);
    DOWNSTREAM_TARGET
        .get_or_init(|| {
            let outer_target = std::env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .filter(|target| target.is_absolute())
                .unwrap_or_else(|| {
                    let executable =
                        std::env::current_exe().expect("current test executable must resolve");
                    executable
                        .parent()
                        .and_then(Path::parent)
                        .and_then(Path::parent)
                        .expect("test executable must be nested below the outer Cargo target")
                        .to_path_buf()
                });
            outer_target.join("nativeinfer-phase2-task-02-downstream")
        })
        .clone()
}

fn combined_output(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn assert_evidence_nominal_trait_matrix(diagnostics: &str) {
    let nominals = [
        "JsonSafeU64",
        "UnixMillis",
        "Sha256Digest",
        "ImmutableRevision",
        "SafeToken",
        "OpaqueId",
        "SafeReferenceId",
        "PortablePathSegmentId",
        "PortableRelativeRef",
        "EvidenceArtifactStorageKey",
        "LanguageTag",
        "AttemptNumber",
        "ExitCode",
        "SignalNumber",
    ];

    for nominal in nominals {
        let anchors = [
            format!("{nominal}: Clone"),
            format!("{nominal}: Copy"),
            format!("{nominal}` doesn't implement `std::fmt::Debug"),
            format!("{nominal}` doesn't implement `std::fmt::Display"),
            format!("{nominal}: serde::Serialize"),
            format!("{nominal}: serde::Deserialize"),
            format!("{nominal}: AsRef<str>"),
            format!("{nominal}: Deref"),
            format!("{nominal}: From<String>"),
            format!("{nominal}: TryFrom<String>"),
            format!("{nominal}: Eq"),
            format!("{nominal}: Ord"),
            format!("{nominal}: Hash"),
        ];
        for anchor in anchors {
            assert!(
                diagnostics.contains(&anchor),
                "raw-scalar lacked {nominal} diagnostic anchor {anchor:?}:\n{diagnostics}"
            );
        }
    }
}

fn assert_construction_trait_matrix(diagnostics: &str) {
    let records: [&str; 34] = [
        "FixtureDraft",
        "ExpectedPolicyDraft",
        "InputIdentity",
        "FixtureSource",
        "ReferenceSourceIdentity",
        "RightsRecord",
        "ArtifactIdentity",
        "ComponentIdentity",
        "SourceIdentity",
        "LogicalModelIdentity",
        "SelectedExecutionArtifact",
        "SanitizedBuildRecipeDraft",
        "ExecutionArtifactIdentityDraft",
        "SubjectIdentityDraft",
        "ComponentAcquisitionFactsDraft",
        "SanitizedToolchainIdentity",
        "RedactedEnvironment",
        "AcceleratorInventory",
        "AcceleratorRecord",
        "MemoryPoolRecord",
        "SanitizedInvocationDraft",
        "InvocationRecordDraft",
        "ScenarioEvidence",
        "ExecutionLeg",
        "ArtifactTarget",
        "LifecycleIterationSample",
        "FailureObservation",
        "ScenarioMeasurements",
        "Milliseconds",
        "ByteCount",
        "PoolMemoryBytes",
        "RealTimeFactor",
        "ComparisonFacts",
        "RunDraft",
    ];
    let sums: [&str; 21] = [
        "Observation<()>",
        "SourceRevision",
        "PolicyExpectation",
        "ReferenceState",
        "DigestEncoding",
        "Notice",
        "ConversionIdentity",
        "AcquisitionDraft",
        "BuildRecipeOption",
        "ToolchainRevision",
        "BuildEnvironment",
        "BuildOutcome",
        "InvocationConversion",
        "InvocationTarget",
        "FixtureIdentity",
        "InvocationOption",
        "ScenarioInput",
        "ScenarioSetup",
        "ScenarioOutcome",
        "ProcessTermination",
        "EvidenceArtifact",
    ];

    assert_forbidden_trait_matrix(diagnostics, "draft-serde", &records);
    assert_forbidden_trait_matrix(diagnostics, "draft-serde", &sums);
}

fn assert_document_boundaries(diagnostics: &str) {
    let documents: [&str; 4] = [
        "FixtureDocument",
        "ExpectedPolicyDocument",
        "RunDocument",
        "IndexEntryDocument",
    ];
    let private_fields: &[(&str, &[&str])] = &[
        (
            "FixtureDocument",
            &[
                "schema_version",
                "document_kind",
                "fixture_id",
                "fixture_version",
                "fixture_kind",
                "input_identity",
                "source",
                "privacy_class",
                "access_class",
                "expected_policy_ref",
            ],
        ),
        (
            "ExpectedPolicyDocument",
            &[
                "schema_version",
                "document_kind",
                "fixture_id",
                "fixture_version",
                "fixture_content_sha256",
                "expectation",
                "access_class",
            ],
        ),
        (
            "RunDocument",
            &[
                "schema_version",
                "document_kind",
                "run_id",
                "recorded_at_unix_ms",
                "runner",
                "subjects",
                "component_acquisitions",
                "environment",
                "invocations",
                "scenarios",
                "evidence_artifacts",
                "access_class",
            ],
        ),
        (
            "IndexEntryDocument",
            &[
                "schema_version",
                "document_kind",
                "run_id",
                "run_document_sha256",
                "run_storage_ref",
                "recorded_at_unix_ms",
                "access_class",
            ],
        ),
    ];

    assert_forbidden_trait_matrix(diagnostics, "document-literal", &documents);
    assert_no_public_new(diagnostics, "document-literal", &documents);
    assert_private_field_matrix(diagnostics, "document-literal", private_fields);
}

fn assert_validated_derived_boundaries(diagnostics: &str) {
    let validated_derived: [&str; 7] = [
        "SanitizedBuildRecipe",
        "ExecutionArtifactIdentity",
        "SubjectIdentity",
        "Acquisition",
        "ComponentAcquisitionFacts",
        "SanitizedInvocation",
        "InvocationRecord",
    ];
    let private_fields: &[(&str, &[&str])] = &[
        (
            "SanitizedBuildRecipe",
            &[
                "recipe_template_id",
                "recipe_template_revision",
                "input_artifact_content_set_sha256s",
                "options",
                "canonical_recipe_sha256",
            ],
        ),
        (
            "ExecutionArtifactIdentity",
            &[
                "owner",
                "execution_format_id",
                "relevant_quantization_id",
                "selected_artifacts",
                "selected_artifact_content_set_sha256",
            ],
        ),
        (
            "SubjectIdentity",
            &[
                "subject_id",
                "logical_model",
                "model",
                "runtime",
                "conversion",
                "execution_artifact",
                "sources",
                "implementation_id",
            ],
        ),
        ("Acquisition", &["kind"]),
        (
            "ComponentAcquisitionFacts",
            &[
                "component_role",
                "component_id",
                "component_revision",
                "component_artifact_content_set_sha256",
                "acquisition",
            ],
        ),
        (
            "SanitizedInvocation",
            &[
                "invocation_id",
                "command_template_id",
                "command_template_revision",
                "runner_artifact_content_set_sha256",
                "subject_id",
                "logical_model",
                "runtime_artifact_content_set_sha256",
                "conversion",
                "execution_artifact",
                "target",
                "fixture_identity",
                "options",
            ],
        ),
        (
            "InvocationRecord",
            &["invocation", "sanitized_invocation_sha256"],
        ),
    ];

    assert_forbidden_trait_matrix(diagnostics, "validated-derived-literal", &validated_derived);
    assert_no_public_new(diagnostics, "validated-derived-literal", &validated_derived);
    assert_private_field_matrix(diagnostics, "validated-derived-literal", private_fields);
}

fn assert_scalar_trait_matrix(diagnostics: &str) {
    let normalized_diagnostics = diagnostics.replace("nativeinfer_spike_contract::", "");
    let diagnostics = normalized_diagnostics.as_str();
    let scalars: [&str; 27] = [
        "DocumentKind",
        "FixtureKind",
        "MediaClass",
        "DurationBucket",
        "AssertionKind",
        "RedistributionStatus",
        "ComponentRole",
        "ExecutionArtifactOwner",
        "ArtifactTargetRole",
        "ExecutionRole",
        "OperatingSystem",
        "Architecture",
        "MemoryDomain",
        "AcceleratorClass",
        "ScenarioKind",
        "LegKind",
        "FailureCategory",
        "UnitKind",
        "OperationMode",
        "CompileMode",
        "NotAttemptedReason",
        "UnavailableReason",
        "MeasurementUnit",
        "AccessClass",
        "PrivacyClass",
        "GovernedObjectKind",
        "DigestRole",
    ];

    for scalar in scalars {
        let anchors = [
            format!("{scalar}: Default"),
            format!("{scalar}: Ord"),
            format!("the trait `PartialOrd` is not implemented for `{scalar}`"),
            format!("{scalar}` doesn't implement `std::fmt::Display"),
            format!("{scalar}: serde::Serialize"),
            format!("{scalar}: serde::Deserialize"),
            format!("{scalar}: FromStr"),
            format!("{scalar}: AsRef<str>"),
            format!("{scalar}: Deref"),
            format!("{scalar}: From<String>"),
            format!("{scalar}: TryFrom<String>"),
        ];
        for anchor in anchors {
            assert!(
                diagnostics.contains(&anchor),
                "validated-derived-literal lacked {scalar} diagnostic anchor {anchor:?}:\n{diagnostics}"
            );
        }
    }
}

fn assert_forbidden_trait_matrix(diagnostics: &str, bin: &str, surfaces: &[&str]) {
    let normalized_diagnostics = diagnostics.replace("nativeinfer_spike_contract::", "");
    let diagnostics = normalized_diagnostics.as_str();
    for surface in surfaces {
        let anchors = [
            format!("{surface}: Clone"),
            format!("{surface}: Copy"),
            format!("{surface}` doesn't implement `std::fmt::Debug"),
            format!("{surface}` doesn't implement `std::fmt::Display"),
            format!("{surface}: serde::Serialize"),
            format!("{surface}: serde::Deserialize"),
            format!("{surface}: Default"),
            format!("{surface}: FromStr"),
            format!("{surface}: AsRef<str>"),
            format!("{surface}: Deref"),
            format!("{surface}: From<String>"),
            format!("{surface}: TryFrom<String>"),
            format!("the trait `PartialEq` is not implemented for `{surface}`"),
            format!("{surface}: Eq"),
            format!("the trait `PartialOrd` is not implemented for `{surface}`"),
            format!("{surface}: Ord"),
            format!("{surface}: Hash"),
        ];
        for anchor in anchors {
            assert!(
                diagnostics.contains(&anchor),
                "{bin} lacked {surface} diagnostic anchor {anchor:?}:\n{diagnostics}"
            );
        }
    }
}

fn assert_no_public_new(diagnostics: &str, bin: &str, surfaces: &[&str]) {
    for surface in surfaces {
        let anchor =
            format!("no associated function or constant named `new` found for struct `{surface}`");
        assert!(
            diagnostics.contains(&anchor),
            "{bin} lacked {surface} constructor diagnostic anchor {anchor:?}:\n{diagnostics}"
        );
    }
}

fn assert_private_field_matrix(diagnostics: &str, bin: &str, surfaces: &[(&str, &[&str])]) {
    for (surface, fields) in surfaces {
        for field in *fields {
            let anchor = format!("field `{field}` of struct `{surface}` is private");
            assert!(
                diagnostics.contains(&anchor),
                "{bin} lacked {surface}.{field} privacy diagnostic anchor {anchor:?}:\n{diagnostics}"
            );
        }
    }
}

#[derive(Debug)]
struct RustToken {
    text: String,
    start: usize,
    end: usize,
}

#[derive(Default)]
struct DocumentSurfaceScan {
    scalar_enums: Vec<String>,
    public_structs: Vec<String>,
    public_structural_enums: Vec<String>,
    public_struct_schemas: Vec<StructSurface>,
    public_structural_enum_schemas: Vec<EnumSurface>,
    acquisition_kind_schema: Option<EnumSurface>,
    unexpected_public_items: Vec<String>,
    unexpected_explicit_impls: Vec<String>,
    outer_attributes: Vec<String>,
    unexpected_macro_invocations: Vec<String>,
}

struct StructSurface {
    name: String,
    header: String,
    canonical: String,
    field_count: usize,
}

struct EnumSurface {
    canonical: String,
    variant_count: usize,
}

#[derive(Default)]
struct LibSurfaceScan {
    private_modules: Vec<String>,
    public_reexports: Vec<String>,
    unexpected_public_items: Vec<String>,
    unexpected_explicit_impls: Vec<String>,
    unexpected_macro_invocations: Vec<String>,
}

fn assert_surface_violation(source: &str, expected_anchor: &str) {
    let violations = document_surface_violations(source);
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains(expected_anchor)),
        "scanner did not report {expected_anchor:?}:\n{}",
        violations.join("\n")
    );
}

fn assert_lib_surface_violation(source: &str, expected_anchor: &str) {
    let violations = lib_surface_violations(source);
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains(expected_anchor)),
        "crate-root scanner did not report {expected_anchor:?}:\n{}",
        violations.join("\n")
    );
}

fn assert_catalog_impl_violation(module_name: &str, source: &str, catalog_type: &str) {
    let violations = catalog_impl_violations(module_name, source);
    assert!(
        violations
            .iter()
            .any(|violation| violation.contains(catalog_type)),
        "cross-module scanner did not reject an impl for {catalog_type}:\n{}",
        violations.join("\n")
    );
}

fn lib_surface_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let scan = match scan_lib_surface(source) {
        Ok(scan) => scan,
        Err(error) => return vec![error],
    };

    compare_exact_allowlist(
        "crate-root reexports",
        EXPECTED_CRATE_ROOT_REEXPORTS
            .iter()
            .map(|item| (*item).to_owned()),
        scan.public_reexports.iter().cloned(),
        &mut violations,
    );
    compare_exact_allowlist(
        "private modules",
        EXPECTED_PRIVATE_MODULES
            .iter()
            .map(|module| (*module).to_owned()),
        scan.private_modules.iter().cloned(),
        &mut violations,
    );
    let document_module_count = scan
        .private_modules
        .iter()
        .filter(|module| module.as_str() == "document")
        .count();
    if document_module_count != 1 {
        violations.push(format!(
            "expected exactly one private `mod document;`, found {document_module_count}"
        ));
    }
    violations.extend(
        scan.unexpected_public_items
            .iter()
            .map(|item| format!("unexpected crate-root public item `{item}`")),
    );
    violations.extend(
        scan.unexpected_explicit_impls
            .iter()
            .map(|item| format!("unexpected crate-root explicit impl `{item}`")),
    );
    violations.extend(
        scan.unexpected_macro_invocations
            .iter()
            .map(|item| format!("unexpected crate-root macro invocation `{item}!`")),
    );
    violations
}

fn catalog_impl_violations(module_name: &str, source: &str) -> Vec<String> {
    let tokens = match lex_rust(source) {
        Ok(tokens) => tokens,
        Err(error) => return vec![format!("{module_name} did not lex: {error}")],
    };
    let aliases = match collect_top_level_type_aliases(&tokens) {
        Ok(aliases) => aliases,
        Err(error) => return vec![format!("{module_name} aliases did not parse: {error}")],
    };
    let mut violations = Vec::new();

    for attribute in tokens.windows(3) {
        if attribute[0].text == "#"
            && attribute[1].text == "["
            && attribute[2].text == "macro_export"
        {
            violations.push(format!(
                "{module_name} contains forbidden crate-root API attribute `macro_export`"
            ));
        }
    }

    for alias in aliases.keys() {
        if let Some(catalog_type) = resolve_catalog_type(alias, &aliases) {
            violations.push(format!(
                "{module_name} contains a forbidden alias `{alias}` for catalog type `{catalog_type}`"
            ));
        }
    }
    violations.extend(catalog_macro_violations(module_name, &tokens, &aliases));

    for (index, token) in tokens.iter().enumerate() {
        if token.text != "impl" || !is_impl_block_start(&tokens, index) {
            continue;
        }
        let Some(body_open) = find_token(&tokens, index + 1, "{") else {
            violations.push(format!("{module_name} contained an unclosed impl header"));
            continue;
        };
        let header = &tokens[index + 1..body_open];
        let self_start = header
            .iter()
            .rposition(|header_token| header_token.text == "for")
            .map_or(0, |for_index| for_index + 1);
        let self_end = header[self_start..]
            .iter()
            .position(|header_token| header_token.text == "where")
            .map_or(header.len(), |where_offset| self_start + where_offset);
        let mut self_type = &header[self_start..self_end];
        if self_start == 0 && self_type.first().map(|token| token.text.as_str()) == Some("<") {
            let generic_end = match matching_delimiter(self_type, 0, "<", ">") {
                Ok(generic_end) => generic_end,
                Err(error) => {
                    violations.push(format!(
                        "{module_name} impl generics did not parse: {error}"
                    ));
                    continue;
                }
            };
            self_type = &self_type[generic_end + 1..];
        }

        let catalog_type =
            outer_type_name(self_type).and_then(|name| resolve_catalog_type(name, &aliases));
        if let Some(catalog_type) = catalog_type {
            violations.push(format!(
                "{module_name} contains an explicit impl for catalog type `{catalog_type}`: {}",
                token_context(&tokens, index)
            ));
        }
    }

    violations
}

fn catalog_macro_violations(
    module_name: &str,
    tokens: &[RustToken],
    aliases: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut violations = Vec::new();

    for index in 0..tokens.len().saturating_sub(3) {
        if tokens[index].text != "macro_rules" || tokens[index + 1].text != "!" {
            continue;
        }
        let macro_name = &tokens[index + 2].text;
        let open = index + 3;
        let Some(close_token) = macro_close_token(&tokens[open].text) else {
            violations.push(format!(
                "{module_name} macro definition `{macro_name}` omitted its body delimiter"
            ));
            continue;
        };
        let close = match matching_delimiter(tokens, open, &tokens[open].text, close_token) {
            Ok(close) => close,
            Err(error) => {
                violations.push(format!(
                    "{module_name} macro definition `{macro_name}` did not parse: {error}"
                ));
                continue;
            }
        };
        if macro_body_can_emit_items(&tokens[open + 1..close]) {
            violations.push(format!(
                "{module_name} contains item-generating macro definition `{macro_name}`"
            ));
        }
        let body = &tokens[open + 1..close];
        if let Some(catalog_type) = body.iter().enumerate().find_map(|(index, token)| {
            let catalog_type = resolve_catalog_type(&token.text, aliases)?;
            let is_non_document_qualified = index >= 3
                && body[index - 2].text == ":"
                && body[index - 1].text == ":"
                && body[index - 3].text != "document";
            (!is_non_document_qualified).then_some(catalog_type)
        }) {
            violations.push(format!(
                "{module_name} macro definition `{macro_name}` references catalog type `{catalog_type}`"
            ));
        }
    }

    for (index, token) in tokens.iter().enumerate() {
        if token.text == "macro_rules"
            || !is_identifier(&token.text)
            || tokens.get(index + 1).map(|next| next.text.as_str()) != Some("!")
        {
            continue;
        }
        let Some(open) = tokens.get(index + 2) else {
            continue;
        };
        let Some(close_token) = macro_close_token(&open.text) else {
            continue;
        };
        let close = match matching_delimiter(tokens, index + 2, &open.text, close_token) {
            Ok(close) => close,
            Err(_) => continue,
        };
        let argument = &tokens[index + 3..close];
        let catalog_type =
            outer_type_name(argument).and_then(|name| resolve_catalog_type(name, aliases));
        if let Some(catalog_type) = catalog_type {
            violations.push(format!(
                "{module_name} macro invocation `{}!` targets catalog type `{catalog_type}`",
                token.text
            ));
        }
    }

    violations
}

fn macro_close_token(open: &str) -> Option<&'static str> {
    match open {
        "(" => Some(")"),
        "[" => Some("]"),
        "{" => Some("}"),
        _ => None,
    }
}

fn macro_body_can_emit_items(tokens: &[RustToken]) -> bool {
    tokens.iter().any(|token| {
        matches!(
            token.text.as_str(),
            "impl" | "struct" | "enum" | "union" | "trait" | "type" | "fn" | "mod" | "use"
        )
    }) || tokens
        .windows(2)
        .any(|pair| pair[0].text == ":" && pair[1].text == "item")
}

fn collect_top_level_type_aliases(
    tokens: &[RustToken],
) -> Result<BTreeMap<String, String>, String> {
    let mut aliases = BTreeMap::new();
    let mut brace_depth = 0_usize;

    for (index, token) in tokens.iter().enumerate() {
        if brace_depth == 0 && token.text == "use" {
            let semicolon = find_token(tokens, index + 1, ";")
                .ok_or_else(|| "top-level use alias omitted its semicolon".to_owned())?;
            for alias_index in index + 1..semicolon {
                if tokens[alias_index].text != "as" {
                    continue;
                }
                let Some(target) = alias_index
                    .checked_sub(1)
                    .and_then(|target| tokens.get(target))
                else {
                    continue;
                };
                let Some(alias) = tokens.get(alias_index + 1) else {
                    continue;
                };
                if is_identifier(&target.text) && is_identifier(&alias.text) {
                    aliases.insert(alias.text.clone(), target.text.clone());
                }
            }
        }

        if brace_depth == 0 && token.text == "type" {
            let alias = tokens
                .get(index + 1)
                .ok_or_else(|| "top-level type alias omitted its name".to_owned())?;
            let semicolon = find_token(tokens, index + 2, ";")
                .ok_or_else(|| format!("type alias {} omitted its semicolon", alias.text))?;
            let equals = tokens[index + 2..semicolon]
                .iter()
                .position(|candidate| candidate.text == "=")
                .map(|offset| index + 2 + offset)
                .ok_or_else(|| format!("type alias {} omitted `=`", alias.text))?;
            if let Some(target) = outer_type_name(&tokens[equals + 1..semicolon]) {
                aliases.insert(alias.text.clone(), target.to_owned());
            }
        }

        match token.text.as_str() {
            "{" => brace_depth += 1,
            "}" => {
                brace_depth = brace_depth
                    .checked_sub(1)
                    .ok_or_else(|| "source module braces underflowed".to_owned())?;
            }
            _ => {}
        }
    }

    if brace_depth != 0 {
        return Err(format!(
            "source module ended with brace depth {brace_depth}, expected zero"
        ));
    }
    Ok(aliases)
}

fn outer_type_name(mut tokens: &[RustToken]) -> Option<&str> {
    while tokens.first().map(|token| token.text.as_str()) == Some("(") {
        let close = matching_delimiter(tokens, 0, "(", ")").ok()?;
        if close + 1 != tokens.len() {
            break;
        }
        let inner = &tokens[1..close];
        if split_top_level(inner, ",").ok()?.len() != 1 {
            return None;
        }
        tokens = inner;
    }

    let mut name = None;
    for token in tokens {
        if matches!(token.text.as_str(), "<" | "(" | "[" | "{" | "," | "where") {
            break;
        }
        if is_identifier(&token.text)
            && !matches!(
                token.text.as_str(),
                "crate" | "self" | "super" | "mut" | "const" | "dyn"
            )
        {
            name = Some(token.text.as_str());
        }
    }
    name
}

fn resolve_catalog_type(name: &str, aliases: &BTreeMap<String, String>) -> Option<String> {
    let mut current = name;
    let mut visited = Vec::new();

    for _ in 0..=aliases.len() {
        if is_catalog_type_name(current) {
            return Some(current.to_owned());
        }
        if visited.contains(&current) {
            return None;
        }
        visited.push(current);
        current = aliases.get(current)?.as_str();
    }
    None
}

fn is_impl_block_start(tokens: &[RustToken], index: usize) -> bool {
    let Some(previous) = index
        .checked_sub(1)
        .and_then(|previous| tokens.get(previous))
    else {
        return true;
    };
    matches!(
        previous.text.as_str(),
        "{" | "}" | ";" | "]" | "unsafe" | "default"
    )
}

fn is_catalog_type_name(name: &str) -> bool {
    EXPECTED_SCALAR_ENUMS.contains(&name)
        || EXPECTED_PUBLIC_STRUCTS.contains(&name)
        || EXPECTED_PUBLIC_STRUCTURAL_ENUMS.contains(&name)
}

fn scan_lib_surface(source: &str) -> Result<LibSurfaceScan, String> {
    let tokens = lex_rust(source)?;
    let mut scan = LibSurfaceScan::default();
    let mut brace_depth = 0_usize;

    for (index, token) in tokens.iter().enumerate() {
        let next = tokens.get(index + 1).map(|token| token.text.as_str());

        if token.text == "impl" {
            scan.unexpected_explicit_impls
                .push(token_context(&tokens, index));
        }
        if brace_depth == 0 {
            if token.text == "mod" {
                scan.private_modules
                    .push(next.unwrap_or("<missing>").to_owned());
            }
            if token.text == "pub" {
                match next {
                    Some("(") => {}
                    Some("use") => {
                        let semicolon = find_token(&tokens, index + 2, ";")
                            .ok_or_else(|| "crate-root pub use omitted its semicolon".to_owned())?;
                        scan.public_reexports
                            .push(concat_variant_tokens(&tokens[index..=semicolon]));
                    }
                    Some(kind) => scan.unexpected_public_items.push(format!("pub {kind}")),
                    None => scan
                        .unexpected_public_items
                        .push("pub <missing>".to_owned()),
                }
            }
            if is_identifier(&token.text) && next == Some("!") {
                scan.unexpected_macro_invocations.push(token.text.clone());
            }
        }

        match token.text.as_str() {
            "{" => brace_depth += 1,
            "}" => {
                brace_depth = brace_depth
                    .checked_sub(1)
                    .ok_or_else(|| "lib.rs braces underflowed".to_owned())?;
            }
            _ => {}
        }
    }

    if brace_depth != 0 {
        return Err(format!(
            "lib.rs ended with brace depth {brace_depth}, expected zero"
        ));
    }
    Ok(scan)
}

fn document_surface_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let (macro_start, macro_end) = match scalar_macro_range(source) {
        Ok(range) => range,
        Err(error) => {
            violations.push(error);
            return violations;
        }
    };

    let actual_macro = &source[macro_start..macro_end];
    match (lex_rust(actual_macro), lex_rust(EXPECTED_SCALAR_ENUM_MACRO)) {
        (Ok(actual), Ok(expected)) => {
            let actual: Vec<&str> = actual.iter().map(|token| token.text.as_str()).collect();
            let expected: Vec<&str> = expected.iter().map(|token| token.text.as_str()).collect();
            if actual != expected {
                violations.push("scalar_enum macro template mismatch".to_owned());
            }
        }
        (Err(error), _) => violations.push(format!("scalar_enum macro did not lex: {error}")),
        (_, Err(error)) => panic!("test-owned scalar macro allowlist did not lex: {error}"),
    }

    let mut masked = source.as_bytes().to_vec();
    for byte in &mut masked[macro_start..macro_end] {
        if !matches!(*byte, b'\n' | b'\r') {
            *byte = b' ';
        }
    }
    let masked = String::from_utf8(masked).expect("masking UTF-8 source with spaces stays UTF-8");
    let scan = match scan_document_surface(&masked) {
        Ok(scan) => scan,
        Err(error) => {
            violations.push(error);
            return violations;
        }
    };

    compare_exact_allowlist(
        "scalar enums",
        EXPECTED_SCALAR_ENUMS.iter().map(|name| (*name).to_owned()),
        scan.scalar_enums.iter().cloned(),
        &mut violations,
    );
    compare_exact_allowlist(
        "public structs",
        EXPECTED_PUBLIC_STRUCTS
            .iter()
            .map(|name| (*name).to_owned()),
        scan.public_structs.iter().cloned(),
        &mut violations,
    );
    compare_exact_allowlist(
        "public struct headers",
        EXPECTED_PUBLIC_STRUCTS
            .iter()
            .map(|name| format!("pubstruct{name}")),
        scan.public_struct_schemas
            .iter()
            .map(|schema| schema.header.clone()),
        &mut violations,
    );
    compare_exact_allowlist(
        "public structural enums",
        EXPECTED_PUBLIC_STRUCTURAL_ENUMS
            .iter()
            .map(|name| (*name).to_owned()),
        scan.public_structural_enums.iter().cloned(),
        &mut violations,
    );

    compare_struct_schema_catalog(
        "construction record schemas",
        &EXPECTED_CONSTRUCTION_RECORD_SCHEMAS,
        &scan.public_struct_schemas,
        177,
        &mut violations,
    );
    match &scan.acquisition_kind_schema {
        Some(schema) if schema.canonical == EXPECTED_ACQUISITION_KIND_SCHEMA => {
            if schema.variant_count != 3 {
                violations.push(format!(
                    "AcquisitionKind variant count mismatch: expected 3, actual {}",
                    schema.variant_count
                ));
            }
        }
        Some(schema) => violations.push(format!(
            "AcquisitionKind schema mismatch: expected {EXPECTED_ACQUISITION_KIND_SCHEMA:?}, actual {:?}",
            schema.canonical
        )),
        None => violations.push("AcquisitionKind schema is missing".to_owned()),
    }
    compare_struct_schema_catalog(
        "document shell schemas",
        &EXPECTED_DOCUMENT_SHELL_SCHEMAS,
        &scan.public_struct_schemas,
        36,
        &mut violations,
    );
    compare_struct_schema_catalog(
        "derived shell schemas",
        &EXPECTED_DERIVED_SHELL_SCHEMAS,
        &scan.public_struct_schemas,
        38,
        &mut violations,
    );
    compare_exact_allowlist(
        "structural sum schemas",
        EXPECTED_STRUCTURAL_SUM_SCHEMAS
            .iter()
            .map(|schema| (*schema).to_owned()),
        scan.public_structural_enum_schemas
            .iter()
            .map(|schema| schema.canonical.clone()),
        &mut violations,
    );
    let structural_variant_count: usize = scan
        .public_structural_enum_schemas
        .iter()
        .map(|schema| schema.variant_count)
        .sum();
    if structural_variant_count != 56 {
        violations.push(format!(
            "structural sum variant count mismatch: expected 56, actual {structural_variant_count}"
        ));
    }

    let expected_methods = EXPECTED_SCALAR_ENUMS
        .iter()
        .map(|name| format!("{name}::as_str"));
    let actual_methods = scan
        .scalar_enums
        .iter()
        .map(|name| format!("{name}::as_str"));
    compare_exact_allowlist(
        "public inherent methods",
        expected_methods,
        actual_methods,
        &mut violations,
    );

    let expected_derives = EXPECTED_SCALAR_ENUMS
        .iter()
        .map(|name| format!("{name}:Clone,Copy,Debug,Eq,PartialEq,Hash"));
    let actual_derives = scan
        .scalar_enums
        .iter()
        .map(|name| format!("{name}:Clone,Copy,Debug,Eq,PartialEq,Hash"));
    compare_exact_allowlist(
        "public derives",
        expected_derives,
        actual_derives,
        &mut violations,
    );
    compare_exact_allowlist(
        "outer attributes",
        EXPECTED_DOCUMENT_OUTER_ATTRIBUTES
            .iter()
            .map(|attribute| (*attribute).to_owned()),
        scan.outer_attributes.iter().cloned(),
        &mut violations,
    );

    violations.extend(
        scan.unexpected_public_items
            .iter()
            .map(|item| format!("unexpected public item `{item}`")),
    );
    violations.extend(
        scan.unexpected_explicit_impls
            .iter()
            .map(|item| format!("unexpected explicit impl `{item}`")),
    );
    violations.extend(
        scan.unexpected_macro_invocations
            .iter()
            .map(|item| format!("unexpected macro invocation `{item}!`")),
    );
    violations
}

fn compare_exact_allowlist(
    label: &str,
    expected: impl IntoIterator<Item = String>,
    actual: impl IntoIterator<Item = String>,
    violations: &mut Vec<String>,
) {
    let expected = count_names(expected);
    let actual = count_names(actual);
    if actual != expected {
        violations.push(format!(
            "{label} allowlist mismatch: expected {expected:?}, actual {actual:?}"
        ));
    }
}

fn compare_struct_schema_catalog(
    label: &str,
    expected: &[&str],
    actual: &[StructSurface],
    expected_field_count: usize,
    violations: &mut Vec<String>,
) {
    let expected_names: Vec<&str> = expected
        .iter()
        .map(|schema| {
            schema
                .split_once('|')
                .expect("test-owned struct schema has a name separator")
                .0
        })
        .collect();
    let selected: Vec<&StructSurface> = actual
        .iter()
        .filter(|schema| expected_names.contains(&schema.name.as_str()))
        .collect();
    compare_exact_allowlist(
        label,
        expected.iter().map(|schema| (*schema).to_owned()),
        selected.iter().map(|schema| schema.canonical.clone()),
        violations,
    );
    let actual_field_count: usize = selected.iter().map(|schema| schema.field_count).sum();
    if actual_field_count != expected_field_count {
        violations.push(format!(
            "{label} field count mismatch: expected {expected_field_count}, actual {actual_field_count}"
        ));
    }
}

fn count_names(items: impl IntoIterator<Item = String>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

fn scalar_macro_range(source: &str) -> Result<(usize, usize), String> {
    let tokens = lex_rust(source)?;
    let mut ranges = Vec::new();

    for index in 0..tokens.len().saturating_sub(3) {
        if tokens[index].text == "macro_rules"
            && tokens[index + 1].text == "!"
            && tokens[index + 2].text == "scalar_enum"
            && tokens[index + 3].text == "{"
        {
            let mut depth = 0_usize;
            let mut end = None;
            for token in &tokens[index + 3..] {
                match token.text.as_str() {
                    "{" => depth += 1,
                    "}" => {
                        depth = depth
                            .checked_sub(1)
                            .ok_or_else(|| "scalar_enum macro braces underflowed".to_owned())?;
                        if depth == 0 {
                            end = Some(token.end);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let end = end.ok_or_else(|| "scalar_enum macro was not closed".to_owned())?;
            ranges.push((tokens[index].start, end));
        }
    }

    match ranges.as_slice() {
        [range] => Ok(*range),
        _ => Err(format!(
            "expected exactly one private scalar_enum macro definition, found {}",
            ranges.len()
        )),
    }
}

fn scan_document_surface(source: &str) -> Result<DocumentSurfaceScan, String> {
    let tokens = lex_rust(source)?;
    let mut scan = DocumentSurfaceScan::default();
    let mut brace_depth = 0_usize;

    for (index, token) in tokens.iter().enumerate() {
        let next = tokens.get(index + 1).map(|token| token.text.as_str());
        let after_next = tokens.get(index + 2).map(|token| token.text.as_str());

        if token.text == "#"
            && (next == Some("[") || (next == Some("!") && after_next == Some("[")))
        {
            let inner = next == Some("!");
            let open = index + if inner { 2 } else { 1 };
            let close = matching_delimiter(&tokens, open, "[", "]")?;
            let attribute = concat_tokens(&tokens[index..=close]);
            let target = if inner {
                "crate".to_owned()
            } else {
                let target_start = close + 1;
                let target_len =
                    if tokens.get(target_start).map(|token| token.text.as_str()) == Some("pub") {
                        3
                    } else {
                        2
                    };
                let target_end = target_start + target_len;
                let target_tokens = tokens.get(target_start..target_end).ok_or_else(|| {
                    format!("outer attribute {attribute} omitted its target item")
                })?;
                concat_tokens(target_tokens)
            };
            scan.outer_attributes.push(format!("{attribute}->{target}"));
        }
        if token.text == "impl" {
            scan.unexpected_explicit_impls
                .push(token_context(&tokens, index));
        }
        if is_identifier(&token.text)
            && next == Some("!")
            && (token.text != "scalar_enum" || brace_depth != 0)
        {
            scan.unexpected_macro_invocations.push(token.text.clone());
        }

        if brace_depth == 0 {
            if token.text == "enum" && next == Some("AcquisitionKind") {
                if scan.acquisition_kind_schema.is_some() {
                    return Err("AcquisitionKind was declared more than once".to_owned());
                }
                scan.acquisition_kind_schema =
                    Some(parse_enum_surface_at_name(&tokens, index + 1)?);
            }
            if token.text == "scalar_enum" && next == Some("!") {
                if after_next != Some("(") {
                    return Err("scalar_enum invocation omitted its opening parenthesis".to_owned());
                }
                let name = tokens
                    .get(index + 3)
                    .ok_or_else(|| "scalar_enum invocation omitted its type name".to_owned())?;
                if !is_identifier(&name.text) {
                    return Err(format!(
                        "scalar_enum invocation used non-identifier type token {:?}",
                        name.text
                    ));
                }
                scan.scalar_enums.push(name.text.clone());
            }

            if token.text == "pub" {
                match next {
                    Some("(") => {}
                    Some("struct") => {
                        let name = after_next
                            .ok_or_else(|| "public struct omitted its name".to_owned())?
                            .to_owned();
                        scan.public_structs.push(name);
                        scan.public_struct_schemas
                            .push(parse_struct_surface(&tokens, index)?);
                    }
                    Some("enum") => {
                        let name = after_next
                            .ok_or_else(|| "public enum omitted its name".to_owned())?
                            .to_owned();
                        scan.public_structural_enums.push(name);
                        scan.public_structural_enum_schemas
                            .push(parse_enum_surface(&tokens, index)?);
                    }
                    Some(kind) => scan.unexpected_public_items.push(format!("pub {kind}")),
                    None => scan
                        .unexpected_public_items
                        .push("pub <missing>".to_owned()),
                }
            }
        }

        match token.text.as_str() {
            "{" => brace_depth += 1,
            "}" => {
                brace_depth = brace_depth
                    .checked_sub(1)
                    .ok_or_else(|| "document.rs braces underflowed".to_owned())?;
            }
            _ => {}
        }
    }

    if brace_depth != 0 {
        return Err(format!(
            "document.rs ended with brace depth {brace_depth}, expected zero"
        ));
    }
    Ok(scan)
}

fn parse_struct_surface(tokens: &[RustToken], pub_index: usize) -> Result<StructSurface, String> {
    let name = tokens
        .get(pub_index + 2)
        .ok_or_else(|| "public struct omitted its name".to_owned())?
        .text
        .clone();
    let open = find_token(tokens, pub_index + 3, "{")
        .ok_or_else(|| format!("public struct {name} omitted its field body"))?;
    let close = matching_delimiter(tokens, open, "{", "}")?;
    let fields = split_top_level(&tokens[open + 1..close], ",")?;
    let mut canonical_fields = Vec::new();

    for field in fields.into_iter().filter(|field| !field.is_empty()) {
        let (public, field) = if field.first().map(|token| token.text.as_str()) == Some("pub") {
            (true, &field[1..])
        } else {
            (false, field)
        };
        let colon = field
            .iter()
            .position(|token| token.text == ":")
            .ok_or_else(|| format!("struct {name} field omitted its type separator"))?;
        if colon != 1 {
            return Err(format!(
                "struct {name} field used an unsupported declaration: {}",
                concat_tokens(field)
            ));
        }
        let field_name = &field[0].text;
        let field_type = concat_tokens(&field[colon + 1..]);
        canonical_fields.push(format!(
            "{}{field_name}:{field_type}",
            if public { "pub " } else { "" }
        ));
    }

    Ok(StructSurface {
        header: concat_tokens(&tokens[pub_index..open]),
        canonical: format!("{name}|{}", canonical_fields.join(";")),
        name,
        field_count: canonical_fields.len(),
    })
}

fn parse_enum_surface(tokens: &[RustToken], pub_index: usize) -> Result<EnumSurface, String> {
    parse_enum_surface_at_name(tokens, pub_index + 2)
}

fn parse_enum_surface_at_name(
    tokens: &[RustToken],
    name_index: usize,
) -> Result<EnumSurface, String> {
    let name = tokens
        .get(name_index)
        .ok_or_else(|| "public enum omitted its name".to_owned())?
        .text
        .clone();
    let open = find_token(tokens, name_index + 1, "{")
        .ok_or_else(|| format!("public enum {name} omitted its variant body"))?;
    let close = matching_delimiter(tokens, open, "{", "}")?;
    let header = concat_tokens(&tokens[name_index..open]);
    let variants = split_top_level(&tokens[open + 1..close], ",")?;
    let canonical_variants: Vec<String> = variants
        .into_iter()
        .filter(|variant| !variant.is_empty())
        .map(concat_variant_tokens)
        .collect();

    Ok(EnumSurface {
        canonical: format!("{header}|{}", canonical_variants.join(";")),
        variant_count: canonical_variants.len(),
    })
}

fn find_token(tokens: &[RustToken], start: usize, expected: &str) -> Option<usize> {
    tokens[start..]
        .iter()
        .position(|token| token.text == expected)
        .map(|offset| start + offset)
}

fn matching_delimiter(
    tokens: &[RustToken],
    open_index: usize,
    open: &str,
    close: &str,
) -> Result<usize, String> {
    let mut depth = 0_usize;
    for (offset, token) in tokens[open_index..].iter().enumerate() {
        if token.text == open {
            depth += 1;
        } else if token.text == close {
            depth = depth
                .checked_sub(1)
                .ok_or_else(|| format!("delimiter {close} underflowed"))?;
            if depth == 0 {
                return Ok(open_index + offset);
            }
        }
    }
    Err(format!("delimiter {open} was not closed by {close}"))
}

fn split_top_level<'a>(
    tokens: &'a [RustToken],
    separator: &str,
) -> Result<Vec<&'a [RustToken]>, String> {
    let mut parts = Vec::new();
    let mut start = 0_usize;
    let mut parens = 0_usize;
    let mut brackets = 0_usize;
    let mut braces = 0_usize;
    let mut angles = 0_usize;

    for (index, token) in tokens.iter().enumerate() {
        match token.text.as_str() {
            "(" => parens += 1,
            ")" => parens = checked_delimiter_depth(parens, ")")?,
            "[" => brackets += 1,
            "]" => brackets = checked_delimiter_depth(brackets, "]")?,
            "{" => braces += 1,
            "}" => braces = checked_delimiter_depth(braces, "}")?,
            "<" => angles += 1,
            ">" => angles = checked_delimiter_depth(angles, ">")?,
            _ => {}
        }
        if token.text == separator && parens == 0 && brackets == 0 && braces == 0 && angles == 0 {
            parts.push(&tokens[start..index]);
            start = index + 1;
        }
    }
    parts.push(&tokens[start..]);
    Ok(parts)
}

fn checked_delimiter_depth(depth: usize, close: &str) -> Result<usize, String> {
    depth
        .checked_sub(1)
        .ok_or_else(|| format!("delimiter {close} underflowed while parsing a public item"))
}

fn concat_tokens(tokens: &[RustToken]) -> String {
    tokens.iter().map(|token| token.text.as_str()).collect()
}

fn concat_variant_tokens(tokens: &[RustToken]) -> String {
    tokens
        .iter()
        .enumerate()
        .filter(|(index, token)| {
            token.text != "," || tokens.get(index + 1).map(|next| next.text.as_str()) != Some("}")
        })
        .map(|(_, token)| token.text.as_str())
        .collect()
}

fn token_context(tokens: &[RustToken], start: usize) -> String {
    tokens[start..tokens.len().min(start + 6)]
        .iter()
        .map(|token| token.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_identifier(token: &str) -> bool {
    let mut bytes = token.bytes();
    matches!(bytes.next(), Some(first) if first == b'_' || first.is_ascii_alphabetic())
        && bytes.all(|byte| byte == b'_' || byte.is_ascii_alphanumeric())
}

fn lex_rust(source: &str) -> Result<Vec<RustToken>, String> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0_usize;

    while index < bytes.len() {
        if bytes[index].is_ascii_whitespace() {
            index += 1;
            continue;
        }

        if bytes[index..].starts_with(b"//") {
            index += 2;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }

        if bytes[index..].starts_with(b"/*") {
            index += 2;
            let mut depth = 1_usize;
            while index < bytes.len() && depth > 0 {
                if bytes[index..].starts_with(b"/*") {
                    depth += 1;
                    index += 2;
                } else if bytes[index..].starts_with(b"*/") {
                    depth -= 1;
                    index += 2;
                } else {
                    index += 1;
                }
            }
            if depth != 0 {
                return Err("unterminated block comment in document.rs".to_owned());
            }
            continue;
        }

        let start = index;
        if bytes[index] == b'"' {
            index += 1;
            let mut escaped = false;
            while index < bytes.len() {
                let byte = bytes[index];
                index += 1;
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    break;
                }
            }
            if !source[start..index].ends_with('"') {
                return Err("unterminated string literal in document.rs".to_owned());
            }
        } else if bytes[index] == b'\'' {
            let character = source[index + 1..].chars().next();
            let closing_quote = character
                .filter(|character| *character != '\\')
                .map(|character| index + 1 + character.len_utf8())
                .filter(|closing| bytes.get(*closing) == Some(&b'\''));
            if let Some(closing) = closing_quote {
                index = closing + 1;
            } else if bytes.get(index + 1) == Some(&b'\\') {
                index += 1;
                let mut escaped = false;
                while index < bytes.len() {
                    let byte = bytes[index];
                    index += 1;
                    if escaped {
                        escaped = false;
                    } else if byte == b'\\' {
                        escaped = true;
                    } else if byte == b'\'' {
                        break;
                    } else if byte == b'\n' {
                        index = start + 1;
                        break;
                    }
                }
            } else {
                index += 1;
            }
        } else if bytes[index] == b'_' || bytes[index].is_ascii_alphanumeric() {
            index += 1;
            while index < bytes.len()
                && (bytes[index] == b'_' || bytes[index].is_ascii_alphanumeric())
            {
                index += 1;
            }
        } else {
            index += 1;
        }

        let text = source
            .get(start..index)
            .ok_or_else(|| "lexer split document.rs inside UTF-8".to_owned())?
            .to_owned();
        tokens.push(RustToken {
            text,
            start,
            end: index,
        });
    }

    Ok(tokens)
}
