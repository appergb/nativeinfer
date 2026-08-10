use std::error::Error;
use std::hash::Hash;

use nativeinfer_core::manifest::{parse_model_manifest, parse_runtime_manifest};
use nativeinfer_core::portable::{
    PortablePathError, PortablePathErrorKind, PortablePathIdentityKey, ValidatedPortablePath,
    ValidatedPortablePathSegment,
};
use nativeinfer_spike_contract::InputIdentity;
use nativeinfer_spike_contract::{
    AcceleratorClass, AcceleratorInventory, AcceleratorRecord, AccessClass, Acquisition,
    AcquisitionDraft, Architecture, ArtifactIdentity, ArtifactTarget, ArtifactTargetRole,
    AssertionKind, AttemptNumber, BuildEnvironment, BuildOutcome, BuildRecipeOption, ByteCount,
    ComparisonFacts, CompileMode, ComponentAcquisitionFacts, ComponentAcquisitionFactsDraft,
    ComponentIdentity, ComponentRole, ConversionIdentity, DigestEncoding, DigestRole, DocumentKind,
    DurationBucket, EvidenceArtifact, EvidenceArtifactStorageKey, EvidenceError,
    ExecutionArtifactIdentity, ExecutionArtifactIdentityDraft, ExecutionArtifactOwner,
    ExecutionLeg, ExecutionRole, ExitCode, ExpectedPolicyDocument, ExpectedPolicyDraft,
    FailureCategory, FailureObservation, FixtureDocument, FixtureDraft, FixtureIdentity,
    FixtureKind, FixtureSource, GovernedObjectKind, ImmutableRevision, IndexEntryDocument,
    InvocationConversion, InvocationOption, InvocationRecord, InvocationRecordDraft,
    InvocationTarget, JsonSafeU64, LanguageTag, LegKind, LifecycleIterationSample,
    LogicalModelIdentity, MeasurementUnit, MediaClass, MemoryDomain, MemoryPoolRecord,
    Milliseconds, NotAttemptedReason, Notice, Observation, OpaqueId, OperatingSystem,
    OperationMode, PolicyExpectation, PoolMemoryBytes, PortablePathSegmentId, PortableRelativeRef,
    PrimitiveBuildError, PrivacyClass, ProcessTermination, RealTimeFactor, RedactedEnvironment,
    RedistributionStatus, ReferenceSourceIdentity, ReferenceState, RightsRecord, RunDocument,
    RunDraft, SafeReferenceId, SafeToken, SanitizedBuildRecipe, SanitizedBuildRecipeDraft,
    SanitizedInvocation, SanitizedInvocationDraft, SanitizedToolchainIdentity, ScenarioEvidence,
    ScenarioInput, ScenarioKind, ScenarioMeasurements, ScenarioOutcome, ScenarioSetup,
    SelectedExecutionArtifact, Sha256Digest, SignalNumber, SourceIdentity, SourceRevision,
    SubjectIdentity, SubjectIdentityDraft, ToolchainRevision, UnavailableReason, UnitKind,
    UnixMillis,
};

const MODEL: &[u8] = br#"{
  "schema_version": 1,
  "model_id": "model",
  "revision": "0123456789abcdef0123456789abcdef01234567",
  "license": "MIT",
  "artifacts": [{
    "path": "weights/model.bin",
    "size_bytes": 1,
    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  }],
  "runtime_ids": ["runtime"]
}"#;

const RUNTIME: &[u8] = br#"{
  "schema_version": 1,
  "runtime_id": "runtime",
  "revision": "0123456789abcdef0123456789abcdef01234567",
  "license": "MIT",
  "backend": "cpu",
  "artifacts": [{
    "path": "bin/runtime",
    "size_bytes": 1,
    "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
  }],
  "platforms": [{"os": "linux", "arch": "x86_64"}]
}"#;

fn main() -> Result<(), Box<dyn Error>> {
    witness_primitive_surface()?;
    witness_scalar_enums();
    witness_public_records()?;
    witness_structural_sums()?;

    let _: fn(&FixtureDocument, &ExpectedPolicyDocument, &RunDocument, &IndexEntryDocument) =
        validated_document_names;
    let _: fn(
        &SanitizedBuildRecipe,
        &ExecutionArtifactIdentity,
        &SubjectIdentity,
        &Acquisition,
        &ComponentAcquisitionFacts,
        &SanitizedInvocation,
        &InvocationRecord,
    ) = validated_derived_names;

    let _: RunDraft = deep_source_build_run_draft()?;
    let _ = parse_model_manifest(MODEL)?;
    let _ = parse_runtime_manifest(RUNTIME)?;
    Ok(())
}

fn witness_primitive_surface() -> Result<(), Box<dyn Error>> {
    let json = JsonSafeU64::new(9_007_199_254_740_991)?;
    let timestamp = UnixMillis::new(0)?;
    let digest =
        Sha256Digest::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")?;
    let revision = ImmutableRevision::parse("0123456789abcdef0123456789abcdef01234567")?;
    let maximum_token = format!("a{}z", "x".repeat(94));
    let token = SafeToken::parse(&maximum_token)?;
    let opaque = OpaqueId::parse("A")?;
    let maximum_reference = format!("a{}z", "x".repeat(126));
    let reference_id = SafeReferenceId::parse(&maximum_reference)?;
    let maximum_segment_id = "a".repeat(96);
    let segment_id = PortablePathSegmentId::parse(&maximum_segment_id)?;
    let relative = PortableRelativeRef::parse("fixtures/fixture-v1.json")?;
    let storage = EvidenceArtifactStorageKey::parse("r/x")?;
    let maximum_storage_key = storage_key_with_lengths(16, 240);
    let maximum_storage = EvidenceArtifactStorageKey::parse(&maximum_storage_key)?;
    let maximum_language_tag = "a".repeat(35);
    let language = LanguageTag::parse(&maximum_language_tag)?;
    let attempt = AttemptNumber::new(u64::from(u32::MAX))?;
    let exit = ExitCode::new(i64::from(i32::MIN))?;
    let signal = SignalNumber::new(u64::from(u16::MAX))?;

    let _: u64 = json.get();
    let _: u64 = timestamp.get();
    let _: u64 = attempt.get();
    let _: i32 = exit.get();
    let _: u16 = signal.get();
    let _: &str = digest.as_str();
    let _: &str = revision.as_str();
    let _: &str = token.as_str();
    let _: &str = opaque.as_str();
    let _: &str = reference_id.as_str();
    let _: &str = segment_id.as_str();
    let _: &str = relative.as_str();
    let _: &PortablePathIdentityKey = relative.identity_key();
    let _: &str = storage.as_str();
    let _: &str = maximum_storage.as_str();
    let _: &str = language.as_str();

    let first_path = ValidatedPortablePath::parse("Models/Model.bin")?;
    let _: &str = first_path.as_str();
    let first_key: &PortablePathIdentityKey = first_path.identity_key();
    identity_traits(first_key);
    consume_path(first_path);
    let second_path = ValidatedPortablePath::parse("models/model.bin")?;
    consume_path(second_path);

    let first_segment = ValidatedPortablePathSegment::parse("model.bin")?;
    let _: &str = first_segment.as_str();
    consume_segment(first_segment);
    let second_segment = ValidatedPortablePathSegment::parse("other.bin")?;
    consume_segment(second_segment);

    let invalid = match ValidatedPortablePath::parse("C:/invalid") {
        Ok(_) => return Err("invalid path unexpectedly parsed".into()),
        Err(error) => error,
    };
    portable_error_surface(&invalid);
    let _: PortablePathErrorKind = PortablePathErrorKind::InvalidPortableRef;
    let _: PortablePathErrorKind = PortablePathErrorKind::ResourceLimit;

    let primitive_error = match SafeToken::parse("invalid/token") {
        Ok(_) => return Err("invalid token unexpectedly parsed".into()),
        Err(error) => error,
    };
    primitive_error_surface(primitive_error);
    let _ = evidence_error_surface;
    Ok(())
}

