use std::cmp::Ordering;

use super::model::{CanonicalValue, CollectionId, EnumId, IntegerId, RecordId, ScalarId, SumId};
use super::schema::{enum_literals, sum_variant_fields};

pub(super) fn compare_set_elements(
    kind: CollectionId,
    left: &CanonicalValue<'_>,
    right: &CanonicalValue<'_>,
) -> Ordering {
    match kind {
        CollectionId::LanguageTags => compare_scalars(left, right, ScalarId::LanguageTag),
        CollectionId::ComponentArtifacts | CollectionId::SourceArtifacts => {
            compare_record_scalar_field(
                left,
                right,
                RecordId::ArtifactIdentity,
                5,
                0,
                ScalarId::PortableRelativeRef,
            )
        }
        CollectionId::SelectedExecutionArtifacts => compare_record_scalar_field(
            left,
            right,
            RecordId::SelectedExecutionArtifact,
            4,
            0,
            ScalarId::PortableRelativeRef,
        ),
        CollectionId::SubjectSources => compare_source_identities(left, right),
        CollectionId::RunSubjects => compare_record_scalar_field(
            left,
            right,
            RecordId::SubjectIdentity,
            8,
            0,
            ScalarId::OpaqueId,
        ),
        CollectionId::RunComponentAcquisitions => compare_component_acquisitions(left, right),
        CollectionId::RecipeDigests => compare_scalars(left, right, ScalarId::Sha256Digest),
        CollectionId::BuildRecipeOptions => compare_build_recipe_options(left, right),
        CollectionId::AcquisitionToolchains => compare_toolchains(left, right),
        CollectionId::Accelerators => compare_record_scalar_field(
            left,
            right,
            RecordId::AcceleratorRecord,
            6,
            0,
            ScalarId::OpaqueId,
        ),
        CollectionId::MemoryPools => compare_record_scalar_field(
            left,
            right,
            RecordId::MemoryPoolRecord,
            5,
            0,
            ScalarId::OpaqueId,
        ),
        CollectionId::AcceleratorIds => compare_scalars(left, right, ScalarId::OpaqueId),
        CollectionId::InvocationOptions => compare_invocation_options(left, right),
        CollectionId::RunInvocations => compare_invocations(left, right),
        CollectionId::RunScenarios => compare_scenarios(left, right),
        CollectionId::EvidenceArtifacts => compare_evidence_artifacts(left, right),
        CollectionId::ExecutionLegs | CollectionId::LifecycleIterationSamples => {
            panic!("canonical set comparator invariant: ordered collection is not comparable")
        }
    }
}

fn compare_scalars(
    left: &CanonicalValue<'_>,
    right: &CanonicalValue<'_>,
    kind: ScalarId,
) -> Ordering {
    raw(expect_scalar(left, kind)).cmp(raw(expect_scalar(right, kind)))
}

fn compare_record_scalar_field(
    left: &CanonicalValue<'_>,
    right: &CanonicalValue<'_>,
    record_kind: RecordId,
    field_count: usize,
    field_index: usize,
    scalar_kind: ScalarId,
) -> Ordering {
    let left_fields = expect_record(left, record_kind, field_count);
    let right_fields = expect_record(right, record_kind, field_count);
    raw(expect_scalar(&left_fields[field_index], scalar_kind))
        .cmp(raw(expect_scalar(&right_fields[field_index], scalar_kind)))
}

#[derive(Clone, Copy)]
struct SourceIdentityKey<'a> {
    source_id: &'a str,
    revision_variant: usize,
    revision_payload: &'a str,
    artifact_digest: &'a str,
}

fn source_identity_key<'a>(value: &CanonicalValue<'a>) -> SourceIdentityKey<'a> {
    let fields = expect_record(value, RecordId::SourceIdentity, 6);
    let source_id = expect_scalar(&fields[0], ScalarId::SafeReferenceId);
    let (revision_variant, revision_fields) = expect_sum(&fields[1], SumId::SourceRevision);
    let revision_kind = match revision_variant {
        0 => ScalarId::ImmutableRevision,
        1 => ScalarId::Sha256Digest,
        _ => panic!("canonical set comparator invariant: invalid SourceRevision variant"),
    };
    expect_field_count(revision_fields, 1);
    let revision_payload = expect_scalar(&revision_fields[0], revision_kind);
    let artifact_digest = expect_scalar(&fields[3], ScalarId::Sha256Digest);
    SourceIdentityKey {
        source_id,
        revision_variant,
        revision_payload,
        artifact_digest,
    }
}

