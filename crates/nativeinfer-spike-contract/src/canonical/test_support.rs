use super::{CanonicalDocument, CanonicalSha256, CanonicalValue};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct AllocationProbe {
    sort_reserves: usize,
    output_reserves: usize,
    output_prefix_len: usize,
    hash_calls: usize,
    fail_sort_reserve_at: Option<usize>,
    fail_output_reserve: bool,
}

impl AllocationProbe {
    pub(super) const fn failing_sort_reserve(at: usize) -> Self {
        let mut probe = Self::default_probe();
        probe.fail_sort_reserve_at = Some(at);
        probe
    }

    pub(super) const fn failing_output_reserve() -> Self {
        let mut probe = Self::default_probe();
        probe.fail_output_reserve = true;
        probe
    }

    const fn default_probe() -> Self {
        Self {
            sort_reserves: 0,
            output_reserves: 0,
            output_prefix_len: 0,
            hash_calls: 0,
            fail_sort_reserve_at: None,
            fail_output_reserve: false,
        }
    }

    pub(super) const fn sort_reserves(&self) -> usize {
        self.sort_reserves
    }

    pub(super) const fn output_reserves(&self) -> usize {
        self.output_reserves
    }

    pub(super) const fn output_prefix_len(&self) -> usize {
        self.output_prefix_len
    }

    pub(super) const fn hash_calls(&self) -> usize {
        self.hash_calls
    }
}

impl super::writer::WriterProbe for AllocationProbe {
    fn sort_reserve_attempt(&mut self) -> bool {
        self.sort_reserves += 1;
        self.fail_sort_reserve_at == Some(self.sort_reserves)
    }

    fn output_reserve_attempt(&mut self) -> bool {
        self.output_reserves += 1;
        self.fail_output_reserve
    }

    fn output_completed(&mut self, len: usize) {
        self.output_prefix_len = len;
    }
}

impl super::hash::HashProbe for AllocationProbe {
    fn hash_completed(&mut self) {
        self.hash_calls += 1;
    }
}

pub(super) fn write_canonical_value_for_test(
    value: &CanonicalValue<'_>,
) -> Result<Vec<u8>, crate::EvidenceError> {
    super::writer::write_canonical_value(value)
}

pub(super) fn write_canonical_document(
    document: &CanonicalDocument<'_>,
) -> Result<Vec<u8>, crate::EvidenceError> {
    super::writer::write_canonical_document(document)
}

pub(super) fn write_canonical_document_with_limit(
    document: &CanonicalDocument<'_>,
    limit: usize,
    probe: &mut AllocationProbe,
) -> Result<Vec<u8>, crate::EvidenceError> {
    super::writer::write_canonical_document_with_probe(document, limit, probe)
}

pub(super) fn count_canonical_document_with_seed(
    document: &CanonicalDocument<'_>,
    seed: usize,
    limit: usize,
    _probe: &mut AllocationProbe,
) -> Result<usize, crate::EvidenceError> {
    super::writer::count_canonical_document_with_seed(document, seed, limit)
}

pub(super) fn compare_canonical_document(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
) -> Result<(), crate::EvidenceError> {
    super::hash::compare_canonical_document(document, bytes)
}

pub(super) fn sha256_canonical_document(
    document: &CanonicalDocument<'_>,
) -> Result<CanonicalSha256, crate::EvidenceError> {
    super::hash::sha256_canonical_document(document)
}

pub(super) fn sha256_exact_canonical_document(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
) -> Result<CanonicalSha256, crate::EvidenceError> {
    super::hash::sha256_exact_canonical_document(document, bytes)
}

pub(super) fn sha256_canonical_document_with_limit(
    document: &CanonicalDocument<'_>,
    limit: usize,
    probe: &mut AllocationProbe,
) -> Result<CanonicalSha256, crate::EvidenceError> {
    super::hash::sha256_canonical_document_with_probe(document, limit, probe)
}

pub(super) fn sha256_exact_canonical_document_with_limit(
    document: &CanonicalDocument<'_>,
    bytes: &[u8],
    limit: usize,
    probe: &mut AllocationProbe,
) -> Result<CanonicalSha256, crate::EvidenceError> {
    super::hash::sha256_exact_canonical_document_with_probe(document, bytes, limit, probe)
}
