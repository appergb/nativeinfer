use super::model::{CollectionId, EnumId, RecordId, SumId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct SumVariantFields {
    pub(super) kind: &'static str,
    pub(super) fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CollectionOrder {
    Ascii,
    ArtifactRef,
    SourceIdentity,
    SubjectId,
    ComponentAcquisition,
    BuildRecipeOption,
    Toolchain,
    AcceleratorId,
    PoolId,
    InvocationOption,
    InvocationId,
    Scenario,
    EvidenceStorageKey,
    Preserve,
}

pub(super) fn record_field_names(kind: RecordId) -> &'static [&'static str] {
    match kind {
        RecordId::FixtureDocument => &[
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
        RecordId::ExpectedPolicyDocument => &[
            "schema_version",
            "document_kind",
            "fixture_id",
            "fixture_version",
            "fixture_content_sha256",
            "expectation",
            "access_class",
        ],
        RecordId::RunDocument => &[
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
        RecordId::IndexEntryDocument => &[
            "schema_version",
            "document_kind",
            "run_id",
            "run_document_sha256",
            "run_storage_ref",
            "recorded_at_unix_ms",
            "access_class",
        ],
        RecordId::InputIdentity => &[
            "content_sha256",
            "size_bytes",
            "media_class",
            "duration_bucket",
            "language_tags",
        ],
        RecordId::FixtureSource => &["source_id", "identity", "rights"],
        RecordId::ReferenceSourceIdentity => &["source_id", "identity"],
        RecordId::RightsRecord => &[
            "license_id",
            "review_reference_id",
            "redistribution_status",
            "notice",
        ],
        RecordId::ArtifactIdentity => &[
            "artifact_ref",
            "size_bytes",
            "sha256",
            "metadata_access_class",
            "rights",
        ],
        RecordId::ComponentIdentity => &[
            "component_id",
            "revision",
            "artifacts",
            "artifact_content_set_sha256",
            "own_metadata_access_class",
            "rights",
        ],
        RecordId::SourceIdentity => &[
            "source_id",
            "identity",
            "artifacts",
            "artifact_content_set_sha256",
            "metadata_access_class",
            "rights",
        ],
        RecordId::LogicalModelIdentity => &[
            "component_id",
            "component_revision",
            "artifact_content_set_sha256",
        ],
        RecordId::ExecutionArtifactIdentity => &[
            "owner",
            "execution_format_id",
            "relevant_quantization_id",
            "selected_artifacts",
            "selected_artifact_content_set_sha256",
        ],
        RecordId::SelectedExecutionArtifact => {
            &["artifact_ref", "sha256", "size_bytes", "execution_role"]
        }
        RecordId::SubjectIdentity => &[
            "subject_id",
            "logical_model",
            "model",
            "runtime",
            "conversion",
            "execution_artifact",
            "sources",
            "implementation_id",
        ],
        RecordId::ComponentAcquisitionFacts => &[
            "component_role",
            "component_id",
            "component_revision",
            "component_artifact_content_set_sha256",
            "acquisition",
        ],
        RecordId::SanitizedBuildRecipe => &[
            "recipe_template_id",
            "recipe_template_revision",
            "input_artifact_content_set_sha256s",
            "options",
            "canonical_recipe_sha256",
        ],
        RecordId::SanitizedToolchainIdentity => &[
            "tool_id",
            "version_id",
            "target_os",
            "target_arch",
            "revision_state",
        ],
        RecordId::RedactedEnvironment => &[
            "os",
            "arch",
            "os_version_id",
            "cpu_family_id",
            "accelerator_inventory",
            "memory_pools",
        ],
        RecordId::AcceleratorInventory => &["accelerators"],
        RecordId::AcceleratorRecord => &[
            "accelerator_id",
            "class",
            "vendor_id",
            "family_id",
            "driver_version_id",
            "runtime_version_id",
        ],
        RecordId::MemoryPoolRecord => &[
            "pool_id",
            "domain",
            "accelerator_ids",
            "installed",
            "usable",
        ],
        RecordId::SanitizedInvocation => &[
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
        RecordId::InvocationRecord => &["invocation", "sanitized_invocation_sha256"],
        RecordId::ScenarioEvidence => &[
            "scenario",
            "attempt_number",
            "input",
            "setup",
            "execution_legs",
        ],
        RecordId::ExecutionLeg => &[
            "leg_kind",
            "invocation_id",
            "outcome",
            "measurements",
            "comparison",
        ],
        RecordId::ArtifactTarget => &[
            "component_role",
            "component_id",
            "component_revision",
            "artifact_ref",
            "artifact_sha256",
        ],
        RecordId::FailureObservation => &["category", "runner_code"],
        RecordId::ScenarioMeasurements => &[
            "cold_start_duration",
            "load_duration",
            "input_audio_duration",
            "inference_duration",
            "cancellation_latency",
            "unload_duration",
            "peak_memory",
            "steady_memory",
            "real_time_factor",
        ],
        RecordId::Milliseconds => &["value", "unit", "method_id"],
        RecordId::ByteCount => &["value", "unit", "method_id"],
        RecordId::PoolMemoryBytes => &["pool_id", "value", "unit", "method_id"],
        RecordId::RealTimeFactor => &[
            "numerator_runtime_ms",
            "denominator_audio_ms",
            "unit",
            "method_id",
        ],
        RecordId::ComparisonFacts => &[
            "algorithm_id",
            "algorithm_revision",
            "normalization_policy_id",
            "normalization_policy_revision",
            "unit_kind",
            "digest_encoding",
            "selected_artifact_content_set_sha256",
            "reference_content_sha256",
            "hypothesis_content_sha256",
            "digest_export_review_id",
            "reference_unit_count",
            "hypothesis_unit_count",
            "insertion_count",
            "deletion_count",
            "substitution_count",
            "exact_match",
        ],
        RecordId::LifecycleIterationSample => {
            &["iteration_number", "post_load_memory", "post_unload_memory"]
        }
    }
}

pub(super) fn sum_variant_fields(kind: SumId) -> &'static [SumVariantFields] {
    match kind {
        SumId::SourceRevision => &[
            SumVariantFields {
                kind: "immutable_revision",
                fields: &["revision"],
            },
            SumVariantFields {
                kind: "content_digest",
                fields: &["sha256"],
            },
        ],
        SumId::PolicyExpectation => &[
            SumVariantFields {
                kind: "reference_comparison",
                fields: &[
                    "assertion_kind",
                    "reference_state",
                    "normalization_policy_id",
                    "normalization_policy_revision",
                    "unit_kind",
                    "digest_encoding",
                ],
            },
            SumVariantFields {
                kind: "structural",
                fields: &["assertion_kind"],
            },
        ],
        SumId::ReferenceState => &[
            SumVariantFields {
                kind: "available",
                fields: &[
                    "reference_content_sha256",
                    "source",
                    "rights",
                    "privacy_class",
                    "access_class",
                ],
            },
            SumVariantFields {
                kind: "withheld",
                fields: &[
                    "controlled_reference_id",
                    "reference_content_sha256",
                    "source",
                    "rights",
                    "privacy_class",
                    "access_class",
                ],
            },
        ],
        SumId::DigestEncoding => &[SumVariantFields {
            kind: "canonical_json_string_array",
            fields: &["encoding_version"],
        }],
        SumId::Notice => &[
            SumVariantFields {
                kind: "not_required",
                fields: &["review_reference_id"],
            },
            SumVariantFields {
                kind: "pending",
                fields: &["review_reference_id"],
            },
            SumVariantFields {
                kind: "present",
                fields: &["review_reference_id", "notice_sha256"],
            },
        ],
        SumId::ConversionIdentity => &[
            SumVariantFields {
                kind: "not_used",
                fields: &[],
            },
            SumVariantFields {
                kind: "used",
                fields: &["component"],
            },
        ],
        SumId::Acquisition => &[
            SumVariantFields {
                kind: "source_build",
                fields: &[
                    "source",
                    "recipe",
                    "toolchains",
                    "build_environment",
                    "build_outcome",
                    "clean_build_duration",
                    "bundle_size",
                    "acquired_artifact_content_set_sha256",
                ],
            },
            SumVariantFields {
                kind: "prebuilt",
                fields: &[
                    "source",
                    "bundle_size",
                    "acquired_artifact_content_set_sha256",
                ],
            },
            SumVariantFields {
                kind: "generated_conversion",
                fields: &[
                    "source",
                    "recipe",
                    "toolchains",
                    "build_environment",
                    "build_outcome",
                    "clean_build_duration",
                    "bundle_size",
                    "acquired_artifact_content_set_sha256",
                ],
            },
        ],
        SumId::BuildRecipeOption => &[
            SumVariantFields {
                kind: "feature",
                fields: &["feature_id", "enabled"],
            },
            SumVariantFields {
                kind: "target",
                fields: &["os", "arch"],
            },
            SumVariantFields {
                kind: "profile",
                fields: &["profile_id"],
            },
            SumVariantFields {
                kind: "compile_mode",
                fields: &["mode"],
            },
        ],
        SumId::BuildEnvironment => &[
            SumVariantFields {
                kind: "same_as_run",
                fields: &[],
            },
            SumVariantFields {
                kind: "redacted_build_host",
                fields: &["os", "arch", "os_version_id", "cpu_family_id"],
            },
        ],
        SumId::BuildOutcome => &[
            SumVariantFields {
                kind: "completed",
                fields: &[],
            },
            SumVariantFields {
                kind: "failed",
                fields: &["failure"],
            },
        ],
        SumId::ToolchainRevision => &[
            SumVariantFields {
                kind: "pinned_source",
                fields: &["revision"],
            },
            SumVariantFields {
                kind: "release_only",
                fields: &["review_reference_id"],
            },
        ],
        SumId::InvocationConversion => &[
            SumVariantFields {
                kind: "not_used",
                fields: &[],
            },
            SumVariantFields {
                kind: "used",
                fields: &["artifact_content_set_sha256"],
            },
        ],
        SumId::InvocationTarget => &[
            SumVariantFields {
                kind: "cpu",
                fields: &["memory_pool_id"],
            },
            SumVariantFields {
                kind: "accelerator",
                fields: &["accelerator_id", "provider_id", "memory_pool_id"],
            },
        ],
        SumId::FixtureIdentity => &[
            SumVariantFields {
                kind: "none",
                fields: &[],
            },
            SumVariantFields {
                kind: "fixture",
                fields: &[
                    "fixture_id",
                    "fixture_version",
                    "content_sha256",
                    "fixture_document_sha256",
                    "expected_policy_sha256",
                ],
            },
        ],
        SumId::InvocationOption => &[
            SumVariantFields {
                kind: "thread_count",
                fields: &["value"],
            },
            SumVariantFields {
                kind: "feature",
                fields: &["feature_id", "enabled"],
            },
            SumVariantFields {
                kind: "operation_mode",
                fields: &["mode"],
            },
        ],
        SumId::ScenarioInput => &[
            SumVariantFields {
                kind: "none",
                fields: &[],
            },
            SumVariantFields {
                kind: "fixture",
                fields: &[
                    "fixture_id",
                    "fixture_version",
                    "content_sha256",
                    "fixture_document_sha256",
                    "expected_policy_sha256",
                ],
            },
        ],
        SumId::ScenarioSetup => &[
            SumVariantFields {
                kind: "none",
                fields: &[],
            },
            SumVariantFields {
                kind: "oom_injection",
                fields: &["method_id", "method_revision", "budget"],
            },
            SumVariantFields {
                kind: "corrupt_artifact",
                fields: &[
                    "target",
                    "mutation_method_id",
                    "mutation_method_revision",
                    "corrupted_artifact_sha256",
                ],
            },
            SumVariantFields {
                kind: "crash_trigger",
                fields: &["trigger_method_id", "trigger_method_revision"],
            },
            SumVariantFields {
                kind: "repeated_lifecycle",
                fields: &[
                    "method_id",
                    "method_revision",
                    "iteration_count",
                    "iteration_samples",
                ],
            },
        ],
        SumId::ScenarioOutcome => &[
            SumVariantFields {
                kind: "completed",
                fields: &[],
            },
            SumVariantFields {
                kind: "cancelled",
                fields: &[],
            },
            SumVariantFields {
                kind: "failed",
                fields: &["failure"],
            },
            SumVariantFields {
                kind: "terminated",
                fields: &["failure", "termination"],
            },
        ],
        SumId::ProcessTermination => &[
            SumVariantFields {
                kind: "exit_code",
                fields: &["code"],
            },
            SumVariantFields {
                kind: "signal",
                fields: &["number"],
            },
            SumVariantFields {
                kind: "terminated_without_code",
                fields: &[],
            },
        ],
        SumId::EvidenceArtifact => &[
            SumVariantFields {
                kind: "normalized_output_digest",
                fields: &[
                    "scenario",
                    "attempt_number",
                    "leg_kind",
                    "invocation_id",
                    "fixture_id",
                    "fixture_version",
                    "fixture_content_sha256",
                    "fixture_document_sha256",
                    "policy_document_sha256",
                    "normalization_policy_id",
                    "normalization_policy_revision",
                    "unit_kind",
                    "digest_encoding",
                    "normalized_content_sha256",
                    "digest_review_id",
                    "artifact_sha256",
                    "size_bytes",
                    "storage_key",
                    "access_class",
                ],
            },
            SumVariantFields {
                kind: "event_digest",
                fields: &["sha256", "size_bytes", "storage_key", "access_class"],
            },
            SumVariantFields {
                kind: "measurement_digest",
                fields: &["sha256", "size_bytes", "storage_key", "access_class"],
            },
            SumVariantFields {
                kind: "build_manifest_digest",
                fields: &["sha256", "size_bytes", "storage_key", "access_class"],
            },
            SumVariantFields {
                kind: "notice_digest",
                fields: &["sha256", "size_bytes", "storage_key", "access_class"],
            },
        ],
        SumId::AccessClass => &[
            SumVariantFields {
                kind: "repository_safe",
                fields: &[],
            },
            SumVariantFields {
                kind: "controlled",
                fields: &[],
            },
            SumVariantFields {
                kind: "withheld",
                fields: &[],
            },
        ],
        SumId::PrivacyClass => &[
            SumVariantFields {
                kind: "public_non_sensitive",
                fields: &[],
            },
            SumVariantFields {
                kind: "non_personal_controlled",
                fields: &[],
            },
            SumVariantFields {
                kind: "consented_restricted",
                fields: &[],
            },
            SumVariantFields {
                kind: "withheld",
                fields: &[],
            },
        ],
    }
}

pub(super) fn enum_literals(kind: EnumId) -> &'static [&'static str] {
    match kind {
        EnumId::DocumentKind => &["fixture", "expected_policy", "run", "index_entry"],
        EnumId::FixtureKind => &[
            "speech",
            "silence",
            "invalid_media",
            "long_audio",
            "cancel_boundary",
        ],
        EnumId::MediaClass => &["audio", "invalid_bytes"],
        EnumId::DurationBucket => &[
            "not_audio",
            "under_30_seconds",
            "between_30_seconds_and_5_minutes",
            "over_5_minutes",
            "not_recorded",
        ],
        EnumId::AssertionKind => &[
            "recognize_speech",
            "recognize_silence",
            "reject_invalid_media",
            "handle_long_audio",
            "cancellation_boundary",
        ],
        EnumId::RedistributionStatus => &["pending", "approved", "denied"],
        EnumId::ComponentRole => &["model", "runtime", "runner", "conversion"],
        EnumId::ExecutionArtifactOwner | EnumId::ArtifactTargetRole => &["model", "conversion"],
        EnumId::ExecutionRole => &[
            "model_payload",
            "tokenizer",
            "configuration",
            "adapter",
            "auxiliary",
        ],
        EnumId::OperatingSystem => &["macos", "windows", "linux"],
        EnumId::Architecture => &["aarch64", "x86_64"],
        EnumId::MemoryDomain => &["system", "unified", "device_local"],
        EnumId::AcceleratorClass => &[
            "integrated_gpu",
            "neural_processor",
            "discrete_gpu",
            "other",
        ],
        EnumId::ScenarioKind => &[
            "probe",
            "validate",
            "load",
            "infer",
            "stream",
            "cancel",
            "metrics",
            "unload",
            "invalid_media",
            "long_audio",
            "oom_simulation",
            "corrupt_model",
            "crash_recovery",
            "repeated_load_unload",
            "cpu_fallback",
        ],
        EnumId::LegKind => &["primary", "fallback", "recovery"],
        EnumId::FailureCategory => &[
            "input_rejected",
            "artifact_invalid",
            "artifact_missing",
            "build_failed",
            "load_failed",
            "out_of_memory",
            "cancellation_failed",
            "runtime_error",
            "runner_crash",
            "timeout",
            "unsupported_operation",
            "measurement_failed",
        ],
        EnumId::UnitKind => &["unicode_scalar", "grapheme_cluster", "word", "segment"],
        EnumId::OperationMode => &[
            "file",
            "batch",
            "offline",
            "simulated_streaming",
            "streaming",
        ],
        EnumId::CompileMode => &["debug", "release"],
        EnumId::NotAttemptedReason => &["not_run", "not_supported_by_runner", "not_applicable"],
        EnumId::UnavailableReason => {
            &["setup_failed", "measurement_failed", "withheld_for_privacy"]
        }
        EnumId::MeasurementUnit => &["milliseconds", "bytes", "runtime_ms_per_audio_ms"],
    }
}

pub(super) fn collection_order(kind: CollectionId) -> CollectionOrder {
    match kind {
        CollectionId::LanguageTags | CollectionId::RecipeDigests | CollectionId::AcceleratorIds => {
            CollectionOrder::Ascii
        }
        CollectionId::ComponentArtifacts
        | CollectionId::SourceArtifacts
        | CollectionId::SelectedExecutionArtifacts => CollectionOrder::ArtifactRef,
        CollectionId::SubjectSources => CollectionOrder::SourceIdentity,
        CollectionId::RunSubjects => CollectionOrder::SubjectId,
        CollectionId::RunComponentAcquisitions => CollectionOrder::ComponentAcquisition,
        CollectionId::BuildRecipeOptions => CollectionOrder::BuildRecipeOption,
        CollectionId::AcquisitionToolchains => CollectionOrder::Toolchain,
        CollectionId::Accelerators => CollectionOrder::AcceleratorId,
        CollectionId::MemoryPools => CollectionOrder::PoolId,
        CollectionId::InvocationOptions => CollectionOrder::InvocationOption,
        CollectionId::RunInvocations => CollectionOrder::InvocationId,
        CollectionId::RunScenarios => CollectionOrder::Scenario,
        CollectionId::EvidenceArtifacts => CollectionOrder::EvidenceStorageKey,
        CollectionId::ExecutionLegs | CollectionId::LifecycleIterationSamples => {
            CollectionOrder::Preserve
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EnumId, enum_literals};

    #[test]
    fn enum_catalog_pins_document_kind_and_measurement_unit_edges() {
        assert_eq!(
            enum_literals(EnumId::DocumentKind),
            ["fixture", "expected_policy", "run", "index_entry"]
        );
        assert_eq!(
            enum_literals(EnumId::MeasurementUnit),
            ["milliseconds", "bytes", "runtime_ms_per_audio_ms"]
        );
    }
}
