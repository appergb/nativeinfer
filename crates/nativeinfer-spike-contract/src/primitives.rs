use std::fmt;

use nativeinfer_core::portable::{
    PortablePathErrorKind, PortablePathIdentityKey, ValidatedPortablePath,
    ValidatedPortablePathSegment,
};

use crate::limits::{
    AllocationSite, JSON_SAFE_U64_MAX, MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_BYTES,
    MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_SEGMENTS, MAX_LANGUAGE_TAG_BYTES,
    MAX_PORTABLE_PATH_SEGMENT_ID_BYTES, MAX_SAFE_REFERENCE_ID_BYTES, MAX_SAFE_TOKEN_BYTES,
    copy_string,
};

/// Redacted, stage-free failure to construct one evidence primitive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveBuildError {
    /// A non-path lexical or numeric value is outside its closed vocabulary.
    InvalidValue,
    /// A path-like value is not a portable evidence reference.
    InvalidPortableRef,
    /// Fallible owned construction could not reserve its bounded buffer.
    ResourceLimit,
}

impl fmt::Display for PrimitiveBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidValue => "evidence primitive value is invalid",
            Self::InvalidPortableRef => "evidence portable reference is invalid",
            Self::ResourceLimit => "evidence primitive construction exceeds a resource limit",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for PrimitiveBuildError {}

/// Unsigned integer that is exactly representable in schema-v1 JSON consumers.
pub struct JsonSafeU64(u64);

/// Unix timestamp in milliseconds within the JSON-safe integer range.
pub struct UnixMillis(u64);

/// Fixed lowercase SHA-256 hexadecimal digest.
pub struct Sha256Digest(String);

/// Fixed lowercase immutable revision digest.
pub struct ImmutableRevision(String);

/// Bounded open token with a closed ASCII alphabet.
pub struct SafeToken(String);

/// Byte-exact, case-sensitive opaque identifier.
pub struct OpaqueId(String);

/// Bounded reference identifier with a closed ASCII alphabet.
pub struct SafeReferenceId(String);

/// Lowercase evidence identifier that is also one portable path segment.
pub struct PortablePathSegmentId(ValidatedPortablePathSegment);

/// Shared Foundation portable relative reference.
pub struct PortableRelativeRef(ValidatedPortablePath);

/// Context-free, globally namespaced storage key for one evidence artifact.
pub struct EvidenceArtifactStorageKey(PortableRelativeRef);

/// Bounded lowercase language tag with nonempty alphanumeric subtags.
pub struct LanguageTag(String);

/// One-based bounded attempt number.
pub struct AttemptNumber(u64);

/// Signed process exit code.
pub struct ExitCode(i32);

/// One-based bounded signal number.
pub struct SignalNumber(u16);

impl JsonSafeU64 {
    /// Constructs a JSON-safe unsigned integer.
    pub fn new(value: u64) -> Result<Self, PrimitiveBuildError> {
        if value <= JSON_SAFE_U64_MAX {
            Ok(Self(value))
        } else {
            Err(PrimitiveBuildError::InvalidValue)
        }
    }

    /// Returns the validated numeric value.
    pub fn get(&self) -> u64 {
        self.0
    }
}

impl UnixMillis {
    /// Constructs a JSON-safe Unix millisecond value.
    pub fn new(value: u64) -> Result<Self, PrimitiveBuildError> {
        if value <= JSON_SAFE_U64_MAX {
            Ok(Self(value))
        } else {
            Err(PrimitiveBuildError::InvalidValue)
        }
    }

    /// Returns the validated numeric value.
    pub fn get(&self) -> u64 {
        self.0
    }
}

impl AttemptNumber {
    /// Constructs an attempt number in `1..=u32::MAX`.
    pub fn new(value: u64) -> Result<Self, PrimitiveBuildError> {
        if (1..=u64::from(u32::MAX)).contains(&value) {
            Ok(Self(value))
        } else {
            Err(PrimitiveBuildError::InvalidValue)
        }
    }

    /// Returns the validated numeric value.
    pub fn get(&self) -> u64 {
        self.0
    }
}

impl ExitCode {
    /// Constructs a signed 32-bit exit code from the public wide input.
    pub fn new(value: i64) -> Result<Self, PrimitiveBuildError> {
        i32::try_from(value)
            .map(Self)
            .map_err(|_| PrimitiveBuildError::InvalidValue)
    }

