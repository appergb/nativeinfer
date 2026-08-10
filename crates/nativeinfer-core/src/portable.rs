use std::fmt;

/// Stable category for portable path construction failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortablePathErrorKind {
    /// The supplied spelling is not a portable relative path or segment.
    InvalidPortableRef,
    /// Owned construction could not reserve its exact bounded buffer.
    ResourceLimit,
}

/// Redacted portable path construction failure.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PortablePathError {
    kind: PortablePathErrorKind,
}

/// A validated portable relative path with a precomputed identity key.
pub struct ValidatedPortablePath {
    spelling: String,
    identity_key: PortablePathIdentityKey,
}

/// A validated single portable path segment.
pub struct ValidatedPortablePathSegment {
    spelling: String,
}

/// Opaque ASCII-folded identity for a validated portable path.
#[derive(Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PortablePathIdentityKey {
    folded_spelling: String,
}

impl PortablePathError {
    /// Returns the stable failure category without revealing caller input.
    pub const fn kind(&self) -> PortablePathErrorKind {
        self.kind
    }
}

impl fmt::Debug for PortablePathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PortablePathError")
            .field("kind", &self.kind)
            .finish()
    }
}

impl fmt::Display for PortablePathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self.kind {
            PortablePathErrorKind::InvalidPortableRef => "portable path is invalid",
            PortablePathErrorKind::ResourceLimit => {
                "portable path construction exceeds a resource limit"
            }
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for PortablePathError {}

impl ValidatedPortablePath {
    /// Parses an exact portable relative path spelling.
    pub fn parse(input: &str) -> Result<Self, PortablePathError> {
        if !is_portable_path(input) {
            return Err(invalid_portable_ref());
        }

        let spelling = copy_exact(input, ReserveSite::PathSpelling)?;
        let identity_key = PortablePathIdentityKey {
            folded_spelling: fold_exact(input)?,
        };
        Ok(Self {
            spelling,
            identity_key,
        })
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.spelling
    }

    /// Borrows the precomputed ASCII-folded identity key.
    pub fn identity_key(&self) -> &PortablePathIdentityKey {
        &self.identity_key
    }
}

impl ValidatedPortablePathSegment {
    /// Parses one exact portable path segment spelling.
    pub fn parse(input: &str) -> Result<Self, PortablePathError> {
        if !is_portable_path_segment(input) {
            return Err(invalid_portable_ref());
        }

        Ok(Self {
            spelling: copy_exact(input, ReserveSite::SegmentSpelling)?,
        })
    }

