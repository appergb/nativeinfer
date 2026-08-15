use crate::EvidenceError;

use super::model::{
    CanonicalDocument, CanonicalRoot, CanonicalValue, CollectionId, ObservationState, RecordId,
};
use super::order::compare_set_elements;
use super::schema::{
    CollectionOrder, collection_order, enum_literals, record_field_names, sum_variant_fields,
};

const RESOURCE_CODE: &str = "evidence.resource_limit";
const RESOURCE_SUMMARY: &str = "evidence exceeds a schema-v1 resource limit";
const RESOURCE_POINTER: &str = "/$resource";

pub(super) fn write_canonical_value(value: &CanonicalValue<'_>) -> Result<Vec<u8>, EvidenceError> {
    let measured = count_value(value, 0, usize::MAX)?;
    let mut probe = NoopProbe;
    let plan = SortPlan::for_value(value, measured, &mut probe)?;
    let mut output = reserve_output(measured.bytes, &mut probe)?;
    let mut view_cursor = 0;
    emit_value(&mut output, value, &plan, &mut view_cursor);
    let bytes = output.finish();
    assert_eq!(
        bytes.len(),
        measured.bytes,
        "canonical value count invariant"
    );
    assert_eq!(
        view_cursor,
        plan.views.len(),
        "canonical sort-plan consumption invariant"
    );
    probe.output_completed(bytes.len());
    Ok(bytes)
}

pub(super) fn write_canonical_document(
    document: &CanonicalDocument<'_>,
) -> Result<Vec<u8>, EvidenceError> {
    let mut probe = NoopProbe;
    write_canonical_document_with_probe(document, document.root().production_limit(), &mut probe)
}

pub(super) fn write_canonical_document_with_probe<P: WriterProbe>(
    document: &CanonicalDocument<'_>,
    limit: usize,
    probe: &mut P,
) -> Result<Vec<u8>, EvidenceError> {
    let measured = count_document(document, 0, limit)?;
    let plan = SortPlan::for_document(document, measured, probe)?;
    let mut output = reserve_output(measured.bytes, probe)?;
    let mut view_cursor = 0;
    emit_document(&mut output, document, &plan, &mut view_cursor);
    let bytes = output.finish();
    assert_eq!(
        bytes.len(),
        measured.bytes,
        "canonical document count invariant"
    );
    assert_eq!(
        view_cursor,
        plan.views.len(),
        "canonical sort-plan consumption invariant"
    );
    probe.output_completed(bytes.len());
    Ok(bytes)
}

pub(super) fn count_canonical_document_with_seed(
    document: &CanonicalDocument<'_>,
    seed: usize,
    limit: usize,
) -> Result<usize, EvidenceError> {
    Ok(count_document(document, seed, limit)?.bytes)
}

fn reserve_output<P: WriterProbe>(
    exact_len: usize,
    probe: &mut P,
) -> Result<Output, EvidenceError> {
    let mut bytes = Vec::new();
    if probe.output_reserve_attempt() {
        return Err(resource_error());
    }
    bytes
        .try_reserve_exact(exact_len)
        .map_err(|_| resource_error())?;
    Ok(Output::new(bytes))
}

fn count_value(
    value: &CanonicalValue<'_>,
    seed: usize,
    limit: usize,
) -> Result<Measure, EvidenceError> {
    let mut count = ByteCount::new(seed, limit)?;
    count.add_value(value)?;
    Ok(count.measure())
}

fn count_document(
    document: &CanonicalDocument<'_>,
    seed: usize,
    limit: usize,
) -> Result<Measure, EvidenceError> {
    let (record, document_kind) = root_metadata(document.root());
    let names = record_field_names(record);
    assert_eq!(
        names.get(..2),
        Some(["schema_version", "document_kind"].as_slice()),
        "canonical root prefix invariant"
    );
    assert_eq!(
        document.fields().len(),
        names.len() - 2,
        "canonical root arity invariant"
    );

    let mut count = ByteCount::new(seed, limit)?;
    count.add(1)?;
    count.add_key(names[0])?;
    count.add(1)?;
    count.add(1)?;
    count.add_key(names[1])?;
    count.add_string(document_kind)?;
    for (name, field) in names[2..].iter().zip(document.fields().iter()) {
        count.add(1)?;
        count.add_key(name)?;
        count.add_value(field)?;
    }
    count.add(1)?;
    Ok(count.measure())
}

pub(super) trait WriterProbe {
    fn sort_reserve_attempt(&mut self) -> bool;
    fn output_reserve_attempt(&mut self) -> bool;
    fn output_completed(&mut self, len: usize);
}

pub(super) struct NoopProbe;

impl WriterProbe for NoopProbe {
    fn sort_reserve_attempt(&mut self) -> bool {
        false
    }