fn witness_scalar_enums() {
    let values: [(DocumentKind, &'static str); 4] = [
        (DocumentKind::Fixture, "fixture"),
        (DocumentKind::ExpectedPolicy, "expected_policy"),
        (DocumentKind::Run, "run"),
        (DocumentKind::IndexEntry, "index_entry"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            DocumentKind::Fixture
            | DocumentKind::ExpectedPolicy
            | DocumentKind::Run
            | DocumentKind::IndexEntry => {}
        }
    }

    let values: [(FixtureKind, &'static str); 5] = [
        (FixtureKind::Speech, "speech"),
        (FixtureKind::Silence, "silence"),
        (FixtureKind::InvalidMedia, "invalid_media"),
        (FixtureKind::LongAudio, "long_audio"),
        (FixtureKind::CancelBoundary, "cancel_boundary"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            FixtureKind::Speech
            | FixtureKind::Silence
            | FixtureKind::InvalidMedia
            | FixtureKind::LongAudio
            | FixtureKind::CancelBoundary => {}
        }
    }

    let values: [(MediaClass, &'static str); 2] = [
        (MediaClass::Audio, "audio"),
        (MediaClass::InvalidBytes, "invalid_bytes"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            MediaClass::Audio | MediaClass::InvalidBytes => {}
        }
    }

    let values: [(DurationBucket, &'static str); 5] = [
        (DurationBucket::NotAudio, "not_audio"),
        (DurationBucket::Under30Seconds, "under_30_seconds"),
        (
            DurationBucket::Between30SecondsAnd5Minutes,
            "between_30_seconds_and_5_minutes",
        ),
        (DurationBucket::Over5Minutes, "over_5_minutes"),
        (DurationBucket::NotRecorded, "not_recorded"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            DurationBucket::NotAudio
            | DurationBucket::Under30Seconds
            | DurationBucket::Between30SecondsAnd5Minutes
            | DurationBucket::Over5Minutes
            | DurationBucket::NotRecorded => {}
        }
    }

    let values: [(AssertionKind, &'static str); 5] = [
        (AssertionKind::RecognizeSpeech, "recognize_speech"),
        (AssertionKind::RecognizeSilence, "recognize_silence"),
        (AssertionKind::RejectInvalidMedia, "reject_invalid_media"),
        (AssertionKind::HandleLongAudio, "handle_long_audio"),
        (AssertionKind::CancellationBoundary, "cancellation_boundary"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            AssertionKind::RecognizeSpeech
            | AssertionKind::RecognizeSilence
            | AssertionKind::RejectInvalidMedia
            | AssertionKind::HandleLongAudio
            | AssertionKind::CancellationBoundary => {}
        }
    }

    let values: [(RedistributionStatus, &'static str); 3] = [
        (RedistributionStatus::Pending, "pending"),
        (RedistributionStatus::Approved, "approved"),
        (RedistributionStatus::Denied, "denied"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            RedistributionStatus::Pending
            | RedistributionStatus::Approved
            | RedistributionStatus::Denied => {}
        }
    }

    let values: [(ComponentRole, &'static str); 4] = [
        (ComponentRole::Model, "model"),
        (ComponentRole::Runtime, "runtime"),
        (ComponentRole::Runner, "runner"),
        (ComponentRole::Conversion, "conversion"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            ComponentRole::Model
            | ComponentRole::Runtime
            | ComponentRole::Runner
            | ComponentRole::Conversion => {}
        }
    }

    let values: [(ExecutionArtifactOwner, &'static str); 2] = [
        (ExecutionArtifactOwner::Model, "model"),
        (ExecutionArtifactOwner::Conversion, "conversion"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            ExecutionArtifactOwner::Model | ExecutionArtifactOwner::Conversion => {}
        }
    }

    let values: [(ArtifactTargetRole, &'static str); 2] = [
        (ArtifactTargetRole::Model, "model"),
        (ArtifactTargetRole::Conversion, "conversion"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            ArtifactTargetRole::Model | ArtifactTargetRole::Conversion => {}
        }
    }

    let values: [(ExecutionRole, &'static str); 5] = [
        (ExecutionRole::ModelPayload, "model_payload"),
        (ExecutionRole::Tokenizer, "tokenizer"),
        (ExecutionRole::Configuration, "configuration"),
        (ExecutionRole::Adapter, "adapter"),
        (ExecutionRole::Auxiliary, "auxiliary"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            ExecutionRole::ModelPayload
            | ExecutionRole::Tokenizer
            | ExecutionRole::Configuration
            | ExecutionRole::Adapter
            | ExecutionRole::Auxiliary => {}
        }
    }

    let values: [(OperatingSystem, &'static str); 3] = [
        (OperatingSystem::Macos, "macos"),
        (OperatingSystem::Windows, "windows"),
        (OperatingSystem::Linux, "linux"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            OperatingSystem::Macos | OperatingSystem::Windows | OperatingSystem::Linux => {}
        }
    }

    let values: [(Architecture, &'static str); 2] = [
        (Architecture::Aarch64, "aarch64"),
        (Architecture::X86_64, "x86_64"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            Architecture::Aarch64 | Architecture::X86_64 => {}
        }
    }

    let values: [(MemoryDomain, &'static str); 3] = [
        (MemoryDomain::System, "system"),
        (MemoryDomain::Unified, "unified"),
        (MemoryDomain::DeviceLocal, "device_local"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            MemoryDomain::System | MemoryDomain::Unified | MemoryDomain::DeviceLocal => {}
        }
    }

    let values: [(AcceleratorClass, &'static str); 4] = [
        (AcceleratorClass::IntegratedGpu, "integrated_gpu"),
        (AcceleratorClass::NeuralProcessor, "neural_processor"),
        (AcceleratorClass::DiscreteGpu, "discrete_gpu"),
        (AcceleratorClass::Other, "other"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            AcceleratorClass::IntegratedGpu
            | AcceleratorClass::NeuralProcessor
            | AcceleratorClass::DiscreteGpu
            | AcceleratorClass::Other => {}
        }
    }

    let values: [(ScenarioKind, &'static str); 15] = [
        (ScenarioKind::Probe, "probe"),
        (ScenarioKind::Validate, "validate"),
        (ScenarioKind::Load, "load"),
        (ScenarioKind::Infer, "infer"),
        (ScenarioKind::Stream, "stream"),
        (ScenarioKind::Cancel, "cancel"),
        (ScenarioKind::Metrics, "metrics"),
        (ScenarioKind::Unload, "unload"),
        (ScenarioKind::InvalidMedia, "invalid_media"),
        (ScenarioKind::LongAudio, "long_audio"),
        (ScenarioKind::OomSimulation, "oom_simulation"),
        (ScenarioKind::CorruptModel, "corrupt_model"),
        (ScenarioKind::CrashRecovery, "crash_recovery"),
        (ScenarioKind::RepeatedLoadUnload, "repeated_load_unload"),
        (ScenarioKind::CpuFallback, "cpu_fallback"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            ScenarioKind::Probe
            | ScenarioKind::Validate
            | ScenarioKind::Load
            | ScenarioKind::Infer
            | ScenarioKind::Stream
            | ScenarioKind::Cancel
            | ScenarioKind::Metrics
            | ScenarioKind::Unload
            | ScenarioKind::InvalidMedia
            | ScenarioKind::LongAudio
            | ScenarioKind::OomSimulation
            | ScenarioKind::CorruptModel
            | ScenarioKind::CrashRecovery
            | ScenarioKind::RepeatedLoadUnload
            | ScenarioKind::CpuFallback => {}
        }
    }

    let values: [(LegKind, &'static str); 3] = [
        (LegKind::Primary, "primary"),
        (LegKind::Fallback, "fallback"),
        (LegKind::Recovery, "recovery"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            LegKind::Primary | LegKind::Fallback | LegKind::Recovery => {}
        }
    }

    let values: [(FailureCategory, &'static str); 12] = [
        (FailureCategory::InputRejected, "input_rejected"),
        (FailureCategory::ArtifactInvalid, "artifact_invalid"),
        (FailureCategory::ArtifactMissing, "artifact_missing"),
        (FailureCategory::BuildFailed, "build_failed"),
        (FailureCategory::LoadFailed, "load_failed"),
        (FailureCategory::OutOfMemory, "out_of_memory"),
        (FailureCategory::CancellationFailed, "cancellation_failed"),
        (FailureCategory::RuntimeError, "runtime_error"),
        (FailureCategory::RunnerCrash, "runner_crash"),
        (FailureCategory::Timeout, "timeout"),
        (
            FailureCategory::UnsupportedOperation,
            "unsupported_operation",
        ),
        (FailureCategory::MeasurementFailed, "measurement_failed"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            FailureCategory::InputRejected
            | FailureCategory::ArtifactInvalid
            | FailureCategory::ArtifactMissing
            | FailureCategory::BuildFailed
            | FailureCategory::LoadFailed
            | FailureCategory::OutOfMemory
            | FailureCategory::CancellationFailed
            | FailureCategory::RuntimeError
            | FailureCategory::RunnerCrash
            | FailureCategory::Timeout
            | FailureCategory::UnsupportedOperation
            | FailureCategory::MeasurementFailed => {}
        }
    }

    let values: [(UnitKind, &'static str); 4] = [
        (UnitKind::UnicodeScalar, "unicode_scalar"),
        (UnitKind::GraphemeCluster, "grapheme_cluster"),
        (UnitKind::Word, "word"),
        (UnitKind::Segment, "segment"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            UnitKind::UnicodeScalar
            | UnitKind::GraphemeCluster
            | UnitKind::Word
            | UnitKind::Segment => {}
        }
    }

    let values: [(OperationMode, &'static str); 5] = [
        (OperationMode::File, "file"),
        (OperationMode::Batch, "batch"),
        (OperationMode::Offline, "offline"),
        (OperationMode::SimulatedStreaming, "simulated_streaming"),
        (OperationMode::Streaming, "streaming"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            OperationMode::File
            | OperationMode::Batch
            | OperationMode::Offline
            | OperationMode::SimulatedStreaming
            | OperationMode::Streaming => {}
        }
    }

    let values: [(CompileMode, &'static str); 2] = [
        (CompileMode::Debug, "debug"),
        (CompileMode::Release, "release"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            CompileMode::Debug | CompileMode::Release => {}
        }
    }

    let values: [(NotAttemptedReason, &'static str); 3] = [
        (NotAttemptedReason::NotRun, "not_run"),
        (
            NotAttemptedReason::NotSupportedByRunner,
            "not_supported_by_runner",
        ),
        (NotAttemptedReason::NotApplicable, "not_applicable"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            NotAttemptedReason::NotRun
            | NotAttemptedReason::NotSupportedByRunner
            | NotAttemptedReason::NotApplicable => {}
        }
    }

    let values: [(UnavailableReason, &'static str); 3] = [
        (UnavailableReason::SetupFailed, "setup_failed"),
        (UnavailableReason::MeasurementFailed, "measurement_failed"),
        (
            UnavailableReason::WithheldForPrivacy,
            "withheld_for_privacy",
        ),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            UnavailableReason::SetupFailed
            | UnavailableReason::MeasurementFailed
            | UnavailableReason::WithheldForPrivacy => {}
        }
    }

    let values: [(MeasurementUnit, &'static str); 3] = [
        (MeasurementUnit::Milliseconds, "milliseconds"),
        (MeasurementUnit::Bytes, "bytes"),
        (
            MeasurementUnit::RuntimeMsPerAudioMs,
            "runtime_ms_per_audio_ms",
        ),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            MeasurementUnit::Milliseconds
            | MeasurementUnit::Bytes
            | MeasurementUnit::RuntimeMsPerAudioMs => {}
        }
    }

    let values: [(AccessClass, &'static str); 3] = [
        (AccessClass::RepositorySafe, "repository_safe"),
        (AccessClass::Controlled, "controlled"),
        (AccessClass::Withheld, "withheld"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            AccessClass::RepositorySafe | AccessClass::Controlled | AccessClass::Withheld => {}
        }
    }

    let values: [(PrivacyClass, &'static str); 4] = [
        (PrivacyClass::PublicNonSensitive, "public_non_sensitive"),
        (
            PrivacyClass::NonPersonalControlled,
            "non_personal_controlled",
        ),
        (PrivacyClass::ConsentedRestricted, "consented_restricted"),
        (PrivacyClass::Withheld, "withheld"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            PrivacyClass::PublicNonSensitive
            | PrivacyClass::NonPersonalControlled
            | PrivacyClass::ConsentedRestricted
            | PrivacyClass::Withheld => {}
        }
    }

    let values: [(GovernedObjectKind, &'static str); 6] = [
        (GovernedObjectKind::FixtureSource, "fixture_source"),
        (GovernedObjectKind::ExpectedReference, "expected_reference"),
        (GovernedObjectKind::Component, "component"),
        (GovernedObjectKind::ComponentArtifact, "component_artifact"),
        (GovernedObjectKind::Source, "source"),
        (GovernedObjectKind::SourceArtifact, "source_artifact"),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            GovernedObjectKind::FixtureSource
            | GovernedObjectKind::ExpectedReference
            | GovernedObjectKind::Component
            | GovernedObjectKind::ComponentArtifact
            | GovernedObjectKind::Source
            | GovernedObjectKind::SourceArtifact => {}
        }
    }

    let values: [(DigestRole, &'static str); 4] = [
        (DigestRole::PolicyReference, "policy_reference"),
        (DigestRole::ComparisonReference, "comparison_reference"),
        (DigestRole::ComparisonHypothesis, "comparison_hypothesis"),
        (
            DigestRole::NormalizedOutputArtifact,
            "normalized_output_artifact",
        ),
    ];
    for (value, expected) in values {
        assert_eq!(value.as_str(), expected);
        match value {
            DigestRole::PolicyReference
            | DigestRole::ComparisonReference
            | DigestRole::ComparisonHypothesis
            | DigestRole::NormalizedOutputArtifact => {}
        }
    }
}

fn witness_public_records() -> Result<(), PrimitiveBuildError> {
    let _: FixtureDraft = fixture_draft()?;
    let _: ExpectedPolicyDraft = expected_policy_draft()?;
    let _: InputIdentity = input_identity()?;
    let _: FixtureSource = fixture_source()?;
    let _: ReferenceSourceIdentity = reference_source_identity()?;
    let _: RightsRecord = rights_record()?;
    let _: ArtifactIdentity = artifact_identity()?;
    let _: ComponentIdentity = component_identity()?;
    let _: SourceIdentity = source_identity()?;
    let _: LogicalModelIdentity = logical_model_identity()?;
    let _: SelectedExecutionArtifact = selected_execution_artifact()?;
    let _: SanitizedBuildRecipeDraft = sanitized_build_recipe_draft()?;
    let _: ExecutionArtifactIdentityDraft = execution_artifact_identity_draft()?;
    let _: SubjectIdentityDraft = subject_identity_draft()?;
    let _: ComponentAcquisitionFactsDraft = component_acquisition_facts_draft()?;
    let _: SanitizedToolchainIdentity = sanitized_toolchain_identity()?;
    let _: RedactedEnvironment = redacted_environment()?;
    let _: AcceleratorInventory = accelerator_inventory()?;
    let _: AcceleratorRecord = accelerator_record()?;
    let _: MemoryPoolRecord = memory_pool_record()?;
    let _: SanitizedInvocationDraft = sanitized_invocation_draft()?;
    let _: InvocationRecordDraft = invocation_record_draft()?;
    let _: ScenarioEvidence = scenario_evidence()?;
    let _: ExecutionLeg = execution_leg()?;
    let _: ArtifactTarget = artifact_target()?;
    let _: LifecycleIterationSample = lifecycle_iteration_sample()?;
    let _: FailureObservation = failure_observation()?;
    let _: ScenarioMeasurements = scenario_measurements()?;
    let _: Milliseconds = milliseconds()?;
    let _: ByteCount = byte_count()?;
    let _: PoolMemoryBytes = pool_memory_bytes()?;
    let _: RealTimeFactor = real_time_factor()?;
    let _: ComparisonFacts = comparison_facts()?;
    let _: RunDraft = deep_source_build_run_draft()?;
    Ok(())
}

fn fixture_draft() -> Result<FixtureDraft, PrimitiveBuildError> {
    Ok(FixtureDraft {
        fixture_id: segment_id("fixture")?,
        fixture_version: segment_id("v1")?,
        fixture_kind: FixtureKind::Speech,
        input_identity: input_identity()?,
        source: fixture_source()?,
        privacy_class: PrivacyClass::PublicNonSensitive,
        access_class: AccessClass::RepositorySafe,
        expected_policy_ref: portable_ref("policies/fixture-v1.json")?,
    })
}

fn expected_policy_draft() -> Result<ExpectedPolicyDraft, PrimitiveBuildError> {
    Ok(ExpectedPolicyDraft {
        fixture_id: segment_id("fixture")?,
        fixture_version: segment_id("v1")?,
        fixture_content_sha256: digest()?,
        expectation: PolicyExpectation::Structural {
            assertion_kind: AssertionKind::RecognizeSpeech,
        },
        access_class: AccessClass::RepositorySafe,
    })
}

fn input_identity() -> Result<InputIdentity, PrimitiveBuildError> {
    let language_tags: Vec<LanguageTag> = vec![language_tag()?];
    Ok(InputIdentity {
        content_sha256: digest()?,
        size_bytes: json_number(1)?,
        media_class: MediaClass::Audio,
        duration_bucket: DurationBucket::Under30Seconds,
        language_tags,
    })
}

fn fixture_source() -> Result<FixtureSource, PrimitiveBuildError> {
    Ok(FixtureSource {
        source_id: reference_id("fixture-source")?,
        identity: source_revision()?,
        rights: rights_record()?,
    })
}

fn reference_source_identity() -> Result<ReferenceSourceIdentity, PrimitiveBuildError> {
    Ok(ReferenceSourceIdentity {
        source_id: reference_id("reference-source")?,
        identity: source_revision()?,
    })
}

fn rights_record() -> Result<RightsRecord, PrimitiveBuildError> {
    Ok(RightsRecord {
        license_id: reference_id("license-id")?,
        review_reference_id: reference_id("rights-review")?,
        redistribution_status: RedistributionStatus::Approved,
        notice: Notice::NotRequired {
            review_reference_id: reference_id("notice-review")?,
        },
    })
}

fn artifact_identity() -> Result<ArtifactIdentity, PrimitiveBuildError> {
    Ok(ArtifactIdentity {
        artifact_ref: portable_ref("artifacts/model.bin")?,
        size_bytes: json_number(1)?,
        sha256: digest()?,
        metadata_access_class: AccessClass::RepositorySafe,
        rights: rights_record()?,
    })
}

fn component_identity() -> Result<ComponentIdentity, PrimitiveBuildError> {
    let artifacts: Vec<ArtifactIdentity> = vec![artifact_identity()?];
    Ok(ComponentIdentity {
        component_id: opaque_id("component")?,
        revision: immutable_revision()?,
        artifacts,
        artifact_content_set_sha256: digest()?,
        own_metadata_access_class: AccessClass::RepositorySafe,
        rights: rights_record()?,
    })
}

fn source_identity() -> Result<SourceIdentity, PrimitiveBuildError> {
    let artifacts: Vec<ArtifactIdentity> = vec![artifact_identity()?];
    Ok(SourceIdentity {
        source_id: reference_id("source")?,
        identity: source_revision()?,
        artifacts,
        artifact_content_set_sha256: digest()?,
        metadata_access_class: AccessClass::RepositorySafe,
        rights: rights_record()?,
    })
}

fn logical_model_identity() -> Result<LogicalModelIdentity, PrimitiveBuildError> {
    Ok(LogicalModelIdentity {
        component_id: opaque_id("logical-model")?,
        component_revision: immutable_revision()?,
        artifact_content_set_sha256: digest()?,
    })
}

fn selected_execution_artifact() -> Result<SelectedExecutionArtifact, PrimitiveBuildError> {
    Ok(SelectedExecutionArtifact {
        artifact_ref: portable_ref("artifacts/execution.bin")?,
        sha256: digest()?,
        size_bytes: json_number(1)?,
        execution_role: ExecutionRole::ModelPayload,
    })
}

fn sanitized_build_recipe_draft() -> Result<SanitizedBuildRecipeDraft, PrimitiveBuildError> {
    let input_artifact_content_set_sha256s: Vec<Sha256Digest> = vec![digest()?];
    let options: Vec<BuildRecipeOption> = vec![BuildRecipeOption::CompileMode {
        mode: CompileMode::Release,
    }];
    Ok(SanitizedBuildRecipeDraft {
        recipe_template_id: reference_id("recipe-template")?,
        recipe_template_revision: immutable_revision()?,
        input_artifact_content_set_sha256s,
        options,
    })
}

fn execution_artifact_identity_draft() -> Result<ExecutionArtifactIdentityDraft, PrimitiveBuildError>
{
    let selected_artifacts: Vec<SelectedExecutionArtifact> = vec![selected_execution_artifact()?];
    Ok(ExecutionArtifactIdentityDraft {
        owner: ExecutionArtifactOwner::Model,
        execution_format_id: safe_token("gguf")?,
        relevant_quantization_id: safe_token("q8")?,
        selected_artifacts,
    })
}

fn subject_identity_draft() -> Result<SubjectIdentityDraft, PrimitiveBuildError> {
    let sources: Vec<SourceIdentity> = vec![source_identity()?];
    Ok(SubjectIdentityDraft {
        subject_id: opaque_id("subject")?,
        logical_model: logical_model_identity()?,
        model: component_identity()?,
        runtime: component_identity()?,
        conversion: ConversionIdentity::NotUsed,
        execution_artifact: execution_artifact_identity_draft()?,
        sources,
        implementation_id: safe_token("implementation")?,
    })
}

fn component_acquisition_facts_draft() -> Result<ComponentAcquisitionFactsDraft, PrimitiveBuildError>
{
    Ok(ComponentAcquisitionFactsDraft {
        component_role: ComponentRole::Runtime,
        component_id: opaque_id("runtime")?,
        component_revision: immutable_revision()?,
        component_artifact_content_set_sha256: digest()?,
        acquisition: AcquisitionDraft::Prebuilt {
            source: source_identity()?,
            bundle_size: Observation::Observed(byte_count()?),
            acquired_artifact_content_set_sha256: Observation::Observed(digest()?),
        },
    })
}

fn sanitized_toolchain_identity() -> Result<SanitizedToolchainIdentity, PrimitiveBuildError> {
    Ok(SanitizedToolchainIdentity {
        tool_id: safe_token("rustc")?,
        version_id: safe_token("1.96.0")?,
        target_os: OperatingSystem::Linux,
        target_arch: Architecture::X86_64,
        revision_state: ToolchainRevision::PinnedSource {
            revision: immutable_revision()?,
        },
    })
}

fn redacted_environment() -> Result<RedactedEnvironment, PrimitiveBuildError> {
    let accelerator_inventory: Observation<AcceleratorInventory> =
        Observation::Observed(accelerator_inventory()?);
    let memory_pools: Vec<MemoryPoolRecord> = vec![memory_pool_record()?];
    Ok(RedactedEnvironment {
        os: OperatingSystem::Linux,
        arch: Architecture::X86_64,
        os_version_id: safe_token("linux")?,
        cpu_family_id: safe_token("x86-64")?,
        accelerator_inventory,
        memory_pools,
    })
}

fn accelerator_inventory() -> Result<AcceleratorInventory, PrimitiveBuildError> {
    let accelerators: Vec<AcceleratorRecord> = vec![accelerator_record()?];
    Ok(AcceleratorInventory { accelerators })
}

fn accelerator_record() -> Result<AcceleratorRecord, PrimitiveBuildError> {
    let driver_version_id: Observation<SafeToken> = Observation::Observed(safe_token("driver-1")?);
    let runtime_version_id: Observation<SafeToken> =
        Observation::Observed(safe_token("runtime-1")?);
    Ok(AcceleratorRecord {
        accelerator_id: opaque_id("accelerator")?,
        class: AcceleratorClass::DiscreteGpu,
        vendor_id: safe_token("vendor")?,
        family_id: safe_token("family")?,
        driver_version_id,
        runtime_version_id,
    })
}

fn memory_pool_record() -> Result<MemoryPoolRecord, PrimitiveBuildError> {
    let accelerator_ids: Vec<OpaqueId> = vec![opaque_id("accelerator")?];
    let installed: Observation<ByteCount> = Observation::Observed(byte_count()?);
    let usable: Observation<ByteCount> = Observation::Observed(byte_count()?);
    Ok(MemoryPoolRecord {
        pool_id: opaque_id("memory-pool")?,
        domain: MemoryDomain::DeviceLocal,
        accelerator_ids,
        installed,
        usable,
    })
}

fn sanitized_invocation_draft() -> Result<SanitizedInvocationDraft, PrimitiveBuildError> {
    let options: Vec<InvocationOption> = vec![InvocationOption::OperationMode {
        mode: OperationMode::Offline,
    }];
    Ok(SanitizedInvocationDraft {
        invocation_id: opaque_id("invocation")?,
        command_template_id: reference_id("command-template")?,
        command_template_revision: immutable_revision()?,
        runner_artifact_content_set_sha256: digest()?,
        subject_id: opaque_id("subject")?,
        logical_model: logical_model_identity()?,
        runtime_artifact_content_set_sha256: digest()?,
        conversion: InvocationConversion::NotUsed,
        execution_artifact: execution_artifact_identity_draft()?,
        target: InvocationTarget::Cpu {
            memory_pool_id: opaque_id("memory-pool")?,
        },
        fixture_identity: FixtureIdentity::None,
        options,
    })
}

fn invocation_record_draft() -> Result<InvocationRecordDraft, PrimitiveBuildError> {
    Ok(InvocationRecordDraft {
        invocation: sanitized_invocation_draft()?,
    })
}

fn scenario_evidence() -> Result<ScenarioEvidence, PrimitiveBuildError> {
    let execution_legs: Vec<ExecutionLeg> = vec![execution_leg()?];
    Ok(ScenarioEvidence {
        scenario: ScenarioKind::Infer,
        attempt_number: AttemptNumber::new(1)?,
        input: ScenarioInput::None,
        setup: ScenarioSetup::None,
        execution_legs,
    })
}

fn execution_leg() -> Result<ExecutionLeg, PrimitiveBuildError> {
    let outcome: Observation<ScenarioOutcome> = Observation::Observed(ScenarioOutcome::Completed);
    let comparison: Observation<ComparisonFacts> =
        Observation::NotAttempted(NotAttemptedReason::NotApplicable);
    Ok(ExecutionLeg {
        leg_kind: LegKind::Primary,
        invocation_id: opaque_id("invocation")?,
        outcome,
        measurements: scenario_measurements()?,
        comparison,
    })
}

fn artifact_target() -> Result<ArtifactTarget, PrimitiveBuildError> {
    Ok(ArtifactTarget {
        component_role: ArtifactTargetRole::Model,
        component_id: opaque_id("component")?,
        component_revision: immutable_revision()?,
        artifact_ref: portable_ref("artifacts/model.bin")?,
        artifact_sha256: digest()?,
    })
}

fn lifecycle_iteration_sample() -> Result<LifecycleIterationSample, PrimitiveBuildError> {
    let post_load_memory: Observation<PoolMemoryBytes> =
        Observation::Observed(pool_memory_bytes()?);
    let post_unload_memory: Observation<PoolMemoryBytes> =
        Observation::Observed(pool_memory_bytes()?);
    Ok(LifecycleIterationSample {
        iteration_number: json_number(1)?,
        post_load_memory,
        post_unload_memory,
    })
}

fn failure_observation() -> Result<FailureObservation, PrimitiveBuildError> {
    Ok(FailureObservation {
        category: FailureCategory::RuntimeError,
        runner_code: safe_token("runner-error")?,
    })
}

fn scenario_measurements() -> Result<ScenarioMeasurements, PrimitiveBuildError> {
    let cold_start_duration: Observation<Milliseconds> = Observation::Observed(milliseconds()?);
    let load_duration: Observation<Milliseconds> = Observation::Observed(milliseconds()?);
    let input_audio_duration: Observation<Milliseconds> = Observation::Observed(milliseconds()?);
    let inference_duration: Observation<Milliseconds> = Observation::Observed(milliseconds()?);
    let cancellation_latency: Observation<Milliseconds> =
        Observation::NotAttempted(NotAttemptedReason::NotApplicable);
    let unload_duration: Observation<Milliseconds> = Observation::Observed(milliseconds()?);
    let peak_memory: Observation<PoolMemoryBytes> = Observation::Observed(pool_memory_bytes()?);
    let steady_memory: Observation<PoolMemoryBytes> = Observation::Observed(pool_memory_bytes()?);
    let real_time_factor: Observation<RealTimeFactor> = Observation::Observed(real_time_factor()?);
    Ok(ScenarioMeasurements {
        cold_start_duration,
        load_duration,
        input_audio_duration,
        inference_duration,
        cancellation_latency,
        unload_duration,
        peak_memory,
        steady_memory,
        real_time_factor,
    })
}

fn milliseconds() -> Result<Milliseconds, PrimitiveBuildError> {
    Ok(Milliseconds {
        value: json_number(1)?,
        unit: MeasurementUnit::Milliseconds,
        method_id: reference_id("clock-method")?,
    })
}

fn byte_count() -> Result<ByteCount, PrimitiveBuildError> {
    Ok(ByteCount {
        value: json_number(1)?,
        unit: MeasurementUnit::Bytes,
        method_id: reference_id("byte-method")?,
    })
}

fn pool_memory_bytes() -> Result<PoolMemoryBytes, PrimitiveBuildError> {
    Ok(PoolMemoryBytes {
        pool_id: opaque_id("memory-pool")?,
        value: json_number(1)?,
        unit: MeasurementUnit::Bytes,
        method_id: reference_id("memory-method")?,
    })
}

fn real_time_factor() -> Result<RealTimeFactor, PrimitiveBuildError> {
    Ok(RealTimeFactor {
        numerator_runtime_ms: json_number(1)?,
        denominator_audio_ms: json_number(1)?,
        unit: MeasurementUnit::RuntimeMsPerAudioMs,
        method_id: reference_id("rtf-method")?,
    })
}

fn comparison_facts() -> Result<ComparisonFacts, PrimitiveBuildError> {
    Ok(ComparisonFacts {
        algorithm_id: safe_token("comparison")?,
        algorithm_revision: immutable_revision()?,
        normalization_policy_id: reference_id("normalization-policy")?,
        normalization_policy_revision: immutable_revision()?,
        unit_kind: UnitKind::UnicodeScalar,
        digest_encoding: DigestEncoding::CanonicalJsonStringArray,
        selected_artifact_content_set_sha256: digest()?,
        reference_content_sha256: digest()?,
        hypothesis_content_sha256: digest()?,
        digest_export_review_id: reference_id("digest-review")?,
        reference_unit_count: json_number(1)?,
        hypothesis_unit_count: json_number(1)?,
        insertion_count: json_number(0)?,
        deletion_count: json_number(0)?,
        substitution_count: json_number(0)?,
        exact_match: true,
    })
}

fn deep_source_build_run_draft() -> Result<RunDraft, PrimitiveBuildError> {
    let recipe_input_digests: Vec<Sha256Digest> = vec![digest()?];
    let recipe_options: Vec<BuildRecipeOption> = vec![BuildRecipeOption::Target {
        os: OperatingSystem::Linux,
        arch: Architecture::X86_64,
    }];
    let recipe: SanitizedBuildRecipeDraft = SanitizedBuildRecipeDraft {
        recipe_template_id: reference_id("recipe-template")?,
        recipe_template_revision: immutable_revision()?,
        input_artifact_content_set_sha256s: recipe_input_digests,
        options: recipe_options,
    };

    let toolchains: Vec<SanitizedToolchainIdentity> = vec![sanitized_toolchain_identity()?];
    let acquisition: AcquisitionDraft = AcquisitionDraft::SourceBuild {
        source: source_identity()?,
        recipe,
        toolchains,
        build_environment: BuildEnvironment::RedactedBuildHost {
            os: OperatingSystem::Linux,
            arch: Architecture::X86_64,
            os_version_id: safe_token("linux")?,
            cpu_family_id: safe_token("x86-64")?,
        },
        build_outcome: Observation::Observed(BuildOutcome::Completed),
        clean_build_duration: Observation::Observed(milliseconds()?),
        bundle_size: Observation::Observed(byte_count()?),
        acquired_artifact_content_set_sha256: Observation::Observed(digest()?),
    };
    let component_acquisition: ComponentAcquisitionFactsDraft = ComponentAcquisitionFactsDraft {
        component_role: ComponentRole::Runtime,
        component_id: opaque_id("runtime")?,
        component_revision: immutable_revision()?,
        component_artifact_content_set_sha256: digest()?,
        acquisition,
    };

    let subject_selected_artifacts: Vec<SelectedExecutionArtifact> =
        vec![selected_execution_artifact()?];
    let subject_execution_artifact: ExecutionArtifactIdentityDraft =
        ExecutionArtifactIdentityDraft {
            owner: ExecutionArtifactOwner::Model,
            execution_format_id: safe_token("gguf")?,
            relevant_quantization_id: safe_token("q8")?,
            selected_artifacts: subject_selected_artifacts,
        };
    let subject_sources: Vec<SourceIdentity> = vec![source_identity()?];
    let subject: SubjectIdentityDraft = SubjectIdentityDraft {
        subject_id: opaque_id("subject")?,
        logical_model: logical_model_identity()?,
        model: component_identity()?,
        runtime: component_identity()?,
        conversion: ConversionIdentity::NotUsed,
        execution_artifact: subject_execution_artifact,
        sources: subject_sources,
        implementation_id: safe_token("implementation")?,
    };

    let invocation_selected_artifacts: Vec<SelectedExecutionArtifact> =
        vec![selected_execution_artifact()?];
    let invocation_execution_artifact: ExecutionArtifactIdentityDraft =
        ExecutionArtifactIdentityDraft {
            owner: ExecutionArtifactOwner::Model,
            execution_format_id: safe_token("gguf")?,
            relevant_quantization_id: safe_token("q8")?,
            selected_artifacts: invocation_selected_artifacts,
        };
    let invocation_options: Vec<InvocationOption> = vec![InvocationOption::OperationMode {
        mode: OperationMode::Offline,
    }];
    let invocation: SanitizedInvocationDraft = SanitizedInvocationDraft {
        invocation_id: opaque_id("invocation")?,
        command_template_id: reference_id("command-template")?,
        command_template_revision: immutable_revision()?,
        runner_artifact_content_set_sha256: digest()?,
        subject_id: opaque_id("subject")?,
        logical_model: logical_model_identity()?,
        runtime_artifact_content_set_sha256: digest()?,
        conversion: InvocationConversion::NotUsed,
        execution_artifact: invocation_execution_artifact,
        target: InvocationTarget::Cpu {
            memory_pool_id: opaque_id("memory-pool")?,
        },
        fixture_identity: FixtureIdentity::Fixture {
            fixture_id: segment_id("fixture")?,
            fixture_version: segment_id("v1")?,
            content_sha256: digest()?,
            fixture_document_sha256: digest()?,
            expected_policy_sha256: digest()?,
        },
        options: invocation_options,
    };
    let invocation_record: InvocationRecordDraft = InvocationRecordDraft { invocation };

    let subjects: Vec<SubjectIdentityDraft> = vec![subject];
    let component_acquisitions: Vec<ComponentAcquisitionFactsDraft> = vec![component_acquisition];
    let invocations: Vec<InvocationRecordDraft> = vec![invocation_record];
    let scenarios: Vec<ScenarioEvidence> = vec![scenario_evidence()?];
    let evidence_artifacts: Vec<EvidenceArtifact> = vec![EvidenceArtifact::EventDigest {
        sha256: digest()?,
        size_bytes: json_number(1)?,
        storage_key: storage_key("run/event.json")?,
        access_class: AccessClass::RepositorySafe,
    }];
    Ok(RunDraft {
        run_id: segment_id("run")?,
        recorded_at_unix_ms: UnixMillis::new(1)?,
        runner: component_identity()?,
        subjects,
        component_acquisitions,
        environment: redacted_environment()?,
        invocations,
        scenarios,
        evidence_artifacts,
        access_class: AccessClass::RepositorySafe,
    })
}

fn witness_structural_sums() -> Result<(), PrimitiveBuildError> {
    witness_observation_variants()?;
    witness_source_revision_variants()?;
    witness_policy_expectation_variants()?;
    witness_reference_state_variants()?;
    witness_digest_encoding_variants();
    witness_notice_variants()?;
    witness_conversion_identity_variants()?;
    witness_acquisition_draft_variants()?;
    witness_build_recipe_option_variants()?;
    witness_toolchain_revision_variants()?;
    witness_build_environment_variants()?;
    witness_build_outcome_variants()?;
    witness_invocation_conversion_variants()?;
    witness_invocation_target_variants()?;
    witness_fixture_identity_variants()?;
    witness_invocation_option_variants()?;
    witness_scenario_input_variants()?;
    witness_scenario_setup_variants()?;
    witness_scenario_outcome_variants()?;
    witness_process_termination_variants()?;
    witness_evidence_artifact_variants()?;
    Ok(())
}

fn witness_observation_variants() -> Result<(), PrimitiveBuildError> {
    let values: [Observation<SafeToken>; 3] = [
        Observation::Observed(safe_token("observed")?),
        Observation::NotAttempted(NotAttemptedReason::NotRun),
        Observation::Unavailable(UnavailableReason::SetupFailed),
    ];
    for value in values {
        match value {
            Observation::Observed(observed) => {
                let _: SafeToken = observed;
            }
            Observation::NotAttempted(reason) => {
                let _: NotAttemptedReason = reason;
            }
            Observation::Unavailable(reason) => {
                let _: UnavailableReason = reason;
            }
        }
    }
    Ok(())
}

fn witness_source_revision_variants() -> Result<(), PrimitiveBuildError> {
    let values: [SourceRevision; 2] = [
        SourceRevision::ImmutableRevision {
            revision: immutable_revision()?,
        },
        SourceRevision::ContentDigest { sha256: digest()? },
    ];
    for value in values {
        match value {
            SourceRevision::ImmutableRevision { revision } => {
                let _: ImmutableRevision = revision;
            }
            SourceRevision::ContentDigest { sha256 } => {
                let _: Sha256Digest = sha256;
            }
        }
    }
    Ok(())
}

fn witness_policy_expectation_variants() -> Result<(), PrimitiveBuildError> {
    let values: [PolicyExpectation; 2] = [
        PolicyExpectation::ReferenceComparison {
            assertion_kind: AssertionKind::RecognizeSpeech,
            reference_state: ReferenceState::Available {
                reference_content_sha256: digest()?,
                source: reference_source_identity()?,
                rights: rights_record()?,
                privacy_class: PrivacyClass::PublicNonSensitive,
                access_class: AccessClass::RepositorySafe,
            },
            normalization_policy_id: reference_id("normalization-policy")?,
            normalization_policy_revision: immutable_revision()?,
            unit_kind: UnitKind::UnicodeScalar,
            digest_encoding: DigestEncoding::CanonicalJsonStringArray,
        },
        PolicyExpectation::Structural {
            assertion_kind: AssertionKind::RecognizeSilence,
        },
    ];
    for value in values {
        match value {
            PolicyExpectation::ReferenceComparison {
                assertion_kind,
                reference_state,
                normalization_policy_id,
                normalization_policy_revision,
                unit_kind,
                digest_encoding,
            } => {
                let _: (
                    AssertionKind,
                    ReferenceState,
                    SafeReferenceId,
                    ImmutableRevision,
                    UnitKind,
                    DigestEncoding,
                ) = (
                    assertion_kind,
                    reference_state,
                    normalization_policy_id,
                    normalization_policy_revision,
                    unit_kind,
                    digest_encoding,
                );
            }
            PolicyExpectation::Structural { assertion_kind } => {
                let _: AssertionKind = assertion_kind;
            }
        }
    }
    Ok(())
}

fn witness_reference_state_variants() -> Result<(), PrimitiveBuildError> {
    let values: [ReferenceState; 2] = [
        ReferenceState::Available {
            reference_content_sha256: digest()?,
            source: reference_source_identity()?,
            rights: rights_record()?,
            privacy_class: PrivacyClass::PublicNonSensitive,
            access_class: AccessClass::RepositorySafe,
        },
        ReferenceState::Withheld {
            controlled_reference_id: reference_id("controlled-reference")?,
            reference_content_sha256: digest()?,
            source: reference_source_identity()?,
            rights: rights_record()?,
            privacy_class: PrivacyClass::ConsentedRestricted,
            access_class: AccessClass::Controlled,
        },
    ];
    for value in values {
        match value {
            ReferenceState::Available {
                reference_content_sha256,
                source,
                rights,
                privacy_class,
                access_class,
            } => {
                let _: (
                    Sha256Digest,
                    ReferenceSourceIdentity,
                    RightsRecord,
                    PrivacyClass,
                    AccessClass,
                ) = (
                    reference_content_sha256,
                    source,
                    rights,
                    privacy_class,
                    access_class,
                );
            }
            ReferenceState::Withheld {
                controlled_reference_id,
                reference_content_sha256,
                source,
                rights,
                privacy_class,
                access_class,
            } => {
                let _: (
                    SafeReferenceId,
                    Sha256Digest,
                    ReferenceSourceIdentity,
                    RightsRecord,
                    PrivacyClass,
                    AccessClass,
                ) = (
                    controlled_reference_id,
                    reference_content_sha256,
                    source,
                    rights,
                    privacy_class,
                    access_class,
                );
            }
        }
    }
    Ok(())
}

fn witness_digest_encoding_variants() {
    let values: [DigestEncoding; 1] = [DigestEncoding::CanonicalJsonStringArray];
    for value in values {
        match value {
            DigestEncoding::CanonicalJsonStringArray => {}
        }
    }
}

fn witness_notice_variants() -> Result<(), PrimitiveBuildError> {
    let values: [Notice; 3] = [
        Notice::NotRequired {
            review_reference_id: reference_id("notice-not-required")?,
        },
        Notice::Pending {
            review_reference_id: reference_id("notice-pending")?,
        },
        Notice::Present {
            review_reference_id: reference_id("notice-present")?,
            notice_sha256: digest()?,
        },
    ];
    for value in values {
        match value {
            Notice::NotRequired {
                review_reference_id,
            }
            | Notice::Pending {
                review_reference_id,
            } => {
                let _: SafeReferenceId = review_reference_id;
            }
            Notice::Present {
                review_reference_id,
                notice_sha256,
            } => {
                let _: (SafeReferenceId, Sha256Digest) = (review_reference_id, notice_sha256);
            }
        }
    }
    Ok(())
}

fn witness_conversion_identity_variants() -> Result<(), PrimitiveBuildError> {
    let values: [ConversionIdentity; 2] = [
        ConversionIdentity::NotUsed,
        ConversionIdentity::Used {
            component: component_identity()?,
        },
    ];
    for value in values {
        match value {
            ConversionIdentity::NotUsed => {}
            ConversionIdentity::Used { component } => {
                let _: ComponentIdentity = component;
            }
        }
    }
    Ok(())
}

fn witness_acquisition_draft_variants() -> Result<(), PrimitiveBuildError> {
    let source_build_toolchains: Vec<SanitizedToolchainIdentity> =
        vec![sanitized_toolchain_identity()?];
    let generated_toolchains: Vec<SanitizedToolchainIdentity> =
        vec![sanitized_toolchain_identity()?];
    let values: [AcquisitionDraft; 3] = [
        AcquisitionDraft::SourceBuild {
            source: source_identity()?,
            recipe: sanitized_build_recipe_draft()?,
            toolchains: source_build_toolchains,
            build_environment: BuildEnvironment::SameAsRun,
            build_outcome: Observation::Observed(BuildOutcome::Completed),
            clean_build_duration: Observation::Observed(milliseconds()?),
            bundle_size: Observation::Observed(byte_count()?),
            acquired_artifact_content_set_sha256: Observation::Observed(digest()?),
        },
        AcquisitionDraft::Prebuilt {
            source: source_identity()?,
            bundle_size: Observation::Observed(byte_count()?),
            acquired_artifact_content_set_sha256: Observation::Observed(digest()?),
        },
        AcquisitionDraft::GeneratedConversion {
            source: source_identity()?,
            recipe: sanitized_build_recipe_draft()?,
            toolchains: generated_toolchains,
            build_environment: BuildEnvironment::SameAsRun,
            build_outcome: Observation::Observed(BuildOutcome::Completed),
            clean_build_duration: Observation::Observed(milliseconds()?),
            bundle_size: Observation::Observed(byte_count()?),
            acquired_artifact_content_set_sha256: Observation::Observed(digest()?),
        },
    ];
    for value in values {
        match value {
            AcquisitionDraft::SourceBuild {
                source,
                recipe,
                toolchains,
                build_environment,
                build_outcome,
                clean_build_duration,
                bundle_size,
                acquired_artifact_content_set_sha256,
            }
            | AcquisitionDraft::GeneratedConversion {
                source,
                recipe,
                toolchains,
                build_environment,
                build_outcome,
                clean_build_duration,
                bundle_size,
                acquired_artifact_content_set_sha256,
            } => {
                let _: (
                    SourceIdentity,
                    SanitizedBuildRecipeDraft,
                    Vec<SanitizedToolchainIdentity>,
                    BuildEnvironment,
                    Observation<BuildOutcome>,
                    Observation<Milliseconds>,
                    Observation<ByteCount>,
                    Observation<Sha256Digest>,
                ) = (
                    source,
                    recipe,
                    toolchains,
                    build_environment,
                    build_outcome,
                    clean_build_duration,
                    bundle_size,
                    acquired_artifact_content_set_sha256,
                );
            }
            AcquisitionDraft::Prebuilt {
                source,
                bundle_size,
                acquired_artifact_content_set_sha256,
            } => {
                let _: (
                    SourceIdentity,
                    Observation<ByteCount>,
                    Observation<Sha256Digest>,
                ) = (source, bundle_size, acquired_artifact_content_set_sha256);
            }
        }
    }
    Ok(())
}

fn witness_build_recipe_option_variants() -> Result<(), PrimitiveBuildError> {
    let values: [BuildRecipeOption; 4] = [
        BuildRecipeOption::Feature {
            feature_id: safe_token("feature")?,
            enabled: true,
        },
        BuildRecipeOption::Target {
            os: OperatingSystem::Linux,
            arch: Architecture::X86_64,
        },
        BuildRecipeOption::Profile {
            profile_id: safe_token("profile")?,
        },
        BuildRecipeOption::CompileMode {
            mode: CompileMode::Release,
        },
    ];
    for value in values {
        match value {
            BuildRecipeOption::Feature {
                feature_id,
                enabled,
            } => {
                let _: (SafeToken, bool) = (feature_id, enabled);
            }
            BuildRecipeOption::Target { os, arch } => {
                let _: (OperatingSystem, Architecture) = (os, arch);
            }
            BuildRecipeOption::Profile { profile_id } => {
                let _: SafeToken = profile_id;
            }
            BuildRecipeOption::CompileMode { mode } => {
                let _: CompileMode = mode;
            }
        }
    }
    Ok(())
}

fn witness_toolchain_revision_variants() -> Result<(), PrimitiveBuildError> {
    let values: [ToolchainRevision; 2] = [
        ToolchainRevision::PinnedSource {
            revision: immutable_revision()?,
        },
        ToolchainRevision::ReleaseOnly {
            review_reference_id: reference_id("toolchain-review")?,
        },
    ];
    for value in values {
        match value {
            ToolchainRevision::PinnedSource { revision } => {
                let _: ImmutableRevision = revision;
            }
            ToolchainRevision::ReleaseOnly {
                review_reference_id,
            } => {
                let _: SafeReferenceId = review_reference_id;
            }
        }
    }
    Ok(())
}

fn witness_build_environment_variants() -> Result<(), PrimitiveBuildError> {
    let values: [BuildEnvironment; 2] = [
        BuildEnvironment::SameAsRun,
        BuildEnvironment::RedactedBuildHost {
            os: OperatingSystem::Linux,
            arch: Architecture::X86_64,
            os_version_id: safe_token("linux")?,
            cpu_family_id: safe_token("x86-64")?,
        },
    ];
    for value in values {
        match value {
            BuildEnvironment::SameAsRun => {}
            BuildEnvironment::RedactedBuildHost {
                os,
                arch,
                os_version_id,
                cpu_family_id,
            } => {
                let _: (OperatingSystem, Architecture, SafeToken, SafeToken) =
                    (os, arch, os_version_id, cpu_family_id);
            }
        }
    }
    Ok(())
}

fn witness_build_outcome_variants() -> Result<(), PrimitiveBuildError> {
    let values: [BuildOutcome; 2] = [
        BuildOutcome::Completed,
        BuildOutcome::Failed {
            failure: failure_observation()?,
        },
    ];
    for value in values {
        match value {
            BuildOutcome::Completed => {}
            BuildOutcome::Failed { failure } => {
                let _: FailureObservation = failure;
            }
        }
    }
    Ok(())
}

fn witness_invocation_conversion_variants() -> Result<(), PrimitiveBuildError> {
    let values: [InvocationConversion; 2] = [
        InvocationConversion::NotUsed,
        InvocationConversion::Used {
            artifact_content_set_sha256: digest()?,
        },
    ];
    for value in values {
        match value {
            InvocationConversion::NotUsed => {}
            InvocationConversion::Used {
                artifact_content_set_sha256,
            } => {
                let _: Sha256Digest = artifact_content_set_sha256;
            }
        }
    }
    Ok(())
}

fn witness_invocation_target_variants() -> Result<(), PrimitiveBuildError> {
    let values: [InvocationTarget; 2] = [
        InvocationTarget::Cpu {
            memory_pool_id: opaque_id("cpu-pool")?,
        },
        InvocationTarget::Accelerator {
            accelerator_id: opaque_id("accelerator")?,
            provider_id: safe_token("provider")?,
            memory_pool_id: opaque_id("accelerator-pool")?,
        },
    ];
    for value in values {
        match value {
            InvocationTarget::Cpu { memory_pool_id } => {
                let _: OpaqueId = memory_pool_id;
            }
            InvocationTarget::Accelerator {
                accelerator_id,
                provider_id,
                memory_pool_id,
            } => {
                let _: (OpaqueId, SafeToken, OpaqueId) =
                    (accelerator_id, provider_id, memory_pool_id);
            }
        }
    }
    Ok(())
}

fn witness_fixture_identity_variants() -> Result<(), PrimitiveBuildError> {
    let values: [FixtureIdentity; 2] = [
        FixtureIdentity::None,
        FixtureIdentity::Fixture {
            fixture_id: segment_id("fixture")?,
            fixture_version: segment_id("v1")?,
            content_sha256: digest()?,
            fixture_document_sha256: digest()?,
            expected_policy_sha256: digest()?,
        },
    ];
    for value in values {
        match value {
            FixtureIdentity::None => {}
            FixtureIdentity::Fixture {
                fixture_id,
                fixture_version,
                content_sha256,
                fixture_document_sha256,
                expected_policy_sha256,
            } => {
                let _: (
                    PortablePathSegmentId,
                    PortablePathSegmentId,
                    Sha256Digest,
                    Sha256Digest,
                    Sha256Digest,
                ) = (
                    fixture_id,
                    fixture_version,
                    content_sha256,
                    fixture_document_sha256,
                    expected_policy_sha256,
                );
            }
        }
    }
    Ok(())
}

fn witness_invocation_option_variants() -> Result<(), PrimitiveBuildError> {
    let values: [InvocationOption; 3] = [
        InvocationOption::ThreadCount {
            value: json_number(1)?,
        },
        InvocationOption::Feature {
            feature_id: safe_token("feature")?,
            enabled: true,
        },
        InvocationOption::OperationMode {
            mode: OperationMode::Offline,
        },
    ];
    for value in values {
        match value {
            InvocationOption::ThreadCount { value } => {
                let _: JsonSafeU64 = value;
            }
            InvocationOption::Feature {
                feature_id,
                enabled,
            } => {
                let _: (SafeToken, bool) = (feature_id, enabled);
            }
            InvocationOption::OperationMode { mode } => {
                let _: OperationMode = mode;
            }
        }
    }
    Ok(())
}

fn witness_scenario_input_variants() -> Result<(), PrimitiveBuildError> {
    let values: [ScenarioInput; 2] = [
        ScenarioInput::None,
        ScenarioInput::Fixture {
            fixture_id: segment_id("fixture")?,
            fixture_version: segment_id("v1")?,
            content_sha256: digest()?,
            fixture_document_sha256: digest()?,
            expected_policy_sha256: digest()?,
        },
    ];
    for value in values {
        match value {
            ScenarioInput::None => {}
            ScenarioInput::Fixture {
                fixture_id,
                fixture_version,
                content_sha256,
                fixture_document_sha256,
                expected_policy_sha256,
            } => {
                let _: (
                    PortablePathSegmentId,
                    PortablePathSegmentId,
                    Sha256Digest,
                    Sha256Digest,
                    Sha256Digest,
                ) = (
                    fixture_id,
                    fixture_version,
                    content_sha256,
                    fixture_document_sha256,
                    expected_policy_sha256,
                );
            }
        }
    }
    Ok(())
}

fn witness_scenario_setup_variants() -> Result<(), PrimitiveBuildError> {
    let iteration_samples: Vec<LifecycleIterationSample> = vec![lifecycle_iteration_sample()?];
    let values: [ScenarioSetup; 5] = [
        ScenarioSetup::None,
        ScenarioSetup::OomInjection {
            method_id: reference_id("oom-method")?,
            method_revision: immutable_revision()?,
            budget: pool_memory_bytes()?,
        },
        ScenarioSetup::CorruptArtifact {
            target: artifact_target()?,
            mutation_method_id: reference_id("mutation-method")?,
            mutation_method_revision: immutable_revision()?,
            corrupted_artifact_sha256: digest()?,
        },
        ScenarioSetup::CrashTrigger {
            trigger_method_id: reference_id("crash-method")?,
            trigger_method_revision: immutable_revision()?,
        },
        ScenarioSetup::RepeatedLifecycle {
            method_id: reference_id("lifecycle-method")?,
            method_revision: immutable_revision()?,
            iteration_count: json_number(1)?,
            iteration_samples,
        },
    ];
    for value in values {
        match value {
            ScenarioSetup::None => {}
            ScenarioSetup::OomInjection {
                method_id,
                method_revision,
                budget,
            } => {
                let _: (SafeReferenceId, ImmutableRevision, PoolMemoryBytes) =
                    (method_id, method_revision, budget);
            }
            ScenarioSetup::CorruptArtifact {
                target,
                mutation_method_id,
                mutation_method_revision,
                corrupted_artifact_sha256,
            } => {
                let _: (
                    ArtifactTarget,
                    SafeReferenceId,
                    ImmutableRevision,
                    Sha256Digest,
                ) = (
                    target,
                    mutation_method_id,
                    mutation_method_revision,
                    corrupted_artifact_sha256,
                );
            }
            ScenarioSetup::CrashTrigger {
                trigger_method_id,
                trigger_method_revision,
            } => {
                let _: (SafeReferenceId, ImmutableRevision) =
                    (trigger_method_id, trigger_method_revision);
            }
            ScenarioSetup::RepeatedLifecycle {
                method_id,
                method_revision,
                iteration_count,
                iteration_samples,
            } => {
                let _: (
                    SafeReferenceId,
                    ImmutableRevision,
                    JsonSafeU64,
                    Vec<LifecycleIterationSample>,
                ) = (
                    method_id,
                    method_revision,
                    iteration_count,
                    iteration_samples,
                );
            }
        }
    }
    Ok(())
}

fn witness_scenario_outcome_variants() -> Result<(), PrimitiveBuildError> {
    let values: [ScenarioOutcome; 4] = [
        ScenarioOutcome::Completed,
        ScenarioOutcome::Cancelled,
        ScenarioOutcome::Failed {
            failure: failure_observation()?,
        },
        ScenarioOutcome::Terminated {
            failure: failure_observation()?,
            termination: ProcessTermination::ExitCode {
                code: ExitCode::new(1)?,
            },
        },
    ];
    for value in values {
        match value {
            ScenarioOutcome::Completed | ScenarioOutcome::Cancelled => {}
            ScenarioOutcome::Failed { failure } => {
                let _: FailureObservation = failure;
            }
            ScenarioOutcome::Terminated {
                failure,
                termination,
            } => {
                let _: (FailureObservation, ProcessTermination) = (failure, termination);
            }
        }
    }
    Ok(())
}

fn witness_process_termination_variants() -> Result<(), PrimitiveBuildError> {
    let values: [ProcessTermination; 3] = [
        ProcessTermination::ExitCode {
            code: ExitCode::new(1)?,
        },
        ProcessTermination::Signal {
            number: SignalNumber::new(9)?,
        },
        ProcessTermination::TerminatedWithoutCode,
    ];
    for value in values {
        match value {
            ProcessTermination::ExitCode { code } => {
                let _: ExitCode = code;
            }
            ProcessTermination::Signal { number } => {
                let _: SignalNumber = number;
            }
            ProcessTermination::TerminatedWithoutCode => {}
        }
    }
    Ok(())
}

fn witness_evidence_artifact_variants() -> Result<(), PrimitiveBuildError> {
    let values: [EvidenceArtifact; 5] = [
        EvidenceArtifact::NormalizedOutputDigest {
            scenario: ScenarioKind::Infer,
            attempt_number: AttemptNumber::new(1)?,
            leg_kind: LegKind::Primary,
            invocation_id: opaque_id("invocation")?,
            fixture_id: segment_id("fixture")?,
            fixture_version: segment_id("v1")?,
            fixture_content_sha256: digest()?,
            fixture_document_sha256: digest()?,
            policy_document_sha256: digest()?,
            normalization_policy_id: reference_id("normalization-policy")?,
            normalization_policy_revision: immutable_revision()?,
            unit_kind: UnitKind::UnicodeScalar,
            digest_encoding: DigestEncoding::CanonicalJsonStringArray,
            normalized_content_sha256: digest()?,
            digest_review_id: reference_id("digest-review")?,
            artifact_sha256: digest()?,
            size_bytes: json_number(1)?,
            storage_key: storage_key("run/normalized.json")?,
            access_class: AccessClass::RepositorySafe,
        },
        EvidenceArtifact::EventDigest {
            sha256: digest()?,
            size_bytes: json_number(1)?,
            storage_key: storage_key("run/event.json")?,
            access_class: AccessClass::RepositorySafe,
        },
        EvidenceArtifact::MeasurementDigest {
            sha256: digest()?,
            size_bytes: json_number(1)?,
            storage_key: storage_key("run/measurement.json")?,
            access_class: AccessClass::RepositorySafe,
        },
        EvidenceArtifact::BuildManifestDigest {
            sha256: digest()?,
            size_bytes: json_number(1)?,
            storage_key: storage_key("run/build.json")?,
            access_class: AccessClass::RepositorySafe,
        },
        EvidenceArtifact::NoticeDigest {
            sha256: digest()?,
            size_bytes: json_number(1)?,
            storage_key: storage_key("run/notice.json")?,
            access_class: AccessClass::RepositorySafe,
        },
    ];
    for value in values {
        match value {
            EvidenceArtifact::NormalizedOutputDigest {
                scenario,
                attempt_number,
                leg_kind,
                invocation_id,
                fixture_id,
                fixture_version,
                fixture_content_sha256,
                fixture_document_sha256,
                policy_document_sha256,
                normalization_policy_id,
                normalization_policy_revision,
                unit_kind,
                digest_encoding,
                normalized_content_sha256,
                digest_review_id,
                artifact_sha256,
                size_bytes,
                storage_key,
                access_class,
            } => {
                let _: (
                    ScenarioKind,
                    AttemptNumber,
                    LegKind,
                    OpaqueId,
                    PortablePathSegmentId,
                    PortablePathSegmentId,
                    Sha256Digest,
                    Sha256Digest,
                    Sha256Digest,
                    SafeReferenceId,
                    ImmutableRevision,
                    UnitKind,
                    DigestEncoding,
                    Sha256Digest,
                    SafeReferenceId,
                    Sha256Digest,
                    JsonSafeU64,
                    EvidenceArtifactStorageKey,
                    AccessClass,
                ) = (
                    scenario,
                    attempt_number,
                    leg_kind,
                    invocation_id,
                    fixture_id,
                    fixture_version,
                    fixture_content_sha256,
                    fixture_document_sha256,
                    policy_document_sha256,
                    normalization_policy_id,
                    normalization_policy_revision,
                    unit_kind,
                    digest_encoding,
                    normalized_content_sha256,
                    digest_review_id,
                    artifact_sha256,
                    size_bytes,
                    storage_key,
                    access_class,
                );
            }
            EvidenceArtifact::EventDigest {
                sha256,
                size_bytes,
                storage_key,
                access_class,
            }
            | EvidenceArtifact::MeasurementDigest {
                sha256,
                size_bytes,
                storage_key,
                access_class,
            }
            | EvidenceArtifact::BuildManifestDigest {
                sha256,
                size_bytes,
                storage_key,
                access_class,
            }
            | EvidenceArtifact::NoticeDigest {
                sha256,
                size_bytes,
                storage_key,
                access_class,
            } => {
                let _: (
                    Sha256Digest,
                    JsonSafeU64,
                    EvidenceArtifactStorageKey,
                    AccessClass,
                ) = (sha256, size_bytes, storage_key, access_class);
            }
        }
    }
    Ok(())
}

fn source_revision() -> Result<SourceRevision, PrimitiveBuildError> {
    Ok(SourceRevision::ImmutableRevision {
        revision: immutable_revision()?,
    })
}

fn json_number(value: u64) -> Result<JsonSafeU64, PrimitiveBuildError> {
    JsonSafeU64::new(value)
}

fn digest() -> Result<Sha256Digest, PrimitiveBuildError> {
    Sha256Digest::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
}

fn immutable_revision() -> Result<ImmutableRevision, PrimitiveBuildError> {
    ImmutableRevision::parse("0123456789abcdef0123456789abcdef01234567")
}

fn safe_token(value: &str) -> Result<SafeToken, PrimitiveBuildError> {
    SafeToken::parse(value)
}

fn opaque_id(value: &str) -> Result<OpaqueId, PrimitiveBuildError> {
    OpaqueId::parse(value)
}

fn reference_id(value: &str) -> Result<SafeReferenceId, PrimitiveBuildError> {
    SafeReferenceId::parse(value)
}

fn segment_id(value: &str) -> Result<PortablePathSegmentId, PrimitiveBuildError> {
    PortablePathSegmentId::parse(value)
}

fn portable_ref(value: &str) -> Result<PortableRelativeRef, PrimitiveBuildError> {
    PortableRelativeRef::parse(value)
}

fn storage_key(value: &str) -> Result<EvidenceArtifactStorageKey, PrimitiveBuildError> {
    EvidenceArtifactStorageKey::parse(value)
}

fn language_tag() -> Result<LanguageTag, PrimitiveBuildError> {
    LanguageTag::parse("en")
}

fn validated_document_names(
    _: &FixtureDocument,
    _: &ExpectedPolicyDocument,
    _: &RunDocument,
    _: &IndexEntryDocument,
) {
}

fn validated_derived_names(
    _: &SanitizedBuildRecipe,
    _: &ExecutionArtifactIdentity,
    _: &SubjectIdentity,
    _: &Acquisition,
    _: &ComponentAcquisitionFacts,
    _: &SanitizedInvocation,
    _: &InvocationRecord,
) {
}

fn consume_path(_: ValidatedPortablePath) {}

fn consume_segment(_: ValidatedPortablePathSegment) {}

fn identity_traits<T>(value: &T)
where
    T: Eq + PartialEq + Ord + PartialOrd + Hash,
{
    let _ = value;
}

fn storage_key_with_lengths(segments: usize, total_bytes: usize) -> String {
    let separator_bytes = segments - 1;
    let spelling_bytes = total_bytes - separator_bytes;
    let base = spelling_bytes / segments;
    let longer = spelling_bytes % segments;
    (0..segments)
        .map(|index| "a".repeat(base + usize::from(index < longer)))
        .collect::<Vec<_>>()
        .join("/")
}

fn portable_error_surface(error: &PortablePathError) {
    let _: PortablePathErrorKind = error.kind();
    let _: String = error.to_string();
    let _: String = format!("{error:?}");
    let _: Option<&(dyn Error + 'static)> = Error::source(error);
}

fn primitive_error_surface(error: PrimitiveBuildError) {
    let _: String = error.to_string();
    let _: String = format!("{error:?}");
    let _: Option<&(dyn Error + 'static)> = Error::source(&error);
}

fn evidence_error_surface(error: &EvidenceError) {
    let _: &'static str = error.code();
    let _: &'static str = error.summary();
    let _: &str = error.pointer();
    let _: String = error.to_string();
    let _: String = format!("{error:?}");
    let _: Option<&(dyn Error + 'static)> = Error::source(error);
}
