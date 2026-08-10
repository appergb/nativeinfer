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
        if !is_portable_segment_id_spelling(value) {
            return Err(PrimitiveBuildError::InvalidPortableRef);
        }
        parse_foundation_segment(value).map(Self)
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl PortableRelativeRef {
    /// Parses a shared Foundation portable relative path.
    pub fn parse(value: &str) -> Result<Self, PrimitiveBuildError> {
        parse_foundation_path(value).map(Self)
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
        if !storage_key_preflight(value) {
            return Err(PrimitiveBuildError::InvalidPortableRef);
        }
        PortableRelativeRef::parse(value).map(Self)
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

fn parse_foundation_segment(
    value: &str,
) -> Result<ValidatedPortablePathSegment, PrimitiveBuildError> {
    foundation_segment_result(value).map_err(map_portable_error_kind)
}

fn foundation_segment_result(
    value: &str,
) -> Result<ValidatedPortablePathSegment, PortablePathErrorKind> {
    let segment = ValidatedPortablePathSegment::parse(value).map_err(|error| error.kind())?;

    #[cfg(test)]
    if foundation_test_support::should_fail(FoundationReserveSite::SegmentSpelling) {
        return Err(PortablePathErrorKind::ResourceLimit);
    }

    Ok(segment)
}

fn parse_foundation_path(value: &str) -> Result<ValidatedPortablePath, PrimitiveBuildError> {
    foundation_path_result(value).map_err(map_portable_error_kind)
}

fn foundation_path_result(value: &str) -> Result<ValidatedPortablePath, PortablePathErrorKind> {
    let path = ValidatedPortablePath::parse(value).map_err(|error| error.kind())?;

    #[cfg(test)]
    for site in [
        FoundationReserveSite::PathSpelling,
        FoundationReserveSite::PathIdentity,
    ] {
        if foundation_test_support::should_fail(site) {
            return Err(PortablePathErrorKind::ResourceLimit);
        }
    }

    Ok(path)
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
#[derive(Clone, Copy, Eq, PartialEq)]
enum FoundationReserveSite {
    SegmentSpelling,
    PathSpelling,
    PathIdentity,
}

#[cfg(test)]
mod foundation_test_support {
    use std::cell::RefCell;

    use super::FoundationReserveSite;

    thread_local! {
        static FAIL_NEXT: RefCell<Option<FoundationReserveSite>> = const { RefCell::new(None) };
    }

    pub(super) struct FailureGuard {
        previous: Option<FoundationReserveSite>,
    }

    impl Drop for FailureGuard {
        fn drop(&mut self) {
            FAIL_NEXT.with(|site| *site.borrow_mut() = self.previous.take());
        }
    }

    pub(super) fn fail_next(site: FoundationReserveSite) -> FailureGuard {
        let previous = FAIL_NEXT.with(|next| next.borrow_mut().replace(site));
        FailureGuard { previous }
    }

    pub(super) fn should_fail(site: FoundationReserveSite) -> bool {
        FAIL_NEXT.with(|next| {
            if *next.borrow() == Some(site) {
                *next.borrow_mut() = None;
                true
            } else {
                false
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use nativeinfer_core::portable::PortablePathErrorKind;

    use super::{
        EvidenceArtifactStorageKey, FoundationReserveSite, ImmutableRevision, LanguageTag,
        OpaqueId, PortablePathSegmentId, PortableRelativeRef, PrimitiveBuildError, SafeReferenceId,
        SafeToken, Sha256Digest, foundation_test_support, map_portable_error_kind,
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
            assert!(observation.capacity >= observation.requested);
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
    fn evidence_path_constructors_map_each_foundation_reservation_failure() {
        assert_foundation_resource_limit(FoundationReserveSite::SegmentSpelling, || {
            PortablePathSegmentId::parse("segment")
        });

        for site in [
            FoundationReserveSite::PathSpelling,
            FoundationReserveSite::PathIdentity,
        ] {
            assert_foundation_resource_limit(site, || PortableRelativeRef::parse("r/x"));
            assert_foundation_resource_limit(site, || EvidenceArtifactStorageKey::parse("r/x"));
        }
    }

    #[test]
    fn injected_foundation_failure_does_not_override_lexical_rejection() {
        let _failure = foundation_test_support::fail_next(FoundationReserveSite::SegmentSpelling);
        let segment_error = match PortablePathSegmentId::parse("a/b") {
            Ok(_) => panic!("invalid segment unexpectedly constructed"),
            Err(error) => error,
        };
        assert_eq!(segment_error, PrimitiveBuildError::InvalidPortableRef);

        let _failure = foundation_test_support::fail_next(FoundationReserveSite::PathIdentity);
        let path_error = match PortableRelativeRef::parse("a/../b") {
            Ok(_) => panic!("invalid path unexpectedly constructed"),
            Err(error) => error,
        };
        assert_eq!(path_error, PrimitiveBuildError::InvalidPortableRef);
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
        site: FoundationReserveSite,
        operation: impl FnOnce() -> Result<T, PrimitiveBuildError>,
    ) {
        let _failure = foundation_test_support::fail_next(site);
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