    fn output_reserve_attempt(&mut self) -> bool {
        false
    }

    fn output_completed(&mut self, _len: usize) {}
}

#[derive(Clone, Copy)]
struct Measure {
    bytes: usize,
    set_views: usize,
    set_elements: usize,
}

struct ByteCount {
    total: usize,
    limit: usize,
    set_views: usize,
    set_elements: usize,
}

impl ByteCount {
    fn new(seed: usize, limit: usize) -> Result<Self, EvidenceError> {
        if seed > limit {
            return Err(resource_error());
        }
        Ok(Self {
            total: seed,
            limit,
            set_views: 0,
            set_elements: 0,
        })
    }

    const fn measure(&self) -> Measure {
        Measure {
            bytes: self.total,
            set_views: self.set_views,
            set_elements: self.set_elements,
        }
    }

    fn add(&mut self, amount: usize) -> Result<(), EvidenceError> {
        let total = self.total.checked_add(amount).ok_or_else(resource_error)?;
        if total > self.limit {
            return Err(resource_error());
        }
        self.total = total;
        Ok(())
    }

    fn add_string(&mut self, value: &str) -> Result<(), EvidenceError> {
        assert_unescaped_ascii(value);
        self.add(2)?;
        self.add(value.len())
    }

    fn add_key(&mut self, key: &str) -> Result<(), EvidenceError> {
        self.add_string(key)?;
        self.add(1)
    }

    fn add_value(&mut self, value: &CanonicalValue<'_>) -> Result<(), EvidenceError> {
        match value {
            CanonicalValue::Scalar { value, .. } => self.add_string(value),
            CanonicalValue::Enumeration { kind, variant } => {
                let literal = enum_literals(*kind)
                    .get(*variant)
                    .unwrap_or_else(|| panic!("canonical enum variant invariant"));
                self.add_string(literal)
            }
            CanonicalValue::Unsigned { value, .. } => self.add(decimal_len(*value)),
            CanonicalValue::Signed(value) => {
                self.add(decimal_len(value.unsigned_abs()) + usize::from(*value < 0))
            }
            CanonicalValue::Boolean(value) => self.add(if *value { 4 } else { 5 }),
            CanonicalValue::Record { kind, fields } => {
                let names = record_field_names(*kind);
                assert_eq!(
                    fields.len(),
                    names.len(),
                    "canonical record arity invariant"
                );
                self.add(1)?;
                for (index, (name, field)) in names.iter().zip(fields.iter()).enumerate() {
                    if index != 0 {
                        self.add(1)?;
                    }
                    self.add_key(name)?;
                    self.add_value(field)?;
                }
                self.add(1)
            }
            CanonicalValue::Sum {
                kind,
                variant,
                fields,
            } => {
                let selected = sum_variant_fields(*kind)
                    .get(*variant)
                    .unwrap_or_else(|| panic!("canonical sum variant invariant"));
                assert_eq!(
                    fields.len(),
                    selected.fields.len(),
                    "canonical sum arity invariant"
                );
                self.add(1)?;
                self.add_key("kind")?;
                self.add_string(selected.kind)?;
                for (name, field) in selected.fields.iter().zip(fields.iter()) {
                    self.add(1)?;
                    self.add_key(name)?;
                    self.add_value(field)?;
                }
                self.add(1)
            }
            CanonicalValue::Observation { state, payload } => {
                let (state_literal, payload_name) = observation_fields(*state);
                self.add(1)?;
                self.add_key("state")?;
                self.add_string(state_literal)?;
                self.add(1)?;
                self.add_key(payload_name)?;
                self.add_value(payload)?;
                self.add(1)
            }
            CanonicalValue::Collection { kind, elements } => {
                if collection_order(*kind) != CollectionOrder::Preserve {
                    self.set_views = self.set_views.checked_add(1).ok_or_else(resource_error)?;
                    self.set_elements = self
                        .set_elements
                        .checked_add(elements.len())
                        .ok_or_else(resource_error)?;
                }
                self.add(1)?;
                for (index, element) in elements.iter().enumerate() {
                    if index != 0 {
                        self.add(1)?;
                    }
                    self.add_value(element)?;
                }
                self.add(1)
            }
        }
    }
}

#[derive(Clone, Copy)]
struct SortView {
    start: usize,
    end: usize,
}

struct SortPlan<'visit, 'value> {
    elements: Vec<&'visit CanonicalValue<'value>>,
    views: Vec<SortView>,
}

