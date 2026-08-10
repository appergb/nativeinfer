use std::error::Error;
use std::hash::Hash;

use nativeinfer_core::manifest::{parse_model_manifest, parse_runtime_manifest};
use nativeinfer_core::portable::{
    PortablePathError, PortablePathErrorKind, PortablePathIdentityKey, ValidatedPortablePath,
    ValidatedPortablePathSegment,
};
use nativeinfer_spike_contract::Sha256Digest;
use nativeinfer_spike_contract::{
    AttemptNumber, EvidenceArtifactStorageKey, EvidenceError, ExitCode, ImmutableRevision,
    JsonSafeU64, LanguageTag, OpaqueId, PortablePathSegmentId, PortableRelativeRef,
    PrimitiveBuildError, SafeReferenceId, SafeToken, SignalNumber, UnixMillis,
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

    let _ = parse_model_manifest(MODEL)?;
    let _ = parse_runtime_manifest(RUNTIME)?;
    Ok(())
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