    /// Returns the validated numeric value.
    pub fn get(&self) -> i32 {
        self.0
    }
}

impl SignalNumber {
    /// Constructs a signal number in `1..=u16::MAX`.
    pub fn new(value: u64) -> Result<Self, PrimitiveBuildError> {
        if value == 0 {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        u16::try_from(value)
            .map(Self)
            .map_err(|_| PrimitiveBuildError::InvalidValue)
    }

    /// Returns the validated numeric value.
    pub fn get(&self) -> u16 {
        self.0
    }
}

impl Sha256Digest {
    /// Parses exactly 64 lowercase ASCII hexadecimal bytes.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        if !is_lower_hex(value, 64) {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        copy_value(value, AllocationSite::Sha256Digest).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ImmutableRevision {
    /// Parses a 40- or 64-byte lowercase ASCII hexadecimal revision.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        if !(is_lower_hex(value, 40) || is_lower_hex(value, 64)) {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        copy_value(value, AllocationSite::ImmutableRevision).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl SafeToken {
    /// Parses a 1- to 96-byte token from the closed safe ASCII alphabet.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        if !is_safe_token(value, MAX_SAFE_TOKEN_BYTES) {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        copy_value(value, AllocationSite::SafeToken).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl OpaqueId {
    /// Parses a byte-exact, case-sensitive opaque identifier.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        if !is_safe_token(value, MAX_SAFE_TOKEN_BYTES) {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        copy_value(value, AllocationSite::OpaqueId).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl SafeReferenceId {
    /// Parses a 1- to 128-byte safe reference identifier.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        if !is_safe_token(value, MAX_SAFE_REFERENCE_ID_BYTES) {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        copy_value(value, AllocationSite::SafeReferenceId).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PortablePathSegmentId {
    /// Parses a bounded lowercase identifier that is one portable segment.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        parse_portable_path_segment_id_with(value, |value| {
            ValidatedPortablePathSegment::parse(value).map_err(|error| error.kind())
        })
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl PortableRelativeRef {
    /// Parses a shared Foundation portable relative path.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        parse_portable_relative_ref_with(value, |value| {
            ValidatedPortablePath::parse(value).map_err(|error| error.kind())
        })
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Borrows the shared precomputed non-wire identity key.
    pub fn identity_key(&self) -> &PortablePathIdentityKey {
        self.0.identity_key()
    }
}

impl EvidenceArtifactStorageKey {
    /// Parses a context-free evidence artifact storage key.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        parse_evidence_artifact_storage_key_with(value, |value| {
            ValidatedPortablePath::parse(value).map_err(|error| error.kind())
        })
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl LanguageTag {
    /// Parses a bounded lowercase ASCII language tag.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        if !is_language_tag(value) {
            return Err(PrimitiveBuildError::InvalidValue);
        }
        copy_value(value, AllocationSite::LanguageTag).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn copy_value(value: &str, site: AllocationSite) -> Result<String, PrimitiveBuildError> {
    copy_string(value, site).map_err(|_| PrimitiveBuildError::ResourceLimit)
}

fn parse_portable_path_segment_id_with(
    value: &str,
    parse_segment: impl FnOnce(&str) -> Result<ValidatedPortablePathSegment, PortablePathErrorKind>,
) -> Result<PortablePathSegmentId, PrimitiveBuildError> {
    if !is_portable_segment_id_spelling(value) {
        return Err(PrimitiveBuildError::InvalidPortableRef);
    }

    parse_segment(value)
        .map(PortablePathSegmentId)
        .map_err(map_portable_error_kind)
}

fn parse_portable_relative_ref_with(
    value: &str,
    parse_path: impl FnOnce(&str) -> Result<ValidatedPortablePath, PortablePathErrorKind>,
) -> Result<PortableRelativeRef, PrimitiveBuildError> {
    parse_path(value)
        .map(PortableRelativeRef)
        .map_err(map_portable_error_kind)
}

fn parse_evidence_artifact_storage_key_with(
    value: &str,
    parse_path: impl FnOnce(&str) -> Result<ValidatedPortablePath, PortablePathErrorKind>,
) -> Result<EvidenceArtifactStorageKey, PrimitiveBuildError> {
    if !storage_key_preflight(value) {
        return Err(PrimitiveBuildError::InvalidPortableRef);
    }

    parse_portable_relative_ref_with(value, parse_path).map(EvidenceArtifactStorageKey)
}

