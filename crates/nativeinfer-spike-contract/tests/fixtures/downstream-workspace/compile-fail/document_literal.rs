use nativeinfer_spike_contract::{
    AccessClass, ComponentAcquisitionFacts, ComponentIdentity, DocumentKind, EvidenceArtifact,
    ExpectedPolicyDocument, FixtureDocument, FixtureKind, FixtureSource, IndexEntryDocument,
    InputIdentity, InvocationRecord, PolicyExpectation, PortablePathSegmentId, PortableRelativeRef,
    PrivacyClass, RedactedEnvironment, RunDocument, ScenarioEvidence, Sha256Digest,
    SubjectIdentity, UnixMillis,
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

fn construct_fixture_document(
    fixture_id: PortablePathSegmentId,
    fixture_version: PortablePathSegmentId,
    fixture_kind: FixtureKind,
    input_identity: InputIdentity,
    source: FixtureSource,
    privacy_class: PrivacyClass,
    access_class: AccessClass,
    expected_policy_ref: PortableRelativeRef,
) {
    let _ = FixtureDocument {
        schema_version: 1,
        document_kind: DocumentKind::Fixture,
        fixture_id,
        fixture_version,
        fixture_kind,
        input_identity,
        source,
        privacy_class,
        access_class,
        expected_policy_ref,
    };
}

fn construct_expected_policy_document(
    fixture_id: PortablePathSegmentId,
    fixture_version: PortablePathSegmentId,
    fixture_content_sha256: Sha256Digest,
    expectation: PolicyExpectation,
    access_class: AccessClass,
) {
    let _ = ExpectedPolicyDocument {
        schema_version: 1,
        document_kind: DocumentKind::ExpectedPolicy,
        fixture_id,
        fixture_version,
        fixture_content_sha256,
        expectation,
        access_class,
    };
}

fn construct_run_document(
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
) {
    let _ = RunDocument {
        schema_version: 1,
        document_kind: DocumentKind::Run,
        run_id,
        recorded_at_unix_ms,
        runner,
        subjects,
        component_acquisitions,
        environment,
        invocations,
        scenarios,
        evidence_artifacts,
        access_class,
    };
}

fn construct_index_entry_document(
    run_id: PortablePathSegmentId,
    run_document_sha256: Sha256Digest,
    run_storage_ref: PortableRelativeRef,
    recorded_at_unix_ms: UnixMillis,
    access_class: AccessClass,
) {
    let _ = IndexEntryDocument {
        schema_version: 1,
        document_kind: DocumentKind::IndexEntry,
        run_id,
        run_document_sha256,
        run_storage_ref,
        recorded_at_unix_ms,
        access_class,
    };
}

fn access_fixture_document_fields(value: &FixtureDocument) {
    let _ = &value.schema_version;
    let _ = &value.document_kind;
    let _ = &value.fixture_id;
    let _ = &value.fixture_version;
    let _ = &value.fixture_kind;
    let _ = &value.input_identity;
    let _ = &value.source;
    let _ = &value.privacy_class;
    let _ = &value.access_class;
    let _ = &value.expected_policy_ref;
}

fn access_expected_policy_document_fields(value: &ExpectedPolicyDocument) {
    let _ = &value.schema_version;
    let _ = &value.document_kind;
    let _ = &value.fixture_id;
    let _ = &value.fixture_version;
    let _ = &value.fixture_content_sha256;
    let _ = &value.expectation;
    let _ = &value.access_class;
}

fn access_run_document_fields(value: &RunDocument) {
    let _ = &value.schema_version;
    let _ = &value.document_kind;
    let _ = &value.run_id;
    let _ = &value.recorded_at_unix_ms;
    let _ = &value.runner;
    let _ = &value.subjects;
    let _ = &value.component_acquisitions;
    let _ = &value.environment;
    let _ = &value.invocations;
    let _ = &value.scenarios;
    let _ = &value.evidence_artifacts;
    let _ = &value.access_class;
}

fn access_index_entry_document_fields(value: &IndexEntryDocument) {
    let _ = &value.schema_version;
    let _ = &value.document_kind;
    let _ = &value.run_id;
    let _ = &value.run_document_sha256;
    let _ = &value.run_storage_ref;
    let _ = &value.recorded_at_unix_ms;
    let _ = &value.access_class;
}

fn construct_documents_with_public_new() {
    let _ = FixtureDocument::new();
    let _ = ExpectedPolicyDocument::new();
    let _ = RunDocument::new();
    let _ = IndexEntryDocument::new();
}

fn main() {
    require_forbidden_traits!(
        FixtureDocument,
        ExpectedPolicyDocument,
        RunDocument,
        IndexEntryDocument,
    );
    require_forbidden_try_from_string!(
        FixtureDocument,
        ExpectedPolicyDocument,
        RunDocument,
        IndexEntryDocument,
    );
}
