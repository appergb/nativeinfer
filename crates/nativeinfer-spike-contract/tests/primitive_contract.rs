use std::error::Error;

use nativeinfer_spike_contract::Sha256Digest;
use nativeinfer_spike_contract::{
    AttemptNumber, EvidenceArtifactStorageKey, ExitCode, ImmutableRevision, JsonSafeU64,
    LanguageTag, OpaqueId, PortablePathSegmentId, PortableRelativeRef, PrimitiveBuildError,
    SafeReferenceId, SafeToken, SignalNumber, UnixMillis,
};

const JSON_SAFE_MAX: u64 = 9_007_199_254_740_991;

#[test]
fn numeric_primitives_enforce_exact_ranges_and_getter_types() {
    let zero = JsonSafeU64::new(0).expect("zero is JSON safe");
    let maximum = JsonSafeU64::new(JSON_SAFE_MAX).expect("maximum is JSON safe");
    let timestamp = UnixMillis::new(JSON_SAFE_MAX).expect("maximum timestamp is safe");
    let first_attempt = AttemptNumber::new(1).expect("first attempt is valid");
    let last_attempt =
        AttemptNumber::new(u64::from(u32::MAX)).expect("u32 maximum attempt is valid");
    let minimum_exit = ExitCode::new(i64::from(i32::MIN)).expect("i32 minimum exit is valid");
    let maximum_exit = ExitCode::new(i64::from(i32::MAX)).expect("i32 maximum exit is valid");
    let first_signal = SignalNumber::new(1).expect("first signal is valid");
    let last_signal = SignalNumber::new(u64::from(u16::MAX)).expect("u16 maximum signal is valid");

    let _: u64 = zero.get();
    let _: u64 = timestamp.get();
    let _: u64 = first_attempt.get();
    let _: i32 = minimum_exit.get();
    let _: u16 = first_signal.get();
    assert_eq!(zero.get(), 0);
    assert_eq!(maximum.get(), JSON_SAFE_MAX);
    assert_eq!(timestamp.get(), JSON_SAFE_MAX);
    assert_eq!(first_attempt.get(), 1);
    assert_eq!(last_attempt.get(), u64::from(u32::MAX));
    assert_eq!(minimum_exit.get(), i32::MIN);
    assert_eq!(maximum_exit.get(), i32::MAX);
    assert_eq!(first_signal.get(), 1);
    assert_eq!(last_signal.get(), u16::MAX);

    for error in [
        take_error(JsonSafeU64::new(JSON_SAFE_MAX + 1)),
        take_error(UnixMillis::new(JSON_SAFE_MAX + 1)),
        take_error(AttemptNumber::new(0)),
        take_error(AttemptNumber::new(u64::from(u32::MAX) + 1)),
        take_error(ExitCode::new(i64::from(i32::MIN) - 1)),
        take_error(ExitCode::new(i64::from(i32::MAX) + 1)),
        take_error(SignalNumber::new(0)),
        take_error(SignalNumber::new(u64::from(u16::MAX) + 1)),
    ] {
        assert_eq!(error, PrimitiveBuildError::InvalidValue);
        assert_redacted_error(error, "9007199254740992");
    }
}

#[test]
fn digest_and_revision_primitives_enforce_lowercase_fixed_hex() {
    let digest_text = "a".repeat(64);
    let digest = Sha256Digest::parse(&digest_text).expect("64 lowercase hex bytes are valid");
    let digest_str: &str = digest.as_str();
    assert_eq!(digest_str, digest_text);

    for length in [40, 64] {
        let text = "b".repeat(length);
        let revision = ImmutableRevision::parse(&text).expect("supported revision length");
        let revision_str: &str = revision.as_str();
        assert_eq!(revision_str, text);
    }

    for rejected in [
        "a".repeat(63),
        "a".repeat(65),
        format!("{}G", "a".repeat(63)),
        "A".repeat(64),
    ] {
        assert_invalid_value(Sha256Digest::parse(&rejected), &rejected);
    }
    for rejected in [
        "a".repeat(39),
        "a".repeat(41),
        "a".repeat(63),
        "a".repeat(65),
        "A".repeat(40),
        format!("{}g", "a".repeat(39)),
    ] {
        assert_invalid_value(ImmutableRevision::parse(&rejected), &rejected);
    }
}

#[test]
fn token_and_reference_primitives_enforce_exact_alphabets_and_lengths() {
    let maximum_token = format!("a{}z", "x".repeat(94));
    assert_eq!(maximum_token.len(), 96);
    let token = SafeToken::parse(&maximum_token).expect("96-byte token is valid");
    let token_str: &str = token.as_str();
    assert_eq!(token_str, maximum_token);
    assert_eq!(
        SafeToken::parse("a._+-Z9")
            .expect("interior token punctuation is valid")
            .as_str(),
        "a._+-Z9"
    );

    let maximum_reference = format!("a{}z", "x".repeat(126));
    assert_eq!(maximum_reference.len(), 128);
    let reference =
        SafeReferenceId::parse(&maximum_reference).expect("128-byte reference is valid");
    let reference_str: &str = reference.as_str();
    assert_eq!(reference_str, maximum_reference);

    for rejected in [
        String::new(),
        "a".repeat(97),
        ".leading".to_owned(),
        "trailing-".to_owned(),
        "a/b".to_owned(),
        "a b".to_owned(),
        "a:b".to_owned(),
        "é".to_owned(),
    ] {
        assert_invalid_value(SafeToken::parse(&rejected), &rejected);
    }
    for rejected in [
        String::new(),
        "a".repeat(129),
        "+leading".to_owned(),
        "trailing_".to_owned(),
        "a/b".to_owned(),
        "a b".to_owned(),
        "é".to_owned(),
    ] {
        assert_invalid_value(SafeReferenceId::parse(&rejected), &rejected);
    }
}