fn compare_source_identities(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    let left = source_identity_key(left);
    let right = source_identity_key(right);
    raw(left.source_id)
        .cmp(raw(right.source_id))
        .then_with(|| left.revision_variant.cmp(&right.revision_variant))
        .then_with(|| raw(left.revision_payload).cmp(raw(right.revision_payload)))
        .then_with(|| raw(left.artifact_digest).cmp(raw(right.artifact_digest)))
}

#[derive(Clone, Copy)]
struct ComponentAcquisitionKey<'a> {
    role: usize,
    component_id: &'a str,
    revision: &'a str,
    digest: &'a str,
}

fn component_acquisition_key<'a>(value: &CanonicalValue<'a>) -> ComponentAcquisitionKey<'a> {
    let fields = expect_record(value, RecordId::ComponentAcquisitionFacts, 5);
    ComponentAcquisitionKey {
        role: expect_enumeration(&fields[0], EnumId::ComponentRole),
        component_id: expect_scalar(&fields[1], ScalarId::OpaqueId),
        revision: expect_scalar(&fields[2], ScalarId::ImmutableRevision),
        digest: expect_scalar(&fields[3], ScalarId::Sha256Digest),
    }
}

fn compare_component_acquisitions(
    left: &CanonicalValue<'_>,
    right: &CanonicalValue<'_>,
) -> Ordering {
    let left = component_acquisition_key(left);
    let right = component_acquisition_key(right);
    left.role
        .cmp(&right.role)
        .then_with(|| raw(left.component_id).cmp(raw(right.component_id)))
        .then_with(|| raw(left.revision).cmp(raw(right.revision)))
        .then_with(|| raw(left.digest).cmp(raw(right.digest)))
}

#[derive(Clone, Copy)]
enum BuildRecipeOptionKey<'a> {
    Feature {
        id: &'a str,
        enabled: bool,
    },
    Target {
        os: &'static str,
        arch: &'static str,
    },
    Profile(&'a str),
    CompileMode(&'static str),
}

impl BuildRecipeOptionKey<'_> {
    const fn variant(self) -> usize {
        match self {
            Self::Feature { .. } => 0,
            Self::Target { .. } => 1,
            Self::Profile(_) => 2,
            Self::CompileMode(_) => 3,
        }
    }
}

fn build_recipe_option_key<'a>(value: &CanonicalValue<'a>) -> BuildRecipeOptionKey<'a> {
    let (variant, fields) = expect_sum(value, SumId::BuildRecipeOption);
    match variant {
        0 => {
            expect_field_count(fields, 2);
            BuildRecipeOptionKey::Feature {
                id: expect_scalar(&fields[0], ScalarId::SafeToken),
                enabled: expect_boolean(&fields[1]),
            }
        }
        1 => {
            expect_field_count(fields, 2);
            BuildRecipeOptionKey::Target {
                os: expect_enumeration_literal(&fields[0], EnumId::OperatingSystem),
                arch: expect_enumeration_literal(&fields[1], EnumId::Architecture),
            }
        }
        2 => {
            expect_field_count(fields, 1);
            BuildRecipeOptionKey::Profile(expect_scalar(&fields[0], ScalarId::SafeToken))
        }
        3 => {
            expect_field_count(fields, 1);
            BuildRecipeOptionKey::CompileMode(expect_enumeration_literal(
                &fields[0],
                EnumId::CompileMode,
            ))
        }
        _ => panic!("canonical set comparator invariant: invalid BuildRecipeOption variant"),
    }
}

fn compare_build_recipe_options(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    let left = build_recipe_option_key(left);
    let right = build_recipe_option_key(right);
    let variant_order = left.variant().cmp(&right.variant());
    if variant_order != Ordering::Equal {
        return variant_order;
    }
    match (left, right) {
        (
            BuildRecipeOptionKey::Feature {
                id: left_id,
                enabled: left_enabled,
            },
            BuildRecipeOptionKey::Feature {
                id: right_id,
                enabled: right_enabled,
            },
        ) => raw(left_id)
            .cmp(raw(right_id))
            .then_with(|| left_enabled.cmp(&right_enabled)),
        (
            BuildRecipeOptionKey::Target {
                os: left_os,
                arch: left_arch,
            },
            BuildRecipeOptionKey::Target {
                os: right_os,
                arch: right_arch,
            },
        ) => raw(left_os)
            .cmp(raw(right_os))
            .then_with(|| raw(left_arch).cmp(raw(right_arch))),
        (BuildRecipeOptionKey::Profile(left), BuildRecipeOptionKey::Profile(right))
        | (BuildRecipeOptionKey::CompileMode(left), BuildRecipeOptionKey::CompileMode(right)) => {
            raw(left).cmp(raw(right))
        }
        _ => unreachable!("equal BuildRecipeOption ranks have matching variants"),
    }
}

