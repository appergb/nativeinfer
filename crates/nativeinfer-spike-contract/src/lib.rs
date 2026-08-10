#![forbid(unsafe_code)]

//! Experimental, workspace-private Phase 2 ASR evidence contract.

mod document;
mod error;
mod limits;
mod primitives;
#[allow(
    dead_code,
    reason = "crate-private Task 3 wire audit consumed by Task 5"
)]
mod wire;

pub use document::*;
pub use error::EvidenceError;
pub use primitives::{
    AttemptNumber, EvidenceArtifactStorageKey, ExitCode, ImmutableRevision, JsonSafeU64,
    LanguageTag, OpaqueId, PortablePathSegmentId, PortableRelativeRef, PrimitiveBuildError,
    SafeReferenceId, SafeToken, Sha256Digest, SignalNumber, UnixMillis,
};