impl<'visit, 'value: 'visit> SortPlan<'visit, 'value> {
    fn for_document<P: WriterProbe>(
        document: &'visit CanonicalDocument<'value>,
        measured: Measure,
        probe: &mut P,
    ) -> Result<Self, EvidenceError> {
        let mut plan = Self::with_measure(measured, probe)?;
        for field in document.fields().iter() {
            plan.prepare_value(field);
        }
        plan.assert_complete(measured);
        Ok(plan)
    }

    fn for_value<P: WriterProbe>(
        value: &'visit CanonicalValue<'value>,
        measured: Measure,
        probe: &mut P,
    ) -> Result<Self, EvidenceError> {
        let mut plan = Self::with_measure(measured, probe)?;
        plan.prepare_value(value);
        plan.assert_complete(measured);
        Ok(plan)
    }

    fn with_measure<P: WriterProbe>(
        measured: Measure,
        probe: &mut P,
    ) -> Result<Self, EvidenceError> {
        let mut elements = Vec::new();
        if probe.sort_reserve_attempt() {
            return Err(resource_error());
        }
        elements
            .try_reserve_exact(measured.set_elements)
            .map_err(|_| resource_error())?;

        let mut views = Vec::new();
        if probe.sort_reserve_attempt() {
            return Err(resource_error());
        }
        views
            .try_reserve_exact(measured.set_views)
            .map_err(|_| resource_error())?;

        Ok(Self { elements, views })
    }

    fn prepare_value(&mut self, value: &'visit CanonicalValue<'value>) {
        match value {
            CanonicalValue::Record { fields, .. } | CanonicalValue::Sum { fields, .. } => {
                for field in fields.iter() {
                    self.prepare_value(field);
                }
            }
            CanonicalValue::Observation { payload, .. } => self.prepare_value(payload),
            CanonicalValue::Collection { kind, elements }
                if collection_order(*kind) == CollectionOrder::Preserve =>
            {
                for element in elements.iter() {
                    self.prepare_value(element);
                }
            }
            CanonicalValue::Collection { kind, elements } => {
                self.prepare_set(*kind, elements);
            }
            CanonicalValue::Scalar { .. }
            | CanonicalValue::Enumeration { .. }
            | CanonicalValue::Unsigned { .. }
            | CanonicalValue::Signed(_)
            | CanonicalValue::Boolean(_) => {}
        }
    }

    fn prepare_set(&mut self, kind: CollectionId, elements: &'visit [CanonicalValue<'value>]) {
        let start = self.elements.len();
        assert!(
            elements.len() <= self.elements.capacity() - start,
            "canonical sort-plan element capacity invariant"
        );
        self.elements.extend(elements.iter());
        let end = self.elements.len();
        self.elements[start..end]
            .sort_unstable_by(|left, right| compare_set_elements(kind, left, right));
        assert!(
            self.views.len() < self.views.capacity(),
            "canonical sort-plan view capacity invariant"
        );
        self.views.push(SortView { start, end });
        for index in start..end {
            let element = self.elements[index];
            self.prepare_value(element);
        }
    }

    fn assert_complete(&self, measured: Measure) {
        assert_eq!(
            self.elements.len(),
            measured.set_elements,
            "canonical sort-plan element count invariant"
        );
        assert_eq!(
            self.views.len(),
            measured.set_views,
            "canonical sort-plan view count invariant"
        );
    }
}

struct Output {
    bytes: Vec<u8>,
}

impl Output {
    const fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    fn push(&mut self, byte: u8) {
        self.assert_remaining(1);
        self.bytes.push(byte);
    }

    fn extend(&mut self, bytes: &[u8]) {
        self.assert_remaining(bytes.len());
        self.bytes.extend_from_slice(bytes);
    }

    fn assert_remaining(&self, additional: usize) {
        assert!(
            additional <= self.bytes.capacity() - self.bytes.len(),
            "canonical output capacity invariant"
        );
    }

    fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

fn emit_document<'visit, 'value: 'visit>(
    output: &mut Output,
    document: &'visit CanonicalDocument<'value>,
    plan: &SortPlan<'visit, 'value>,
    view_cursor: &mut usize,
) {
    let (record, document_kind) = root_metadata(document.root());
    let names = record_field_names(record);
    assert_eq!(
        document.fields().len(),
        names.len() - 2,
        "canonical root arity invariant"
    );

    output.push(b'{');
    emit_key(output, names[0]);
    output.push(b'1');
    output.push(b',');
    emit_key(output, names[1]);
    emit_string(output, document_kind);
    for (name, field) in names[2..].iter().zip(document.fields().iter()) {
        output.push(b',');
        emit_key(output, name);
        emit_value(output, field, plan, view_cursor);
    }
    output.push(b'}');
}