#[derive(Clone, Copy)]
struct ToolchainKey<'a> {
    tool_id: &'a str,
    version_id: &'a str,
    operating_system: usize,
    architecture: usize,
    revision_variant: usize,
    revision_payload: &'a str,
}

fn toolchain_key<'a>(value: &CanonicalValue<'a>) -> ToolchainKey<'a> {
    let fields = expect_record(value, RecordId::SanitizedToolchainIdentity, 5);
    let (revision_variant, revision_fields) = expect_sum(&fields[4], SumId::ToolchainRevision);
    let revision_kind = match revision_variant {
        0 => ScalarId::ImmutableRevision,
        1 => ScalarId::SafeReferenceId,
        _ => panic!("canonical set comparator invariant: invalid ToolchainRevision variant"),
    };
    expect_field_count(revision_fields, 1);
    ToolchainKey {
        tool_id: expect_scalar(&fields[0], ScalarId::SafeToken),
        version_id: expect_scalar(&fields[1], ScalarId::SafeToken),
        operating_system: expect_enumeration(&fields[2], EnumId::OperatingSystem),
        architecture: expect_enumeration(&fields[3], EnumId::Architecture),
        revision_variant,
        revision_payload: expect_scalar(&revision_fields[0], revision_kind),
    }
}

fn compare_toolchains(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    let left = toolchain_key(left);
    let right = toolchain_key(right);
    raw(left.tool_id)
        .cmp(raw(right.tool_id))
        .then_with(|| raw(left.version_id).cmp(raw(right.version_id)))
        .then_with(|| left.operating_system.cmp(&right.operating_system))
        .then_with(|| left.architecture.cmp(&right.architecture))
        .then_with(|| left.revision_variant.cmp(&right.revision_variant))
        .then_with(|| raw(left.revision_payload).cmp(raw(right.revision_payload)))
}

#[derive(Clone, Copy)]
enum InvocationOptionKey<'a> {
    ThreadCount(u64),
    Feature { id: &'a str, enabled: bool },
    OperationMode(&'static str),
}

impl InvocationOptionKey<'_> {
    const fn variant(self) -> usize {
        match self {
            Self::ThreadCount(_) => 0,
            Self::Feature { .. } => 1,
            Self::OperationMode(_) => 2,
        }
    }
}

fn invocation_option_key<'a>(value: &CanonicalValue<'a>) -> InvocationOptionKey<'a> {
    let (variant, fields) = expect_sum(value, SumId::InvocationOption);
    match variant {
        0 => {
            expect_field_count(fields, 1);
            InvocationOptionKey::ThreadCount(expect_unsigned(&fields[0], IntegerId::ThreadCount))
        }
        1 => {
            expect_field_count(fields, 2);
            InvocationOptionKey::Feature {
                id: expect_scalar(&fields[0], ScalarId::SafeToken),
                enabled: expect_boolean(&fields[1]),
            }
        }
        2 => {
            expect_field_count(fields, 1);
            InvocationOptionKey::OperationMode(expect_enumeration_literal(
                &fields[0],
                EnumId::OperationMode,
            ))
        }
        _ => panic!("canonical set comparator invariant: invalid InvocationOption variant"),
    }
}

fn compare_invocation_options(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    let left = invocation_option_key(left);
    let right = invocation_option_key(right);
    let variant_order = left.variant().cmp(&right.variant());
    if variant_order != Ordering::Equal {
        return variant_order;
    }
    match (left, right) {
        (InvocationOptionKey::ThreadCount(left), InvocationOptionKey::ThreadCount(right)) => {
            compare_decimal_followed_by_closing_brace(left, right)
        }
        (
            InvocationOptionKey::Feature {
                id: left_id,
                enabled: left_enabled,
            },
            InvocationOptionKey::Feature {
                id: right_id,
                enabled: right_enabled,
            },
        ) => raw(left_id)
            .cmp(raw(right_id))
            .then_with(|| left_enabled.cmp(&right_enabled)),
        (InvocationOptionKey::OperationMode(left), InvocationOptionKey::OperationMode(right)) => {
            raw(left).cmp(raw(right))
        }
        _ => unreachable!("equal InvocationOption ranks have matching variants"),
    }
}