fn is_lower_hex(value: &str, exact_bytes: usize) -> bool {
    value.len() == exact_bytes
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_safe_token(value: &str, maximum_bytes: usize) -> bool {
    let bytes = value.as_bytes();
    (1..=maximum_bytes).contains(&bytes.len())
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-'))
}

fn is_portable_segment_id_spelling(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=MAX_PORTABLE_PATH_SEGMENT_ID_BYTES).contains(&bytes.len())
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

fn storage_key_preflight(value: &str) -> bool {
    if !(1..=MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_BYTES).contains(&value.len()) || !value.is_ascii() {
        return false;
    }

    let mut segments = value.split('/');
    let first = match segments.next() {
        Some(first) => first,
        None => return false,
    };
    if is_reserved_storage_segment(first) {
        return false;
    }

    let mut segment_count = 1_usize;
    for _ in segments {
        segment_count += 1;
        if segment_count > MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_SEGMENTS {
            return false;
        }
    }
    true
}

fn is_reserved_storage_segment(segment: &str) -> bool {
    const RESERVED: [&str; 5] = ["runs", "index", "tmp", "locks", "artifacts"];
    RESERVED
        .iter()
        .any(|reserved| segment.eq_ignore_ascii_case(reserved))
}

fn is_language_tag(value: &str) -> bool {
    let bytes = value.as_bytes();
    if !(1..=MAX_LANGUAGE_TAG_BYTES).contains(&bytes.len()) {
        return false;
    }

    let mut previous_was_hyphen = true;
    for byte in bytes {
        if *byte == b'-' {
            if previous_was_hyphen {
                return false;
            }
            previous_was_hyphen = true;
        } else if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            previous_was_hyphen = false;
        } else {
            return false;
        }
    }
    !previous_was_hyphen
}