    /// Returns the exact validated spelling.
    pub fn as_str(&self) -> &str {
        &self.spelling
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ReserveSite {
    SegmentSpelling,
    PathSpelling,
    PathIdentity,
}

fn invalid_portable_ref() -> PortablePathError {
    PortablePathError {
        kind: PortablePathErrorKind::InvalidPortableRef,
    }
}

fn resource_limit() -> PortablePathError {
    PortablePathError {
        kind: PortablePathErrorKind::ResourceLimit,
    }
}

fn copy_exact(input: &str, site: ReserveSite) -> Result<String, PortablePathError> {
    let exact_bytes = input.len();
    let mut output = String::new();
    let capacity_after_reserve = reserve_exact(&mut output, exact_bytes, site)?;
    output.push_str(input);
    record_write(
        site,
        exact_bytes,
        capacity_after_reserve,
        output.capacity(),
        output.len(),
    );
    Ok(output)
}

fn fold_exact(input: &str) -> Result<String, PortablePathError> {
    let exact_bytes = input.len();
    let mut output = String::new();
    let capacity_after_reserve =
        reserve_exact(&mut output, exact_bytes, ReserveSite::PathIdentity)?;
    for byte in input.bytes() {
        output.push(char::from(byte.to_ascii_lowercase()));
    }
    record_write(
        ReserveSite::PathIdentity,
        exact_bytes,
        capacity_after_reserve,
        output.capacity(),
        output.len(),
    );
    Ok(output)
}

fn reserve_exact(
    output: &mut String,
    exact_bytes: usize,
    site: ReserveSite,
) -> Result<usize, PortablePathError> {
    #[cfg(not(test))]
    let _ = site;

    #[cfg(test)]
    if test_support::should_fail(site) {
        return Err(resource_limit());
    }

    output
        .try_reserve_exact(exact_bytes)
        .map_err(|_| resource_limit())?;
    Ok(output.capacity())
}

#[cfg(not(test))]
fn record_write(_: ReserveSite, _: usize, _: usize, _: usize, _: usize) {}

#[cfg(test)]
fn record_write(
    site: ReserveSite,
    requested: usize,
    capacity_after_reserve: usize,
    capacity_after_write: usize,
    written: usize,
) {
    test_support::record(ReservationObservation {
        site,
        requested,
        capacity_after_reserve,
        capacity_after_write,
        written,
    });
}

fn is_portable_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.starts_with('\\')
        && !path.contains('\\')
        && !path.contains(':')
        && path.split('/').all(is_portable_path_segment)
}

fn is_portable_path_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.is_ascii()
        && segment != "."
        && segment != ".."
        && !segment.starts_with(' ')
        && !segment.ends_with(['.', ' '])
        && !segment.chars().any(|character| {
            character.is_control()
                || matches!(
                    character,
                    '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*'
                )
        })
        && !is_windows_reserved_device_name(segment)
}

fn is_windows_reserved_device_name(segment: &str) -> bool {
    const RESERVED: [&str; 28] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "COM¹", "COM²", "COM³", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7",
        "LPT8", "LPT9", "LPT¹", "LPT²", "LPT³",
    ];
    let basename = segment.split_once('.').map_or(segment, |(name, _)| name);
    RESERVED
        .iter()
        .any(|reserved| basename.eq_ignore_ascii_case(reserved))
}

#[cfg(test)]
#[derive(Clone, Copy)]
struct ReservationObservation {
    site: ReserveSite,
    requested: usize,
    capacity_after_reserve: usize,
    capacity_after_write: usize,
    written: usize,
}

#[cfg(test)]
mod test_support {
    use std::cell::RefCell;

    use super::{ReservationObservation, ReserveSite};

    #[derive(Default)]
    struct State {
        fail_next: Option<ReserveSite>,
        observations: Vec<ReservationObservation>,
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    pub(super) struct FailureGuard {
        previous: Option<ReserveSite>,
    }

    impl Drop for FailureGuard {
        fn drop(&mut self) {
            STATE.with(|state| state.borrow_mut().fail_next = self.previous.take());
        }
    }

    pub(super) fn fail_next(site: ReserveSite) -> FailureGuard {
        let previous = STATE.with(|state| state.borrow_mut().fail_next.replace(site));
        FailureGuard { previous }
    }