fn emit_value<'visit, 'value: 'visit>(
    output: &mut Output,
    value: &'visit CanonicalValue<'value>,
    plan: &SortPlan<'visit, 'value>,
    view_cursor: &mut usize,
) {
    match value {
        CanonicalValue::Scalar { value, .. } => emit_string(output, value),
        CanonicalValue::Enumeration { kind, variant } => {
            let literal = enum_literals(*kind)
                .get(*variant)
                .unwrap_or_else(|| panic!("canonical enum variant invariant"));
            emit_string(output, literal);
        }
        CanonicalValue::Unsigned { value, .. } => emit_unsigned(output, *value),
        CanonicalValue::Signed(value) => emit_signed(output, *value),
        CanonicalValue::Boolean(value) => {
            output.extend(if *value { b"true" } else { b"false" });
        }
        CanonicalValue::Record { kind, fields } => {
            let names = record_field_names(*kind);
            assert_eq!(
                fields.len(),
                names.len(),
                "canonical record arity invariant"
            );
            output.push(b'{');
            for (index, (name, field)) in names.iter().zip(fields.iter()).enumerate() {
                if index != 0 {
                    output.push(b',');
                }
                emit_key(output, name);
                emit_value(output, field, plan, view_cursor);
            }
            output.push(b'}');
        }
        CanonicalValue::Sum {
            kind,
            variant,
            fields,
        } => {
            let selected = sum_variant_fields(*kind)
                .get(*variant)
                .unwrap_or_else(|| panic!("canonical sum variant invariant"));
            assert_eq!(
                fields.len(),
                selected.fields.len(),
                "canonical sum arity invariant"
            );
            output.push(b'{');
            emit_key(output, "kind");
            emit_string(output, selected.kind);
            for (name, field) in selected.fields.iter().zip(fields.iter()) {
                output.push(b',');
                emit_key(output, name);
                emit_value(output, field, plan, view_cursor);
            }
            output.push(b'}');
        }
        CanonicalValue::Observation { state, payload } => {
            let (state_literal, payload_name) = observation_fields(*state);
            output.push(b'{');
            emit_key(output, "state");
            emit_string(output, state_literal);
            output.push(b',');
            emit_key(output, payload_name);
            emit_value(output, payload, plan, view_cursor);
            output.push(b'}');
        }
        CanonicalValue::Collection { kind, elements }
            if collection_order(*kind) == CollectionOrder::Preserve =>
        {
            output.push(b'[');
            for (index, element) in elements.iter().enumerate() {
                if index != 0 {
                    output.push(b',');
                }
                emit_value(output, element, plan, view_cursor);
            }
            output.push(b']');
        }
        CanonicalValue::Collection { .. } => {
            let view = *plan
                .views
                .get(*view_cursor)
                .unwrap_or_else(|| panic!("canonical sort-plan view invariant"));
            *view_cursor += 1;
            output.push(b'[');
            for (index, element) in plan.elements[view.start..view.end].iter().enumerate() {
                if index != 0 {
                    output.push(b',');
                }
                emit_value(output, element, plan, view_cursor);
            }
            output.push(b']');
        }
    }
}

fn emit_key(output: &mut Output, key: &str) {
    emit_string(output, key);
    output.push(b':');
}

fn emit_string(output: &mut Output, value: &str) {
    assert_unescaped_ascii(value);
    output.push(b'"');
    output.extend(value.as_bytes());
    output.push(b'"');
}

fn emit_unsigned(output: &mut Output, mut value: u64) {
    let mut digits = [0_u8; 20];
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    output.extend(&digits[start..]);
}

fn emit_signed(output: &mut Output, value: i64) {
    if value < 0 {
        output.push(b'-');
    }
    emit_unsigned(output, value.unsigned_abs());
}

fn decimal_len(mut value: u64) -> usize {
    let mut len = 1;
    while value >= 10 {
        value /= 10;
        len += 1;
    }
    len
}

const fn root_metadata(root: CanonicalRoot) -> (RecordId, &'static str) {
    match root {
        CanonicalRoot::Fixture => (RecordId::FixtureDocument, "fixture"),
        CanonicalRoot::ExpectedPolicy => (RecordId::ExpectedPolicyDocument, "expected_policy"),
        CanonicalRoot::Run => (RecordId::RunDocument, "run"),
        CanonicalRoot::IndexEntry => (RecordId::IndexEntryDocument, "index_entry"),
    }
}

const fn observation_fields(state: ObservationState) -> (&'static str, &'static str) {
    match state {
        ObservationState::Observed => ("observed", "value"),
        ObservationState::NotAttempted => ("not_attempted", "reason"),
        ObservationState::Unavailable => ("unavailable", "reason"),
    }
}

fn assert_unescaped_ascii(value: &str) {
    assert!(
        value.is_ascii()
            && value
                .bytes()
                .all(|byte| byte >= b' ' && !matches!(byte, b'"' | b'\\')),
        "canonical string invariant"
    );
}

const fn resource_error() -> EvidenceError {
    EvidenceError::fixed(RESOURCE_CODE, RESOURCE_SUMMARY, RESOURCE_POINTER)
}