fn map_portable_error_kind(kind: PortablePathErrorKind) -> PrimitiveBuildError {
    match kind {
        PortablePathErrorKind::InvalidPortableRef => PrimitiveBuildError::InvalidPortableRef,
        PortablePathErrorKind::ResourceLimit => PrimitiveBuildError::ResourceLimit,
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use nativeinfer_core::portable::PortablePathErrorKind;

    use super::{
        ImmutableRevision, LanguageTag, OpaqueId, PrimitiveBuildError, SafeReferenceId, SafeToken,
        Sha256Digest, map_portable_error_kind, parse_evidence_artifact_storage_key_with,
        parse_portable_path_segment_id_with, parse_portable_relative_ref_with,
    };
    use crate::limits::{AllocationSite, test_support};

    #[test]
    fn each_evidence_owned_string_reservation_maps_failure_to_resource_limit() {
        assert_resource_limit(AllocationSite::Sha256Digest, || {
            Sha256Digest::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        });
        assert_resource_limit(AllocationSite::ImmutableRevision, || {
            ImmutableRevision::parse("0123456789abcdef0123456789abcdef01234567")
        });
        assert_resource_limit(AllocationSite::SafeToken, || SafeToken::parse("safe-token"));
        assert_resource_limit(AllocationSite::OpaqueId, || OpaqueId::parse("opaque-id"));
        assert_resource_limit(AllocationSite::SafeReferenceId, || {
            SafeReferenceId::parse("safe-reference")
        });
        assert_resource_limit(AllocationSite::LanguageTag, || {
            LanguageTag::parse("zh-hans")
        });
    }

    #[test]
    fn evidence_string_writes_stay_within_successful_fallible_reservations() {
        test_support::clear_observations();
        let digest =
            Sha256Digest::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
                .expect("valid digest must parse");
        let revision = ImmutableRevision::parse("0123456789abcdef0123456789abcdef01234567")
            .expect("valid revision must parse");
        let token = SafeToken::parse("safe-token").expect("valid token must parse");
        let opaque = OpaqueId::parse("opaque-id").expect("valid opaque ID must parse");
        let reference =
            SafeReferenceId::parse("safe-reference").expect("valid reference must parse");
        let language = LanguageTag::parse("zh-hans").expect("valid language tag must parse");

        let observations = test_support::take_observations();
        assert_eq!(observations.len(), 6);
        for expected_site in [
            AllocationSite::Sha256Digest,
            AllocationSite::ImmutableRevision,
            AllocationSite::SafeToken,
            AllocationSite::OpaqueId,
            AllocationSite::SafeReferenceId,
            AllocationSite::LanguageTag,
        ] {
            assert!(
                observations
                    .iter()
                    .any(|observation| observation.site == expected_site)
            );
        }
        for observation in &observations {
            assert_eq!(observation.written, observation.requested);
            assert!(observation.requested <= observation.capacity_after_reserve);
            assert_eq!(
                observation.capacity_after_write,
                observation.capacity_after_reserve
            );
        }

        let _ = digest.as_str();
        let _ = revision.as_str();
        let _ = token.as_str();
        let _ = opaque.as_str();
        let _ = reference.as_str();
        let _ = language.as_str();
        assert!(test_support::take_observations().is_empty());
    }

    #[test]
    fn foundation_error_kinds_map_without_exposing_allocation_details() {
        assert_eq!(
            map_portable_error_kind(PortablePathErrorKind::InvalidPortableRef),
            PrimitiveBuildError::InvalidPortableRef
        );
        let resource = map_portable_error_kind(PortablePathErrorKind::ResourceLimit);
        assert_eq!(resource, PrimitiveBuildError::ResourceLimit);
        assert_eq!(
            resource.to_string(),
            "evidence primitive construction exceeds a resource limit"
        );
        assert_eq!(format!("{resource:?}"), "ResourceLimit");
        assert!(Error::source(&resource).is_none());
    }

    #[test]
    fn evidence_path_constructors_map_preallocation_adapter_failures() {
        assert_foundation_resource_limit(|| {
            parse_portable_path_segment_id_with("segment", |_| {
                Err(PortablePathErrorKind::ResourceLimit)
            })
        });
        assert_foundation_resource_limit(|| {
            parse_portable_relative_ref_with("r/x", |_| Err(PortablePathErrorKind::ResourceLimit))
        });
        assert_foundation_resource_limit(|| {
            parse_evidence_artifact_storage_key_with("r/x", |_| {
                Err(PortablePathErrorKind::ResourceLimit)
            })
        });
    }

    #[test]
    fn preflight_invalid_segment_and_storage_key_skip_the_foundation_adapter() {
        let mut segment_adapter_called = false;
        let segment_error = match parse_portable_path_segment_id_with("a/b", |_| {
            segment_adapter_called = true;
            Err(PortablePathErrorKind::ResourceLimit)
        }) {
            Ok(_) => panic!("invalid segment unexpectedly constructed"),
            Err(error) => error,
        };
        assert_eq!(segment_error, PrimitiveBuildError::InvalidPortableRef);
        assert!(!segment_adapter_called);

        let mut storage_adapter_called = false;
        let storage_error = match parse_evidence_artifact_storage_key_with("runs/x", |_| {
            storage_adapter_called = true;
            Err(PortablePathErrorKind::ResourceLimit)
        }) {
            Ok(_) => panic!("invalid storage key unexpectedly constructed"),
            Err(error) => error,
        };
        assert_eq!(storage_error, PrimitiveBuildError::InvalidPortableRef);
        assert!(!storage_adapter_called);
    }

    fn assert_resource_limit<T>(
        site: AllocationSite,
        operation: impl FnOnce() -> Result<T, PrimitiveBuildError>,
    ) {
        let _failure = test_support::fail_next(site);
        let error = match operation() {
            Ok(_) => panic!("allocation failure unexpectedly constructed a primitive"),
            Err(error) => error,
        };
        assert_eq!(error, PrimitiveBuildError::ResourceLimit);
    }

    fn assert_foundation_resource_limit<T>(
        operation: impl FnOnce() -> Result<T, PrimitiveBuildError>,
    ) {
        let error = match operation() {
            Ok(_) => panic!("Foundation allocation failure unexpectedly constructed a primitive"),
            Err(error) => error,
        };
        assert_eq!(error, PrimitiveBuildError::ResourceLimit);
        assert_eq!(
            error.to_string(),
            "evidence primitive construction exceeds a resource limit"
        );
        assert_eq!(format!("{error:?}"), "ResourceLimit");
        assert!(Error::source(&error).is_none());
    }
}
