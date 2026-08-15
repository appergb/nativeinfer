use crate::EvidenceError;
use sha2::{Digest, Sha256};

use super::{
    model::CanonicalDocument,
    writer::{self, WriterProbe},
};

const NONCANONICAL_CODE: &str = "evidence.noncanonical_json";
const NONCANONICAL_SUMMARY: &str = "evidence JSON bytes are not canonical";
const NONCANONICAL_POINTER: &str = "/";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct CanonicalSha256([u8; 32]);

impl CanonicalSha256 {
    pub(super) const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

pub(super) trait HashProbe: WriterProbe {
    fn hash_completed(&mut self);
}

impl HashProbe for writer::NoopProbe {
    fn hash_completed(&mut self) {}
}

pub(super) fn compare_canonical_document(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
) -> Result<(), EvidenceError> {
    let mut probe = writer::NoopProbe;
    compare_canonical_document_with_probe(
        document,
        bytes,
        document.root().production_limit(),
        &mut probe,
    )
}

pub(super) fn compare_canonical_document_with_probe<P: WriterProbe>(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
    limit: usize,
    probe: &mut P,
) -> Result<(), EvidenceError> {
    let canonical = writer::write_canonical_document_with_probe(document, limit, probe)?;
    if canonical == bytes {
        Ok(())
    } else {
        Err(noncanonical_error())
    }
}

pub(super) fn sha256_canonical_document(
    document: &CanonicalDocument<'_>,
) -> Result<CanonicalSha256, EvidenceError> {
    let mut probe = writer::NoopProbe;
    sha256_canonical_document_with_probe(document, document.root().production_limit(), &mut probe)
}

pub(super) fn sha256_exact_canonical_document(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
) -> Result<CanonicalSha256, EvidenceError> {
    let mut probe = writer::NoopProbe;
    sha256_exact_canonical_document_with_probe(
        document,
        bytes,
        document.root().production_limit(),
        &mut probe,
    )
}

pub(super) fn sha256_canonical_document_with_probe<P: HashProbe>(
    document: &CanonicalDocument<'_>,
    limit: usize,
    probe: &mut P,
) -> Result<CanonicalSha256, EvidenceError> {
    let canonical = writer::write_canonical_document_with_probe(document, limit, probe)?;
    Ok(sha256_bytes(&canonical, probe))
}

pub(super) fn sha256_exact_canonical_document_with_probe<P: HashProbe>(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
    limit: usize,
    probe: &mut P,
) -> Result<CanonicalSha256, EvidenceError> {
    compare_canonical_document_with_probe(document, bytes, limit, probe)?;
    Ok(sha256_bytes(bytes, probe))
}

fn sha256_bytes<P: HashProbe>(bytes: &[u8], probe: &mut P) -> CanonicalSha256 {
    probe.hash_completed();
    let digest = Sha256::digest(bytes);
    let mut output = [0_u8; 32];
    output.copy_from_slice(&digest);
    CanonicalSha256(output)
}

const fn noncanonical_error() -> EvidenceError {
    EvidenceError::fixed(
        NONCANONICAL_CODE,
        NONCANONICAL_SUMMARY,
        NONCANONICAL_POINTER,
    )
}