fn compare_decimal_followed_by_closing_brace(left: u64, right: u64) -> Ordering {
    let mut left_divisor = highest_decimal_divisor(left);
    let mut right_divisor = highest_decimal_divisor(right);
    loop {
        let left_digit = (left / left_divisor) % 10;
        let right_digit = (right / right_divisor) % 10;
        let digit_order = left_digit.cmp(&right_digit);
        if digit_order != Ordering::Equal {
            return digit_order;
        }

        match (left_divisor == 1, right_divisor == 1) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Greater,
            (false, true) => return Ordering::Less,
            (false, false) => {
                left_divisor /= 10;
                right_divisor /= 10;
            }
        }
    }
}

fn highest_decimal_divisor(value: u64) -> u64 {
    let mut divisor = 1;
    while value / divisor >= 10 {
        divisor *= 10;
    }
    divisor
}

fn compare_invocations(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    let left_fields = expect_record(left, RecordId::InvocationRecord, 2);
    let right_fields = expect_record(right, RecordId::InvocationRecord, 2);
    let left_invocation = expect_record(&left_fields[0], RecordId::SanitizedInvocation, 12);
    let right_invocation = expect_record(&right_fields[0], RecordId::SanitizedInvocation, 12);
    raw(expect_scalar(&left_invocation[0], ScalarId::OpaqueId))
        .cmp(raw(expect_scalar(&right_invocation[0], ScalarId::OpaqueId)))
}

#[derive(Clone, Copy)]
enum ScenarioInputKey<'a> {
    None {
        kind_literal: &'static str,
    },
    Fixture {
        kind_literal: &'static str,
        fields: [&'a str; 5],
    },
}

impl ScenarioInputKey<'_> {
    const fn kind_literal(self) -> &'static str {
        match self {
            Self::None { kind_literal } | Self::Fixture { kind_literal, .. } => kind_literal,
        }
    }
}

fn scenario_input_key<'a>(value: &CanonicalValue<'a>) -> ScenarioInputKey<'a> {
    let (variant, fields) = expect_sum(value, SumId::ScenarioInput);
    let variants = sum_variant_fields(SumId::ScenarioInput);
    let kind_literal = variants
        .get(variant)
        .unwrap_or_else(|| {
            panic!("canonical set comparator invariant: invalid ScenarioInput variant")
        })
        .kind;
    match variant {
        0 => {
            expect_field_count(fields, 0);
            ScenarioInputKey::None { kind_literal }
        }
        1 => {
            expect_field_count(fields, 5);
            ScenarioInputKey::Fixture {
                kind_literal,
                fields: [
                    expect_scalar(&fields[0], ScalarId::PortablePathSegmentId),
                    expect_scalar(&fields[1], ScalarId::PortablePathSegmentId),
                    expect_scalar(&fields[2], ScalarId::Sha256Digest),
                    expect_scalar(&fields[3], ScalarId::Sha256Digest),
                    expect_scalar(&fields[4], ScalarId::Sha256Digest),
                ],
            }
        }
        _ => panic!("canonical set comparator invariant: invalid ScenarioInput variant"),
    }
}

fn compare_scenario_inputs(left: ScenarioInputKey<'_>, right: ScenarioInputKey<'_>) -> Ordering {
    let kind_order = raw(left.kind_literal()).cmp(raw(right.kind_literal()));
    if kind_order != Ordering::Equal {
        return kind_order;
    }
    match (left, right) {
        (ScenarioInputKey::None { .. }, ScenarioInputKey::None { .. }) => Ordering::Equal,
        (
            ScenarioInputKey::Fixture {
                fields: left_fields,
                ..
            },
            ScenarioInputKey::Fixture {
                fields: right_fields,
                ..
            },
        ) => left_fields
            .iter()
            .zip(right_fields.iter())
            .map(|(left, right)| raw(left).cmp(raw(right)))
            .find(|ordering| *ordering != Ordering::Equal)
            .unwrap_or(Ordering::Equal),
        _ => unreachable!("equal ScenarioInput kind literals have matching variants"),
    }
}

#[derive(Clone, Copy)]
struct ScenarioKey<'a> {
    scenario: usize,
    attempt: u64,
    input: ScenarioInputKey<'a>,
}

