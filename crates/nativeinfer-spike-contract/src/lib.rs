#![forbid(unsafe_code)]

//! Experimental, workspace-private Phase 2 ASR evidence contract.

mod error;
mod limits;
mod primitives;

pub use error::EvidenceError;
pub use primitives::{
    AttemptNumber, EvidenceArtifactStorageKey, ExitCode, ImmutableRevision, JsonSafeU64,
    LanguageTag, OpaqueId, PortablePathSegmentId, PortableRelativeRef, PrimitiveBuildError,
    SafeReferenceId, SafeToken, Sha256Digest, SignalNumber, UnixMillis,
};
