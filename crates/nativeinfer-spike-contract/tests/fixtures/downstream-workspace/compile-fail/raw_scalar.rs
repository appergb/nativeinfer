use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::ops::Deref;

use nativeinfer_spike_contract::{
    AttemptNumber, EvidenceArtifactStorageKey, ExitCode, ImmutableRevision, JsonSafeU64,
    LanguageTag, OpaqueId, PortablePathSegmentId, PortableRelativeRef, SafeReferenceId, SafeToken,
    Sha256Digest, SignalNumber, UnixMillis,
};

fn main() {
    takes_json(1);
    takes_timestamp(1);
    takes_digest("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    takes_revision("0123456789abcdef0123456789abcdef01234567");
    takes_token("token");
    takes_opaque("opaque");
    takes_reference("reference");
    takes_segment("segment");
    takes_relative("a/b");
    takes_storage("r/x");
    takes_language("en");
    takes_attempt(1);
    takes_exit(0);
    takes_signal(1);

    let _ = JsonSafeU64(1);
    let _ = UnixMillis(1);
    let _ = Sha256Digest(String::new());
    let _ = ImmutableRevision(String::new());
    let _ = SafeToken(String::new());
    let _ = OpaqueId(String::new());
    let _ = SafeReferenceId(String::new());
    let _ = PortablePathSegmentId(String::new());
    let _ = PortableRelativeRef(String::new());
    let _ = EvidenceArtifactStorageKey(String::new());
    let _ = LanguageTag(String::new());
    let _ = AttemptNumber(1);
    let _ = ExitCode(0);
    let _ = SignalNumber(1);
}

fn takes_json(_: JsonSafeU64) {}
fn takes_timestamp(_: UnixMillis) {}
fn takes_digest(_: Sha256Digest) {}
fn takes_revision(_: ImmutableRevision) {}
fn takes_token(_: SafeToken) {}
fn takes_opaque(_: OpaqueId) {}
fn takes_reference(_: SafeReferenceId) {}
fn takes_segment(_: PortablePathSegmentId) {}
fn takes_relative(_: PortableRelativeRef) {}
fn takes_storage(_: EvidenceArtifactStorageKey) {}
fn takes_language(_: LanguageTag) {}
fn takes_attempt(_: AttemptNumber) {}
fn takes_exit(_: ExitCode) {}
fn takes_signal(_: SignalNumber) {}

macro_rules! reject_semantic_traits {
    ($function:ident, $type:ty) => {
        fn $function(value: &$type) {
            needs_clone(value);
            needs_copy(value);
            needs_debug(value);
            needs_display(value);
            needs_serialize(value);
            needs_as_ref(value);
            needs_deref(value);
            needs_eq(value);
            needs_ord(value);
            needs_hash(value);
            needs_deserialize::<$type>();
            needs_from::<$type>();
        }
    };
}

macro_rules! reject_try_from {
    ($function:ident, $type:ty) => {
        fn $function() {
            needs_try_from::<$type>();
        }
    };
}

reject_semantic_traits!(reject_json_traits, JsonSafeU64);
reject_semantic_traits!(reject_timestamp_traits, UnixMillis);
reject_semantic_traits!(reject_digest_traits, Sha256Digest);
reject_semantic_traits!(reject_revision_traits, ImmutableRevision);
reject_semantic_traits!(reject_token_traits, SafeToken);
reject_semantic_traits!(reject_opaque_traits, OpaqueId);
reject_semantic_traits!(reject_reference_traits, SafeReferenceId);
reject_semantic_traits!(reject_segment_traits, PortablePathSegmentId);
reject_semantic_traits!(reject_relative_traits, PortableRelativeRef);
reject_semantic_traits!(reject_storage_traits, EvidenceArtifactStorageKey);
reject_semantic_traits!(reject_language_traits, LanguageTag);
reject_semantic_traits!(reject_attempt_traits, AttemptNumber);
reject_semantic_traits!(reject_exit_traits, ExitCode);
reject_semantic_traits!(reject_signal_traits, SignalNumber);

reject_try_from!(reject_json_try_from, JsonSafeU64);
reject_try_from!(reject_timestamp_try_from, UnixMillis);
reject_try_from!(reject_digest_try_from, Sha256Digest);
reject_try_from!(reject_revision_try_from, ImmutableRevision);
reject_try_from!(reject_token_try_from, SafeToken);
reject_try_from!(reject_opaque_try_from, OpaqueId);
reject_try_from!(reject_reference_try_from, SafeReferenceId);
reject_try_from!(reject_segment_try_from, PortablePathSegmentId);
reject_try_from!(reject_relative_try_from, PortableRelativeRef);
reject_try_from!(reject_storage_try_from, EvidenceArtifactStorageKey);
reject_try_from!(reject_language_try_from, LanguageTag);
reject_try_from!(reject_attempt_try_from, AttemptNumber);
reject_try_from!(reject_exit_try_from, ExitCode);
reject_try_from!(reject_signal_try_from, SignalNumber);

fn needs_clone<T: Clone>(_: &T) {}
fn needs_copy<T: Copy>(_: &T) {}
fn needs_debug<T: Debug>(_: &T) {}
fn needs_display<T: Display>(_: &T) {}
fn needs_serialize<T: serde::Serialize>(_: &T) {}
fn needs_deserialize<T: for<'de> serde::Deserialize<'de>>() {}
fn needs_as_ref<T: AsRef<str>>(_: &T) {}
fn needs_deref<T: Deref<Target = str>>(_: &T) {}
fn needs_from<T: From<String>>() {}
fn needs_try_from<T: TryFrom<String>>() {}
fn needs_eq<T: Eq>(_: &T) {}
fn needs_ord<T: Ord>(_: &T) {}
fn needs_hash<T: Hash>(_: &T) {}