fn scenario_key<'a>(value: &CanonicalValue<'a>) -> ScenarioKey<'a> {
    let fields = expect_record(value, RecordId::ScenarioEvidence, 5);
    ScenarioKey {
        scenario: expect_enumeration(&fields[0], EnumId::ScenarioKind),
        attempt: expect_unsigned(&fields[1], IntegerId::AttemptNumber),
        input: scenario_input_key(&fields[2]),
    }
}

fn compare_scenarios(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    let left = scenario_key(left);
    let right = scenario_key(right);
    left.scenario
        .cmp(&right.scenario)
        .then_with(|| left.attempt.cmp(&right.attempt))
        .then_with(|| compare_scenario_inputs(left.input, right.input))
}

fn evidence_storage_key<'a>(value: &CanonicalValue<'a>) -> &'a str {
    let (variant, fields) = expect_sum(value, SumId::EvidenceArtifact);
    let storage_index = match variant {
        0 => {
            expect_field_count(fields, 19);
            17
        }
        1..=4 => {
            expect_field_count(fields, 4);
            2
        }
        _ => panic!("canonical set comparator invariant: invalid EvidenceArtifact variant"),
    };
    expect_scalar(&fields[storage_index], ScalarId::EvidenceArtifactStorageKey)
}

fn compare_evidence_artifacts(left: &CanonicalValue<'_>, right: &CanonicalValue<'_>) -> Ordering {
    raw(evidence_storage_key(left)).cmp(raw(evidence_storage_key(right)))
}

const fn raw(value: &str) -> &[u8] {
    value.as_bytes()
}

fn expect_scalar<'a>(value: &CanonicalValue<'a>, expected: ScalarId) -> &'a str {
    match value {
        CanonicalValue::Scalar { kind, value } if *kind == expected => value,
        _ => panic!("canonical set comparator invariant: unexpected scalar shape"),
    }
}

fn expect_enumeration(value: &CanonicalValue<'_>, expected: EnumId) -> usize {
    match value {
        CanonicalValue::Enumeration { kind, variant }
            if *kind == expected && *variant < enum_literals(expected).len() =>
        {
            *variant
        }
        _ => panic!("canonical set comparator invariant: unexpected enumeration shape"),
    }
}

fn expect_enumeration_literal(value: &CanonicalValue<'_>, expected: EnumId) -> &'static str {
    enum_literals(expected)[expect_enumeration(value, expected)]
}

fn expect_unsigned(value: &CanonicalValue<'_>, expected: IntegerId) -> u64 {
    match value {
        CanonicalValue::Unsigned { kind, value } if *kind == expected => *value,
        _ => panic!("canonical set comparator invariant: unexpected unsigned shape"),
    }
}

fn expect_boolean(value: &CanonicalValue<'_>) -> bool {
    match value {
        CanonicalValue::Boolean(value) => *value,
        _ => panic!("canonical set comparator invariant: expected boolean"),
    }
}

fn expect_record<'a>(
    value: &CanonicalValue<'a>,
    expected: RecordId,
    field_count: usize,
) -> &'a [CanonicalValue<'a>] {
    match value {
        CanonicalValue::Record { kind, fields }
            if *kind == expected && fields.len() == field_count =>
        {
            fields
        }
        _ => panic!("canonical set comparator invariant: unexpected record shape"),
    }
}

fn expect_sum<'a>(
    value: &CanonicalValue<'a>,
    expected: SumId,
) -> (usize, &'a [CanonicalValue<'a>]) {
    match value {
        CanonicalValue::Sum {
            kind,
            variant,
            fields,
        } if *kind == expected => (*variant, fields),
        _ => panic!("canonical set comparator invariant: unexpected sum shape"),
    }
}

fn expect_field_count(fields: &[CanonicalValue<'_>], expected: usize) {
    assert!(
        fields.len() == expected,
        "canonical set comparator invariant: unexpected field count"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invocation_thread_count_uses_full_object_prefix_ordering() {
        let ten_fields = [CanonicalValue::unsigned(IntegerId::ThreadCount, 10)];
        let one_fields = [CanonicalValue::unsigned(IntegerId::ThreadCount, 1)];
        let ten = CanonicalValue::sum(SumId::InvocationOption, 0, &ten_fields);
        let one = CanonicalValue::sum(SumId::InvocationOption, 0, &one_fields);

        assert_eq!(
            compare_set_elements(CollectionId::InvocationOptions, &ten, &one),
            Ordering::Less,
            "the `0` in `10` precedes the closing brace after `1`"
        );
    }
}