    pub(super) fn should_fail(site: ReserveSite) -> bool {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.fail_next == Some(site) {
                state.fail_next = None;
                true
            } else {
                false
            }
        })
    }

    pub(super) fn record(observation: ReservationObservation) {
        STATE.with(|state| state.borrow_mut().observations.push(observation));
    }

    pub(super) fn clear_observations() {
        STATE.with(|state| state.borrow_mut().observations.clear());
    }

    pub(super) fn take_observations() -> Vec<ReservationObservation> {
        STATE.with(|state| std::mem::take(&mut state.borrow_mut().observations))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PortablePathError, PortablePathErrorKind, ReserveSite, ValidatedPortablePath,
        ValidatedPortablePathSegment, test_support,
    };
    use crate::manifest::{ManifestError, parse_model_manifest, parse_runtime_manifest};

    #[test]
    fn each_exact_foundation_reservation_maps_failure_to_resource_limit() {
        for site in [ReserveSite::PathSpelling, ReserveSite::PathIdentity] {
            let _failure = test_support::fail_next(site);
            let error = take_error(ValidatedPortablePath::parse("Models/Model.bin"));
            assert_eq!(error.kind(), PortablePathErrorKind::ResourceLimit);
            assert_eq!(
                error.to_string(),
                "portable path construction exceeds a resource limit"
            );
            assert_eq!(
                format!("{error:?}"),
                "PortablePathError { kind: ResourceLimit }"
            );
            assert!(std::error::Error::source(&error).is_none());
        }

        let _failure = test_support::fail_next(ReserveSite::SegmentSpelling);
        let error = take_error(ValidatedPortablePathSegment::parse("model.bin"));
        assert_eq!(error.kind(), PortablePathErrorKind::ResourceLimit);
        assert_eq!(
            error.to_string(),
            "portable path construction exceeds a resource limit"
        );
    }

    #[test]
    fn foundation_writes_stay_within_each_successful_exact_reservation() {
        test_support::clear_observations();
        let path = ValidatedPortablePath::parse("Models/Model.bin")
            .expect("valid portable path must parse");
        let observations = test_support::take_observations();
        assert_eq!(observations.len(), 2);
        assert!(observations.iter().any(|observation| {
            matches!(observation.site, ReserveSite::PathSpelling)
                && observation.requested == "Models/Model.bin".len()
                && observation.written == observation.requested
                && observation.requested <= observation.capacity_after_reserve
                && observation.capacity_after_write == observation.capacity_after_reserve
        }));
        assert!(observations.iter().any(|observation| {
            matches!(observation.site, ReserveSite::PathIdentity)
                && observation.requested == "Models/Model.bin".len()
                && observation.written == observation.requested
                && observation.requested <= observation.capacity_after_reserve
                && observation.capacity_after_write == observation.capacity_after_reserve
        }));

        let first_identity = path.identity_key();
        let second_identity = path.identity_key();
        assert!(std::ptr::eq(first_identity, second_identity));
        assert!(test_support::take_observations().is_empty());

        test_support::clear_observations();
        let segment = ValidatedPortablePathSegment::parse("model.bin")
            .expect("valid portable segment must parse");
        assert_eq!(segment.as_str(), "model.bin");
        let observations = test_support::take_observations();
        assert_eq!(observations.len(), 1);
        let observation = &observations[0];
        assert!(matches!(observation.site, ReserveSite::SegmentSpelling));
        assert_eq!(observation.requested, "model.bin".len());
        assert_eq!(observation.written, observation.requested);
        assert!(observation.requested <= observation.capacity_after_reserve);
        assert_eq!(
            observation.capacity_after_write,
            observation.capacity_after_reserve
        );
    }

    #[test]
    fn both_manifest_parsers_redact_each_foundation_allocation_failure() {
        for site in [ReserveSite::PathSpelling, ReserveSite::PathIdentity] {
            let _failure = test_support::fail_next(site);
            let error = parse_model_manifest(model_manifest())
                .expect_err("model path allocation failure must be mapped");
            assert!(matches!(
                error,
                ManifestError::UnsafePath { path } if path == "weights/model.bin"
            ));

            let _failure = test_support::fail_next(site);
            let error = parse_runtime_manifest(runtime_manifest())
                .expect_err("runtime path allocation failure must be mapped");
            assert!(matches!(
                error,
                ManifestError::UnsafePath { path } if path == "bin/runtime"
            ));
        }
    }

    fn take_error<T>(result: Result<T, PortablePathError>) -> PortablePathError {
        match result {
            Ok(_) => panic!("allocation failure unexpectedly constructed a value"),
            Err(error) => error,
        }
    }

    fn model_manifest() -> &'static [u8] {
        br#"{
            "schema_version":1,
            "model_id":"model",
            "revision":"0123456789abcdef0123456789abcdef01234567",
            "license":"MIT",
            "artifacts":[{"path":"weights/model.bin","size_bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}],
            "runtime_ids":["runtime"]
        }"#
    }

    fn runtime_manifest() -> &'static [u8] {
        br#"{
            "schema_version":1,
            "runtime_id":"runtime",
            "revision":"0123456789abcdef0123456789abcdef01234567",
            "license":"MIT",
            "backend":"cpu",
            "artifacts":[{"path":"bin/runtime","size_bytes":1,"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}],
            "platforms":[{"os":"linux","arch":"x86_64"}]
        }"#
    }
}