#[test]
fn opaque_ids_are_byte_exact_and_case_sensitive() {
    let minimum = OpaqueId::parse("a").expect("one-byte opaque ID is valid");
    let maximum_text = "z".repeat(96);
    let maximum = OpaqueId::parse(&maximum_text).expect("96-byte opaque ID is valid");
    let upper = OpaqueId::parse("Subject-A").expect("safe opaque ID must parse");
    let lower = OpaqueId::parse("subject-a").expect("safe opaque ID must parse");
    let upper_str: &str = upper.as_str();
    let lower_str: &str = lower.as_str();

    assert_eq!(minimum.as_str(), "a");
    assert_eq!(maximum.as_str(), maximum_text);
    assert_eq!(upper_str, "Subject-A");
    assert_eq!(lower_str, "subject-a");
    assert_ne!(upper_str, lower_str);
    assert_invalid_value(OpaqueId::parse(""), "");
    let overlong = "z".repeat(97);
    assert_invalid_value(OpaqueId::parse(&overlong), &overlong);
    assert_invalid_value(OpaqueId::parse("subject/path"), "subject/path");
}

#[test]
fn path_primitives_split_lexical_and_portability_failures() {
    let segment = PortablePathSegmentId::parse("fixture-v1").expect("portable ID must parse");
    let segment_str: &str = segment.as_str();
    assert_eq!(segment_str, "fixture-v1");

    let reference = PortableRelativeRef::parse("fixtures/fixture-v1.json")
        .expect("portable reference must parse");
    let reference_str: &str = reference.as_str();
    assert_eq!(reference_str, "fixtures/fixture-v1.json");
    let _ = reference.identity_key();

    let storage =
        EvidenceArtifactStorageKey::parse("r/x").expect("run-relative key is context-free valid");
    let storage_str: &str = storage.as_str();
    assert_eq!(storage_str, "r/x");

    let overlong_id = "a".repeat(97);
    for rejected in ["Upper", "a+b", overlong_id.as_str()] {
        assert_invalid_portable(PortablePathSegmentId::parse(rejected), rejected);
    }
    for rejected in ["", ".", "..", "a/b", "CON", "trailing."] {
        assert_invalid_portable(PortablePathSegmentId::parse(rejected), rejected);
    }
    for rejected in ["", "/absolute", "a\\b", "a:b", "a/../b", "NUL/x"] {
        assert_invalid_portable(PortableRelativeRef::parse(rejected), rejected);
    }
    for rejected in ["runs/x", "INDEX/x", "tmp/x", "locks/x", "artifacts/x"] {
        assert_invalid_portable(EvidenceArtifactStorageKey::parse(rejected), rejected);
    }
}

#[test]
fn language_tags_enforce_lowercase_nonempty_subtags_and_length() {
    let maximum = "a".repeat(35);
    let tag = LanguageTag::parse(&maximum).expect("35-byte language tag is valid");
    let tag_str: &str = tag.as_str();
    assert_eq!(tag_str, maximum);
    assert_eq!(
        LanguageTag::parse("zh-hans-cn")
            .expect("lowercase subtags are valid")
            .as_str(),
        "zh-hans-cn"
    );

    for rejected in [
        String::new(),
        "a".repeat(36),
        "EN".to_owned(),
        "-en".to_owned(),
        "en-".to_owned(),
        "en--us".to_owned(),
        "en_us".to_owned(),
        "é".to_owned(),
    ] {
        assert_invalid_value(LanguageTag::parse(&rejected), &rejected);
    }
}

#[test]
fn primitive_errors_have_exact_redacted_surface() {
    let invalid_value = take_error(SafeToken::parse("caller/secret"));
    assert_eq!(invalid_value, PrimitiveBuildError::InvalidValue);
    assert_eq!(
        invalid_value.to_string(),
        "evidence primitive value is invalid"
    );
    assert_eq!(format!("{invalid_value:?}"), "InvalidValue");
    assert_redacted_error(invalid_value, "caller/secret");

    let invalid_path = take_error(PortableRelativeRef::parse("caller/../secret"));
    assert_eq!(invalid_path, PrimitiveBuildError::InvalidPortableRef);
    assert_eq!(
        invalid_path.to_string(),
        "evidence portable reference is invalid"
    );
    assert_eq!(format!("{invalid_path:?}"), "InvalidPortableRef");
    assert_redacted_error(invalid_path, "caller/../secret");
}

fn assert_invalid_value<T>(result: Result<T, PrimitiveBuildError>, rejected: &str) {
    let error = take_error(result);
    assert_eq!(error, PrimitiveBuildError::InvalidValue);
    assert_redacted_error(error, rejected);
}

fn assert_invalid_portable<T>(result: Result<T, PrimitiveBuildError>, rejected: &str) {
    let error = take_error(result);
    assert_eq!(error, PrimitiveBuildError::InvalidPortableRef);
    assert_redacted_error(error, rejected);
}

fn assert_redacted_error(error: PrimitiveBuildError, rejected: &str) {
    let display = error.to_string();
    let debug = format!("{error:?}");
    if !rejected.is_empty() {
        assert!(!display.contains(rejected));
        assert!(!debug.contains(rejected));
    }
    assert!(Error::source(&error).is_none());
}

fn take_error<T>(result: Result<T, PrimitiveBuildError>) -> PrimitiveBuildError {
    match result {
        Ok(_) => panic!("invalid primitive unexpectedly constructed"),
        Err(error) => error,
    }
}
