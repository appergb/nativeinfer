use std::{cell::Cell, collections::HashSet};

use crate::{
    EvidenceError,
    limits::wire::{
        MAX_ACCELERATORS, MAX_ACQUISITION_TOOLCHAINS, MAX_BUILD_RECIPE_OPTIONS,
        MAX_COMPONENT_ARTIFACTS, MAX_ENVIRONMENT_MEMORY_POOLS, MAX_EXECUTION_LEGS,
        MAX_FIXTURE_DOCUMENT_RAW_BYTES, MAX_INDEX_DOCUMENT_RAW_BYTES, MAX_INVOCATION_OPTIONS,
        MAX_LANGUAGE_TAGS, MAX_LIFECYCLE_ITERATION_SAMPLES, MAX_MEMORY_POOL_ACCELERATOR_IDS,
        MAX_POLICY_DOCUMENT_RAW_BYTES, MAX_RECIPE_INPUT_DIGESTS, MAX_RUN_COMPONENT_ACQUISITIONS,
        MAX_RUN_DOCUMENT_RAW_BYTES, MAX_RUN_EVIDENCE_ARTIFACTS, MAX_RUN_INVOCATIONS,
        MAX_RUN_SCENARIOS, MAX_RUN_SUBJECTS, MAX_SELECTED_EXECUTION_ARTIFACTS,
        MAX_SOURCE_ARTIFACTS, MAX_SUBJECT_SOURCES, MAX_WIRE_ARRAY_ITEMS, MAX_WIRE_DEPTH,
        MAX_WIRE_ENCODED_STRING_BYTES, MAX_WIRE_NODES, MAX_WIRE_NUMBER_BYTES,
        MAX_WIRE_OBJECT_MEMBERS, MIN_ACCELERATORS, MIN_ACQUISITION_TOOLCHAINS,
        MIN_BUILD_RECIPE_OPTIONS, MIN_COMPONENT_ARTIFACTS, MIN_ENVIRONMENT_MEMORY_POOLS,
        MIN_EXECUTION_LEGS, MIN_INVOCATION_OPTIONS, MIN_LANGUAGE_TAGS,
        MIN_LIFECYCLE_ITERATION_SAMPLES, MIN_MEMORY_POOL_ACCELERATOR_IDS, MIN_RECIPE_INPUT_DIGESTS,
        MIN_RUN_COMPONENT_ACQUISITIONS, MIN_RUN_EVIDENCE_ARTIFACTS, MIN_RUN_INVOCATIONS,
        MIN_RUN_SCENARIOS, MIN_RUN_SUBJECTS, MIN_SELECTED_EXECUTION_ARTIFACTS,
        MIN_SOURCE_ARTIFACTS, MIN_SUBJECT_SOURCES,
    },
};

const RESOURCE_CODE: &str = "evidence.resource_limit";
const RESOURCE_SUMMARY: &str = "evidence exceeds a schema-v1 resource limit";
const INVALID_JSON_CODE: &str = "evidence.invalid_json";
const INVALID_JSON_SUMMARY: &str = "evidence JSON is invalid";

const PROHIBITED_FIELDS: &[&str] = &[
    "pass",
    "fail",
    "threshold",
    "verdict",
    "supported",
    "certified",
    "production_ready",
    "raw_command",
    "raw_arguments",
    "environment_variable",
    "environment_variables",
    "environment_value",
    "raw_log",
    "transcript",
    "prompt",
    "message",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ExpectedRoot {
    Fixture,
    ExpectedPolicy,
    Run,
    IndexEntry,
}

impl ExpectedRoot {
    const fn raw_limit(self) -> usize {
        match self {
            Self::Fixture => MAX_FIXTURE_DOCUMENT_RAW_BYTES,
            Self::ExpectedPolicy => MAX_POLICY_DOCUMENT_RAW_BYTES,
            Self::Run => MAX_RUN_DOCUMENT_RAW_BYTES,
            Self::IndexEntry => MAX_INDEX_DOCUMENT_RAW_BYTES,
        }
    }

    const fn document_kind(self) -> &'static str {
        match self {
            Self::Fixture => "fixture",
            Self::ExpectedPolicy => "expected_policy",
            Self::Run => "run",
            Self::IndexEntry => "index_entry",
        }
    }

    const fn root_type(self) -> TypeId {
        match self {
            Self::Fixture => TypeId::FixtureDocument,
            Self::ExpectedPolicy => TypeId::ExpectedPolicyDocument,
            Self::Run => TypeId::RunDocument,
            Self::IndexEntry => TypeId::IndexEntryDocument,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WireAllocationSite {
    WireStack,
    DecodedKey,
    KeyTable,
    AstObject,
    AstArray,
    DecodedValue,
    ValidationCoordinate,
}

impl WireAllocationSite {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 7] = [
        Self::WireStack,
        Self::DecodedKey,
        Self::KeyTable,
        Self::AstObject,
        Self::AstArray,
        Self::DecodedValue,
        Self::ValidationCoordinate,
    ];
}

pub(crate) struct Preflight;

pub(crate) enum AuditedDocumentCandidate {
    Fixture(FixtureCandidate),
    ExpectedPolicy(ExpectedPolicyCandidate),
    Run(RunCandidate),
    IndexEntry(IndexEntryCandidate),
}

pub(crate) struct FixtureCandidate {
    tree: TypedTree,
}

pub(crate) struct ExpectedPolicyCandidate {
    tree: TypedTree,
}

pub(crate) struct RunCandidate {
    tree: TypedTree,
}

pub(crate) struct IndexEntryCandidate {
    tree: TypedTree,
}

struct TypedTree {
    root: AstValue,
}

pub(crate) fn bounded_preflight(input: &[u8]) -> Result<Preflight, EvidenceError> {
    let mut parser = Parser::new(input, None, false, true);
    let _ = parser.parse_document()?;
    Ok(Preflight)
}

pub(crate) fn audit_fixture_wire(input: &[u8]) -> Result<AuditedDocumentCandidate, EvidenceError> {
    audit_wire(ExpectedRoot::Fixture, input)
}

pub(crate) fn audit_policy_wire(input: &[u8]) -> Result<AuditedDocumentCandidate, EvidenceError> {
    audit_wire(ExpectedRoot::ExpectedPolicy, input)
}

pub(crate) fn audit_run_wire(input: &[u8]) -> Result<AuditedDocumentCandidate, EvidenceError> {
    audit_wire(ExpectedRoot::Run, input)
}

pub(crate) fn audit_index_wire(input: &[u8]) -> Result<AuditedDocumentCandidate, EvidenceError> {
    audit_wire(ExpectedRoot::IndexEntry, input)
}

fn audit_wire(
    expected: ExpectedRoot,
    input: &[u8],
) -> Result<AuditedDocumentCandidate, EvidenceError> {
    if input.len() > expected.raw_limit() {
        return Err(resource_error());
    }
    spy_post_s0();

    let mut preflight = Parser::new(input, Some(expected), false, true);
    let _ = preflight.parse_document()?;

    let mut retained = Parser::new(input, Some(expected), true, true);
    let root = retained.parse_document()?;
    spy_parser();
    validate_root(expected, &root)?;
    materialize_type(expected.root_type(), &root);
    let tree = TypedTree { root };

    Ok(match expected {
        ExpectedRoot::Fixture => AuditedDocumentCandidate::Fixture(FixtureCandidate { tree }),
        ExpectedRoot::ExpectedPolicy => {
            AuditedDocumentCandidate::ExpectedPolicy(ExpectedPolicyCandidate { tree })
        }
        ExpectedRoot::Run => AuditedDocumentCandidate::Run(RunCandidate { tree }),
        ExpectedRoot::IndexEntry => {
            AuditedDocumentCandidate::IndexEntry(IndexEntryCandidate { tree })
        }
    })
}

fn resource_error() -> EvidenceError {
    EvidenceError::fixed(RESOURCE_CODE, RESOURCE_SUMMARY, "/$resource")
}

fn invalid_json(pointer: &'static str) -> EvidenceError {
    EvidenceError::fixed(INVALID_JSON_CODE, INVALID_JSON_SUMMARY, pointer)
}

fn reserve_vec<T>(
    values: &mut Vec<T>,
    additional: usize,
    site: WireAllocationSite,
) -> Result<usize, EvidenceError> {
    if allocation_should_fail(site) {
        return Err(resource_error());
    }
    values
        .try_reserve(additional)
        .map_err(|_| resource_error())?;
    Ok(values.capacity())
}

fn reserve_string(
    value: &mut String,
    additional: usize,
    site: WireAllocationSite,
) -> Result<usize, EvidenceError> {
    if allocation_should_fail(site) {
        return Err(resource_error());
    }
    value
        .try_reserve(additional)
        .map_err(|_| resource_error())?;
    Ok(value.capacity())
}

fn push_vec<T>(
    values: &mut Vec<T>,
    value: T,
    site: WireAllocationSite,
) -> Result<(), EvidenceError> {
    let capacity_after_reserve = reserve_vec(values, 1, site)?;
    values.push(value);
    record_allocation_event(site, "push", 1, capacity_after_reserve, values.capacity());
    Ok(())
}

fn push_string(
    output: &mut String,
    value: &str,
    site: WireAllocationSite,
) -> Result<(), EvidenceError> {
    let capacity_after_reserve = reserve_string(output, value.len(), site)?;
    output.push_str(value);
    record_allocation_event(
        site,
        "push_str",
        value.len(),
        capacity_after_reserve,
        output.capacity(),
    );
    Ok(())
}

fn insert_key(keys: &mut HashSet<String>, key: String) -> Result<bool, EvidenceError> {
    if allocation_should_fail(WireAllocationSite::KeyTable) {
        return Err(resource_error());
    }
    keys.try_reserve(1).map_err(|_| resource_error())?;
    let capacity_after_reserve = keys.capacity();
    let inserted = keys.insert(key);
    record_allocation_event(
        WireAllocationSite::KeyTable,
        "insert",
        1,
        capacity_after_reserve,
        keys.capacity(),
    );
    Ok(inserted)
}

fn record_string_write(
    site: WireAllocationSite,
    requested: usize,
    capacity_after_reserve: usize,
    output: &String,
) {
    record_allocation_event(
        site,
        "decode",
        requested,
        capacity_after_reserve,
        output.capacity(),
    );
}

#[cfg(not(test))]
fn allocation_should_fail(_: WireAllocationSite) -> bool {
    false
}

#[cfg(test)]
fn allocation_should_fail(site: WireAllocationSite) -> bool {
    test_support::allocation_should_fail(site)
}

#[cfg(not(test))]
fn record_allocation_event(_: WireAllocationSite, _: &'static str, _: usize, _: usize, _: usize) {}

#[cfg(test)]
fn record_allocation_event(
    site: WireAllocationSite,
    operation: &'static str,
    requested: usize,
    capacity_after_reserve: usize,
    capacity_after_write: usize,
) {
    test_support::record_allocation_event(test_support::AllocationEvent {
        site,
        operation,
        requested,
        capacity_after_reserve,
        capacity_after_write,
    });
}

enum AstValue {
    Object(Vec<AstMember>, Cell<Option<TypedMark>>),
    Array(Vec<AstValue>, Cell<Option<TypedMark>>),
    String(String, Cell<Option<TypedMark>>),
    Number(String, Cell<Option<TypedMark>>),
    Bool(Cell<Option<TypedMark>>),
    Null(Cell<Option<TypedMark>>),
}

struct AstMember {
    key: String,
    value: AstValue,
    rank: Cell<Option<usize>>,
}

struct Parser<'a> {
    input: &'a [u8],
    position: usize,
    nodes: usize,
    depth: usize,
    expected: Option<ExpectedRoot>,
    retain: bool,
    reject_duplicates: bool,
    path: Vec<PathPart>,
    schema_frames: Vec<SchemaFrame>,
    next_schema: Option<ValueKind>,
    next_schema_proven: bool,
    error_path_len: usize,
    duplicate_seen: bool,
}

#[derive(Clone, Copy)]
enum PathPart {
    Field(&'static str),
    Index(usize),
}

struct SchemaFrame {
    kind: SchemaFrameKind,
    self_path_len: usize,
    owner_path_len: usize,
    own_schema_matched: bool,
    ancestors_matched: bool,
    pending_resources: Vec<PendingResource>,
}

struct PendingResource {
    path: [PathPart; MAX_WIRE_DEPTH],
    path_len: usize,
    maximum: usize,
}

impl PendingResource {
    fn new(path: &[PathPart], maximum: usize) -> Result<Self, EvidenceError> {
        if path.len() > MAX_WIRE_DEPTH {
            return Err(resource_error());
        }
        let mut stored = [PathPart::Index(0); MAX_WIRE_DEPTH];
        stored[..path.len()].copy_from_slice(path);
        Ok(Self {
            path: stored,
            path_len: path.len(),
            maximum,
        })
    }

    fn path(&self) -> &[PathPart] {
        &self.path[..self.path_len]
    }

    fn error(&self) -> EvidenceError {
        resource_error_for_path(self.path())
    }

    fn direct_field(&self, owner_path_len: usize) -> Option<&'static str> {
        match self.path().get(owner_path_len) {
            Some(PathPart::Field(field)) => Some(*field),
            _ => None,
        }
    }

    fn applies_to_variant(&self, owner_path_len: usize, variant: &VariantSpec) -> bool {
        let Some(name) = self.direct_field(owner_path_len) else {
            return false;
        };
        variant.fields.iter().any(|field| {
            field.name == name
                && match field.kind {
                    ValueKind::Array { maximum, .. } => maximum == self.maximum,
                    _ => true,
                }
        })
    }
}

impl SchemaFrame {
    fn is_fully_matched(&self) -> bool {
        self.own_schema_matched && self.ancestors_matched
    }
}

enum SchemaFrameKind {
    Unknown,
    Root {
        expected: ExpectedRoot,
        schema_version_valid: bool,
        document_kind_valid: bool,
    },
    Record(TypeId),
    Sum {
        variants: &'static [VariantSpec],
        selected: Option<&'static VariantSpec>,
    },
    Observation {
        element: AtomKind,
        payload: Option<(&'static str, AtomKind)>,
    },
}

impl<'a> Parser<'a> {
    fn new(
        input: &'a [u8],
        expected: Option<ExpectedRoot>,
        retain: bool,
        reject_duplicates: bool,
    ) -> Self {
        let next_schema = expected.map(|root| ValueKind::Atom(AtomKind::Type(root.root_type())));
        Self {
            input,
            position: 0,
            nodes: 0,
            depth: 0,
            expected,
            retain,
            reject_duplicates,
            path: Vec::new(),
            schema_frames: Vec::new(),
            next_schema,
            next_schema_proven: false,
            error_path_len: 0,
            duplicate_seen: false,
        }
    }

    fn parse_document(&mut self) -> Result<AstValue, EvidenceError> {
        spy_tokenizer();
        self.skip_whitespace();
        let value = self.parse_value()?;
        self.skip_whitespace();
        if self.position != self.input.len() {
            return Err(invalid_json("/"));
        }
        Ok(value)
    }

    fn parse_value(&mut self) -> Result<AstValue, EvidenceError> {
        let byte = self.peek().ok_or_else(|| invalid_json("/"))?;
        self.bump_node()?;
        let schema = self.next_schema.take();
        let schema_proven = std::mem::replace(&mut self.next_schema_proven, false);
        match byte {
            b'{' => self.parse_object(schema, schema_proven),
            b'[' => self.parse_array(schema, schema_proven),
            b'"' => self
                .parse_string(false)
                .map(|value| AstValue::String(value, Cell::new(None))),
            b'-' | b'0'..=b'9' => self
                .parse_number()
                .map(|value| AstValue::Number(value, Cell::new(None))),
            b't' => {
                self.parse_literal(b"true")?;
                Ok(AstValue::Bool(Cell::new(None)))
            }
            b'f' => {
                self.parse_literal(b"false")?;
                Ok(AstValue::Bool(Cell::new(None)))
            }
            b'n' => {
                self.parse_literal(b"null")?;
                Ok(AstValue::Null(Cell::new(None)))
            }
            _ => Err(invalid_json("/")),
        }
    }

    fn parse_object(
        &mut self,
        schema: Option<ValueKind>,
        schema_proven: bool,
    ) -> Result<AstValue, EvidenceError> {
        self.enter_container()?;
        let frame = self.schema_frame(schema, schema_proven);
        push_vec(
            &mut self.schema_frames,
            frame,
            WireAllocationSite::WireStack,
        )?;
        self.position += 1;
        self.skip_whitespace();
        let mut members = Vec::new();
        let mut keys = HashSet::<String>::new();
        if self.consume(b'}') {
            if let Some(error) = self.finish_schema_frame()? {
                self.leave_container();
                return Err(error);
            }
            self.leave_container();
            return Ok(AstValue::Object(members, Cell::new(None)));
        }

        let mut member_count = 0_usize;
        loop {
            if self.peek().is_none() {
                self.leave_container();
                return Err(invalid_json("/"));
            }
            if member_count >= MAX_WIRE_OBJECT_MEMBERS {
                self.leave_container();
                return Err(self.object_resource_error());
            }
            member_count = member_count.checked_add(1).ok_or_else(resource_error)?;
            self.bump_node()?;
            self.error_path_len = self.current_owner_path_len();
            if self.peek() != Some(b'"') {
                self.leave_container();
                return Err(invalid_json("/"));
            }
            let key = self.parse_string(true)?;

            let mut duplicate_key = String::new();
            push_string(&mut duplicate_key, &key, WireAllocationSite::DecodedKey)?;
            if !insert_key(&mut keys, duplicate_key)? {
                self.duplicate_seen = true;
                if self.reject_duplicates {
                    self.leave_container();
                    return Err(self.duplicate_error());
                }
            }

            self.skip_whitespace();
            if !self.consume(b':') {
                self.leave_container();
                return Err(invalid_json("/"));
            }
            self.skip_whitespace();
            let child_schema = self.schema_child(&key);
            let previous_error_path_len = self.error_path_len;
            let pushed_path = if let Some((field, kind, proven)) = child_schema {
                push_vec(
                    &mut self.path,
                    PathPart::Field(field),
                    WireAllocationSite::WireStack,
                )?;
                self.next_schema = Some(kind);
                self.next_schema_proven = proven;
                self.error_path_len = if proven {
                    self.path.len()
                } else {
                    self.current_owner_path_len()
                };
                true
            } else {
                self.next_schema = None;
                self.next_schema_proven = false;
                self.error_path_len = self.current_owner_path_len();
                false
            };
            let value = self.parse_value()?;
            if let Some(error) = self.update_schema_after_value(&key, &value) {
                self.leave_container();
                return Err(error);
            }
            if pushed_path {
                self.path.pop();
            }
            self.error_path_len = previous_error_path_len;
            if self.retain {
                push_vec(
                    &mut members,
                    AstMember {
                        key,
                        value,
                        rank: Cell::new(None),
                    },
                    WireAllocationSite::AstObject,
                )?;
                spy_ast_allocation();
            }
            self.skip_whitespace();
            if self.consume(b'}') {
                if let Some(error) = self.finish_schema_frame()? {
                    self.leave_container();
                    return Err(error);
                }
                self.leave_container();
                return Ok(AstValue::Object(members, Cell::new(None)));
            }
            if !self.consume(b',') {
                self.leave_container();
                return Err(invalid_json("/"));
            }
            self.skip_whitespace();
            if self.peek().is_none_or(|byte| matches!(byte, b'}' | b']')) {
                self.leave_container();
                return Err(invalid_json("/"));
            }
        }
    }

    fn parse_array(
        &mut self,
        schema: Option<ValueKind>,
        schema_proven: bool,
    ) -> Result<AstValue, EvidenceError> {
        self.enter_container()?;
        let array_path_len = self.error_path_len;
        let exact_array_path_len = self.path.len();
        let element_schema = match schema {
            Some(ValueKind::Array { element, .. }) => Some(ValueKind::Atom(element)),
            _ => None,
        };
        self.position += 1;
        self.skip_whitespace();
        let mut values = Vec::new();
        if self.consume(b']') {
            self.leave_container();
            return Ok(AstValue::Array(values, Cell::new(None)));
        }

        let maximum = match schema {
            Some(ValueKind::Array { maximum, .. }) => maximum,
            _ => MAX_WIRE_ARRAY_ITEMS,
        };
        let mut count = 0_usize;
        let mut recorded_schema_limit = false;
        loop {
            if count >= MAX_WIRE_ARRAY_ITEMS {
                self.leave_container();
                return Err(self.resource_error_for_path_len(array_path_len));
            }
            if count >= maximum && !recorded_schema_limit {
                if schema_proven {
                    self.leave_container();
                    return Err(self.resource_error_for_path_len(exact_array_path_len));
                }
                let path = &self.path[..exact_array_path_len.min(self.path.len())];
                let pending = PendingResource::new(path, maximum)?;
                self.record_pending_resource(pending)?;
                recorded_schema_limit = true;
            }
            let previous_error_path_len = self.error_path_len;
            let pushed_path = if let Some(element) = element_schema {
                push_vec(
                    &mut self.path,
                    PathPart::Index(count),
                    WireAllocationSite::WireStack,
                )?;
                self.next_schema = Some(element);
                self.next_schema_proven = schema_proven;
                self.error_path_len = if schema_proven {
                    self.path.len()
                } else {
                    self.current_owner_path_len()
                };
                true
            } else {
                self.next_schema = None;
                self.next_schema_proven = false;
                false
            };
            let value = self.parse_value()?;
            if pushed_path {
                self.path.pop();
            }
            self.error_path_len = previous_error_path_len;
            count = count.checked_add(1).ok_or_else(resource_error)?;
            if self.retain {
                push_vec(&mut values, value, WireAllocationSite::AstArray)?;
                spy_ast_allocation();
            }
            self.skip_whitespace();
            if self.consume(b']') {
                self.leave_container();
                return Ok(AstValue::Array(values, Cell::new(None)));
            }
            if !self.consume(b',') {
                self.leave_container();
                return Err(invalid_json("/"));
            }
            self.skip_whitespace();
            if self.peek().is_none_or(|byte| matches!(byte, b']' | b'}')) {
                self.leave_container();
                return Err(invalid_json("/"));
            }
        }
    }

    fn parse_string(&mut self, key: bool) -> Result<String, EvidenceError> {
        self.position += 1;
        let payload_start = self.position;
        let payload_end = self.scan_string_payload(payload_start)?;
        let site = if key {
            WireAllocationSite::DecodedKey
        } else {
            WireAllocationSite::DecodedValue
        };
        let raw = self
            .input
            .get(payload_start..payload_end)
            .ok_or_else(|| invalid_json("/"))?;
        let mut decoded = String::new();
        let capacity_after_reserve = reserve_string(&mut decoded, raw.len(), site)?;
        decode_validated_string(raw, &mut decoded)?;
        record_string_write(site, raw.len(), capacity_after_reserve, &decoded);
        self.position = payload_end.checked_add(1).ok_or_else(resource_error)?;
        Ok(decoded)
    }

    fn scan_string_payload(&self, payload_start: usize) -> Result<usize, EvidenceError> {
        let mut cursor = payload_start;
        loop {
            let byte = self
                .input
                .get(cursor)
                .copied()
                .ok_or_else(|| invalid_json("/"))?;
            if byte == b'"' {
                return Ok(cursor);
            }
            self.check_string_source_length(payload_start, cursor, 1)?;
            match byte {
                0x00..=0x1f => return Err(invalid_json("/")),
                b'\\' => {
                    cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
                    let escape = self.required_string_payload_byte(payload_start, cursor, false)?;
                    cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
                    match escape {
                        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {}
                        b'u' => {
                            let first = self.scan_hex_quad(payload_start, &mut cursor)?;
                            if (0xd800..=0xdbff).contains(&first) {
                                let slash =
                                    self.required_string_payload_byte(payload_start, cursor, true)?;
                                if slash != b'\\' {
                                    return Err(invalid_json("/"));
                                }
                                cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
                                let marker = self.required_string_payload_byte(
                                    payload_start,
                                    cursor,
                                    false,
                                )?;
                                if marker != b'u' {
                                    return Err(invalid_json("/"));
                                }
                                cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
                                let second = self.scan_hex_quad(payload_start, &mut cursor)?;
                                if !(0xdc00..=0xdfff).contains(&second) {
                                    return Err(invalid_json("/"));
                                }
                            } else if (0xdc00..=0xdfff).contains(&first) {
                                return Err(invalid_json("/"));
                            }
                        }
                        _ => return Err(invalid_json("/")),
                    }
                }
                0x20..=0x7f => {
                    cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
                }
                _ => {
                    let width = utf8_width(byte).ok_or_else(|| invalid_json("/"))?;
                    let end = cursor.checked_add(width).ok_or_else(resource_error)?;
                    let mut continuation = cursor.checked_add(1).ok_or_else(resource_error)?;
                    while continuation < end {
                        let _ =
                            self.required_string_payload_byte(payload_start, continuation, true)?;
                        continuation = continuation.checked_add(1).ok_or_else(resource_error)?;
                    }
                    let bytes = self
                        .input
                        .get(cursor..end)
                        .ok_or_else(|| invalid_json("/"))?;
                    spy_utf8();
                    std::str::from_utf8(bytes).map_err(|_| invalid_json("/"))?;
                    cursor = end;
                }
            }
        }
    }

    fn scan_hex_quad(
        &self,
        payload_start: usize,
        cursor: &mut usize,
    ) -> Result<u16, EvidenceError> {
        let mut value = 0_u16;
        for _ in 0..4 {
            let byte = self.required_string_payload_byte(payload_start, *cursor, true)?;
            *cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
            let digit = match byte {
                b'0'..=b'9' => u16::from(byte - b'0'),
                b'a'..=b'f' => u16::from(byte - b'a' + 10),
                b'A'..=b'F' => u16::from(byte - b'A' + 10),
                _ => return Err(invalid_json("/")),
            };
            value = value
                .checked_mul(16)
                .and_then(|current| current.checked_add(digit))
                .ok_or_else(resource_error)?;
        }
        Ok(value)
    }

    fn required_string_payload_byte(
        &self,
        payload_start: usize,
        cursor: usize,
        quote_terminates: bool,
    ) -> Result<u8, EvidenceError> {
        let byte = self
            .input
            .get(cursor)
            .copied()
            .ok_or_else(|| invalid_json("/"))?;
        if quote_terminates && byte == b'"' {
            return Err(invalid_json("/"));
        }
        self.check_string_source_length(payload_start, cursor, 1)?;
        Ok(byte)
    }

    fn check_string_source_length(
        &self,
        payload_start: usize,
        cursor: usize,
        width: usize,
    ) -> Result<(), EvidenceError> {
        let encoded = cursor
            .checked_sub(payload_start)
            .and_then(|count| count.checked_add(width))
            .ok_or_else(resource_error)?;
        if encoded > MAX_WIRE_ENCODED_STRING_BYTES {
            Err(self.token_resource_error())
        } else {
            Ok(())
        }
    }

    fn parse_number(&mut self) -> Result<String, EvidenceError> {
        let start = self.position;
        if self.consume_counted_number(b'-')? && self.peek().is_none() {
            return Err(invalid_json("/"));
        }

        match self.peek() {
            Some(b'0') => {
                self.advance_number_byte()?;
                if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                    self.advance_number_byte()?;
                    return Err(invalid_json("/"));
                }
            }
            Some(b'1'..=b'9') => {
                while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                    self.advance_number_byte()?;
                }
            }
            _ => return Err(invalid_json("/")),
        }

        if self.consume_counted_number(b'.')? {
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(invalid_json("/"));
            }
            while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                self.advance_number_byte()?;
            }
        }

        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.advance_number_byte()?;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.advance_number_byte()?;
            }
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(invalid_json("/"));
            }
            while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                self.advance_number_byte()?;
            }
        }

        if self
            .peek()
            .is_some_and(|byte| !matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'}'))
        {
            return Err(invalid_json("/"));
        }

        let bytes = &self.input[start..self.position];
        let raw = std::str::from_utf8(bytes).map_err(|_| invalid_json("/"))?;
        let mut output = String::new();
        push_string(&mut output, raw, WireAllocationSite::DecodedValue)?;
        Ok(output)
    }

    fn consume_counted_number(&mut self, wanted: u8) -> Result<bool, EvidenceError> {
        if self.peek() == Some(wanted) {
            self.advance_number_byte()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn advance_number_byte(&mut self) -> Result<(), EvidenceError> {
        let next = self.position.checked_add(1).ok_or_else(resource_error)?;
        let length = next
            .checked_sub(self.number_start())
            .ok_or_else(resource_error)?;
        if length > MAX_WIRE_NUMBER_BYTES {
            return Err(self.token_resource_error());
        }
        self.position = next;
        Ok(())
    }

    fn number_start(&self) -> usize {
        let mut position = self.position;
        while position > 0 {
            let byte = self.input[position - 1];
            if matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | b':' | b',' | b'[') {
                break;
            }
            position -= 1;
        }
        position
    }

    fn parse_literal(&mut self, literal: &[u8]) -> Result<(), EvidenceError> {
        let end = self
            .position
            .checked_add(literal.len())
            .ok_or_else(resource_error)?;
        if self.input.get(self.position..end) != Some(literal) {
            return Err(invalid_json("/"));
        }
        self.position = end;
        Ok(())
    }

    fn enter_container(&mut self) -> Result<(), EvidenceError> {
        if self.depth >= MAX_WIRE_DEPTH {
            return Err(resource_error());
        }
        self.depth = self.depth.checked_add(1).ok_or_else(resource_error)?;
        Ok(())
    }

    fn leave_container(&mut self) {
        self.depth -= 1;
    }

    fn bump_node(&mut self) -> Result<(), EvidenceError> {
        self.nodes = self.nodes.checked_add(1).ok_or_else(resource_error)?;
        if self.nodes > MAX_WIRE_NODES {
            return Err(resource_error());
        }
        Ok(())
    }

    fn object_resource_error(&self) -> EvidenceError {
        self.resource_error_for_path_len(self.current_owner_path_len())
    }

    fn token_resource_error(&self) -> EvidenceError {
        self.resource_error_for_path_len(self.error_path_len)
    }

    fn duplicate_error(&self) -> EvidenceError {
        let length = self.current_owner_path_len();
        duplicate_error_for_path(&self.path[..length.min(self.path.len())])
    }

    fn resource_error_for_path_len(&self, length: usize) -> EvidenceError {
        resource_error_for_path(&self.path[..length.min(self.path.len())])
    }

    fn current_owner_path_len(&self) -> usize {
        self.schema_frames
            .last()
            .map_or(0, |frame| frame.owner_path_len)
    }

    fn schema_frame(&self, schema: Option<ValueKind>, schema_proven: bool) -> SchemaFrame {
        let inherited_owner = self.current_owner_path_len();
        let self_path_len = self.path.len();
        if self.depth == 1
            && self.schema_frames.is_empty()
            && let Some(expected) = self.expected
        {
            return SchemaFrame {
                kind: SchemaFrameKind::Root {
                    expected,
                    schema_version_valid: false,
                    document_kind_valid: false,
                },
                self_path_len,
                owner_path_len: inherited_owner,
                own_schema_matched: false,
                ancestors_matched: true,
                pending_resources: Vec::new(),
            };
        }
        match schema {
            Some(ValueKind::Atom(AtomKind::Type(type_id))) => {
                if let Some(fields) = record_fields(type_id) {
                    let _ = fields;
                    SchemaFrame {
                        kind: SchemaFrameKind::Record(type_id),
                        self_path_len,
                        owner_path_len: if schema_proven {
                            self_path_len
                        } else {
                            inherited_owner
                        },
                        own_schema_matched: true,
                        ancestors_matched: schema_proven,
                        pending_resources: Vec::new(),
                    }
                } else if let Some(variants) = sum_variants(type_id) {
                    SchemaFrame {
                        kind: SchemaFrameKind::Sum {
                            variants,
                            selected: None,
                        },
                        self_path_len,
                        owner_path_len: inherited_owner,
                        own_schema_matched: false,
                        ancestors_matched: schema_proven,
                        pending_resources: Vec::new(),
                    }
                } else {
                    SchemaFrame {
                        kind: SchemaFrameKind::Unknown,
                        self_path_len,
                        owner_path_len: inherited_owner,
                        own_schema_matched: false,
                        ancestors_matched: false,
                        pending_resources: Vec::new(),
                    }
                }
            }
            Some(ValueKind::Observation(element)) => SchemaFrame {
                kind: SchemaFrameKind::Observation {
                    element,
                    payload: None,
                },
                self_path_len,
                owner_path_len: inherited_owner,
                own_schema_matched: false,
                ancestors_matched: schema_proven,
                pending_resources: Vec::new(),
            },
            _ => SchemaFrame {
                kind: SchemaFrameKind::Unknown,
                self_path_len,
                owner_path_len: inherited_owner,
                own_schema_matched: false,
                ancestors_matched: false,
                pending_resources: Vec::new(),
            },
        }
    }

    fn schema_child(&self, key: &str) -> Option<(&'static str, ValueKind, bool)> {
        let frame = self.schema_frames.last()?;
        let parent_proven = frame.is_fully_matched();
        match &frame.kind {
            SchemaFrameKind::Root { expected, .. } => {
                let field = find_record_field(expected.root_type(), key)?;
                Some((field.name, field.kind, parent_proven))
            }
            SchemaFrameKind::Record(type_id) => find_record_field(*type_id, key)
                .map(|field| (field.name, field.kind, parent_proven)),
            SchemaFrameKind::Sum { variants, selected } => {
                if key == "kind" {
                    Some((
                        "kind",
                        ValueKind::Atom(AtomKind::Primitive(PrimitiveId::SafeToken)),
                        parent_proven,
                    ))
                } else if let Some(variant) = selected {
                    variant
                        .fields
                        .iter()
                        .find(|field| field.name == key)
                        .map(|field| (field.name, field.kind, parent_proven))
                } else {
                    find_sum_field(variants, key).map(|field| (field.name, field.kind, false))
                }
            }
            SchemaFrameKind::Observation { element, payload } => {
                if key == "state" {
                    Some((
                        "state",
                        ValueKind::Atom(AtomKind::Primitive(PrimitiveId::SafeToken)),
                        parent_proven,
                    ))
                } else if let Some((name, kind)) = payload {
                    if *name == key {
                        Some((*name, ValueKind::Atom(*kind), parent_proven))
                    } else {
                        None
                    }
                } else if key == "value" {
                    Some(("value", ValueKind::Atom(*element), false))
                } else if key == "reason" {
                    Some((
                        "reason",
                        ValueKind::Atom(AtomKind::Enum(EnumId::NotAttemptedReason)),
                        false,
                    ))
                } else {
                    None
                }
            }
            SchemaFrameKind::Unknown => None,
        }
    }

    fn update_schema_after_value(&mut self, key: &str, value: &AstValue) -> Option<EvidenceError> {
        let frame = self.schema_frames.last_mut()?;
        match &mut frame.kind {
            SchemaFrameKind::Root {
                expected,
                schema_version_valid,
                document_kind_valid,
            } => {
                if key == "schema_version" {
                    *schema_version_valid =
                        matches!(value, AstValue::Number(number, _) if number == "1");
                } else if key == "document_kind" {
                    *document_kind_valid = matches!(value, AstValue::String(kind, _) if kind == expected.document_kind());
                }
                if *schema_version_valid && *document_kind_valid {
                    frame.own_schema_matched = true;
                    frame.owner_path_len = frame.self_path_len;
                }
            }
            SchemaFrameKind::Sum { variants, selected } if key == "kind" => {
                *selected = match value {
                    AstValue::String(kind, _) => {
                        variants.iter().find(|variant| variant.name == kind)
                    }
                    _ => None,
                };
                if let Some(variant) = *selected {
                    let owner_path_len = frame.self_path_len;
                    frame
                        .pending_resources
                        .retain(|pending| pending.applies_to_variant(owner_path_len, variant));
                    frame.own_schema_matched = true;
                    if frame.ancestors_matched {
                        frame.owner_path_len = frame.self_path_len;
                    }
                }
            }
            SchemaFrameKind::Observation { element, payload } if key == "state" => {
                *payload = match value {
                    AstValue::String(state, _) => match state.as_str() {
                        "observed" => Some(("value", *element)),
                        "not_attempted" => {
                            Some(("reason", AtomKind::Enum(EnumId::NotAttemptedReason)))
                        }
                        "unavailable" => {
                            Some(("reason", AtomKind::Enum(EnumId::UnavailableReason)))
                        }
                        _ => None,
                    },
                    _ => None,
                };
                if let Some((payload_name, _)) = *payload {
                    let owner_path_len = frame.self_path_len;
                    frame.pending_resources.retain(|pending| {
                        pending.direct_field(owner_path_len) == Some(payload_name)
                    });
                    frame.own_schema_matched = true;
                    if frame.ancestors_matched {
                        frame.owner_path_len = frame.self_path_len;
                    }
                }
            }
            _ => {}
        }
        if frame.is_fully_matched() && !frame.pending_resources.is_empty() {
            Some(frame.pending_resources.remove(0).error())
        } else {
            None
        }
    }

    fn record_pending_resource(&mut self, pending: PendingResource) -> Result<(), EvidenceError> {
        if let Some(frame) = self.schema_frames.last_mut() {
            push_vec(
                &mut frame.pending_resources,
                pending,
                WireAllocationSite::WireStack,
            )?;
        }
        Ok(())
    }

    fn finish_schema_frame(&mut self) -> Result<Option<EvidenceError>, EvidenceError> {
        let Some(mut frame) = self.schema_frames.pop() else {
            return Ok(None);
        };
        let fully_matched = frame.is_fully_matched();
        let own_schema_matched = frame.own_schema_matched;
        if fully_matched && !frame.pending_resources.is_empty() {
            return Ok(Some(frame.pending_resources.remove(0).error()));
        }
        if own_schema_matched && let Some(parent) = self.schema_frames.last_mut() {
            for pending in frame.pending_resources {
                push_vec(
                    &mut parent.pending_resources,
                    pending,
                    WireAllocationSite::WireStack,
                )?;
            }
        }
        Ok(None)
    }

    fn skip_whitespace(&mut self) {
        while self
            .peek()
            .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.position += 1;
        }
    }

    fn consume(&mut self, wanted: u8) -> bool {
        if self.peek() == Some(wanted) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.position).copied()
    }
}

fn utf8_width(first: u8) -> Option<usize> {
    match first {
        0xc2..=0xdf => Some(2),
        0xe0..=0xef => Some(3),
        0xf0..=0xf4 => Some(4),
        _ => None,
    }
}

fn decode_validated_string(raw: &[u8], output: &mut String) -> Result<(), EvidenceError> {
    let mut cursor = 0_usize;
    while cursor < raw.len() {
        let byte = raw[cursor];
        if byte == b'\\' {
            cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
            let escape = raw.get(cursor).copied().ok_or_else(|| invalid_json("/"))?;
            cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
            match escape {
                b'"' => output.push('"'),
                b'\\' => output.push('\\'),
                b'/' => output.push('/'),
                b'b' => output.push('\u{0008}'),
                b'f' => output.push('\u{000c}'),
                b'n' => output.push('\n'),
                b'r' => output.push('\r'),
                b't' => output.push('\t'),
                b'u' => {
                    let first = decode_hex_quad(raw, &mut cursor)?;
                    let scalar = if (0xd800..=0xdbff).contains(&first) {
                        let marker = cursor.checked_add(1).ok_or_else(resource_error)?;
                        if raw.get(cursor) != Some(&b'\\') || raw.get(marker) != Some(&b'u') {
                            return Err(invalid_json("/"));
                        }
                        cursor = cursor.checked_add(2).ok_or_else(resource_error)?;
                        let second = decode_hex_quad(raw, &mut cursor)?;
                        if !(0xdc00..=0xdfff).contains(&second) {
                            return Err(invalid_json("/"));
                        }
                        0x1_0000
                            + ((u32::from(first) - 0xd800) << 10)
                            + (u32::from(second) - 0xdc00)
                    } else if (0xdc00..=0xdfff).contains(&first) {
                        return Err(invalid_json("/"));
                    } else {
                        u32::from(first)
                    };
                    let character = char::from_u32(scalar).ok_or_else(|| invalid_json("/"))?;
                    output.push(character);
                }
                _ => return Err(invalid_json("/")),
            }
        } else if byte.is_ascii() {
            output.push(char::from(byte));
            cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
        } else {
            let width = utf8_width(byte).ok_or_else(|| invalid_json("/"))?;
            let end = cursor.checked_add(width).ok_or_else(resource_error)?;
            let bytes = raw.get(cursor..end).ok_or_else(|| invalid_json("/"))?;
            let text = std::str::from_utf8(bytes).map_err(|_| invalid_json("/"))?;
            let character = text.chars().next().ok_or_else(|| invalid_json("/"))?;
            output.push(character);
            cursor = end;
        }
    }
    Ok(())
}

fn decode_hex_quad(raw: &[u8], cursor: &mut usize) -> Result<u16, EvidenceError> {
    let mut value = 0_u16;
    for _ in 0..4 {
        let byte = raw.get(*cursor).copied().ok_or_else(|| invalid_json("/"))?;
        *cursor = cursor.checked_add(1).ok_or_else(resource_error)?;
        let digit = match byte {
            b'0'..=b'9' => u16::from(byte - b'0'),
            b'a'..=b'f' => u16::from(byte - b'a' + 10),
            b'A'..=b'F' => u16::from(byte - b'A' + 10),
            _ => return Err(invalid_json("/")),
        };
        value = value
            .checked_mul(16)
            .and_then(|current| current.checked_add(digit))
            .ok_or_else(resource_error)?;
    }
    Ok(value)
}

fn resource_error_for_path(path: &[PathPart]) -> EvidenceError {
    pointer_error(path, "/$resource", RESOURCE_CODE, RESOURCE_SUMMARY)
}

fn duplicate_error_for_path(path: &[PathPart]) -> EvidenceError {
    pointer_error(path, "/$duplicate", INVALID_JSON_CODE, INVALID_JSON_SUMMARY)
}

fn pointer_error(
    path: &[PathPart],
    suffix: &'static str,
    code: &'static str,
    summary: &'static str,
) -> EvidenceError {
    if path.is_empty() {
        return if suffix == "/$resource" {
            resource_error()
        } else {
            invalid_json("/$duplicate")
        };
    }

    let bytes = path.iter().try_fold(suffix.len(), |total, part| {
        let length = match part {
            PathPart::Field(field) => field.len().checked_add(1)?,
            PathPart::Index(index) => decimal_len(*index).checked_add(1)?,
        };
        total.checked_add(length)
    });
    let Some(bytes) = bytes else {
        return resource_error();
    };
    let mut pointer = String::new();
    let capacity_after_reserve =
        match reserve_string(&mut pointer, bytes, WireAllocationSite::DecodedValue) {
            Ok(capacity) => capacity,
            Err(_) => return resource_error(),
        };
    for part in path {
        pointer.push('/');
        match part {
            PathPart::Field(field) => pointer.push_str(field),
            PathPart::Index(index) => push_decimal(&mut pointer, *index),
        }
    }
    pointer.push_str(suffix);
    record_string_write(
        WireAllocationSite::DecodedValue,
        bytes,
        capacity_after_reserve,
        &pointer,
    );
    EvidenceError::owned(code, summary, pointer)
}

fn find_record_field(type_id: TypeId, field: &str) -> Option<&'static FieldSpec> {
    record_fields(type_id)?
        .iter()
        .find(|candidate| candidate.name == field)
}

fn find_sum_field(variants: &'static [VariantSpec], field: &str) -> Option<&'static FieldSpec> {
    variants.iter().find_map(|variant| {
        variant
            .fields
            .iter()
            .find(|candidate| candidate.name == field)
    })
}

fn decimal_len(mut value: usize) -> usize {
    let mut length = 1_usize;
    while value >= 10 {
        value /= 10;
        length += 1;
    }
    length
}

fn push_decimal(output: &mut String, mut value: usize) {
    let mut buffer = [0_u8; 20];
    let mut cursor = buffer.len();
    loop {
        cursor -= 1;
        buffer[cursor] = match b"0123456789".get(value % 10) {
            Some(digit) => *digit,
            None => b'0',
        };
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for byte in &buffer[cursor..] {
        output.push(char::from(*byte));
    }
}

fn spy_post_s0() {
    #[cfg(test)]
    test_support::record_post_s0();
}

fn spy_utf8() {
    #[cfg(test)]
    test_support::record_utf8();
}

fn spy_tokenizer() {
    #[cfg(test)]
    test_support::record_tokenizer();
}

fn spy_parser() {
    #[cfg(test)]
    test_support::record_parser();
}

fn spy_ast_allocation() {
    #[cfg(test)]
    test_support::record_ast_allocation();
}

fn spy_typed_materialization() {
    #[cfg(test)]
    test_support::record_typed_materialization();
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::cell::{Cell, RefCell};

    use super::{
        AstMember, AstValue, AtomKind, AuditedDocumentCandidate, EnumId, ExpectedRoot, IntegerId,
        Parser, PrimitiveId, TYPE_IDS, TypeId, TypedMark, TypedTree, ValueKind, WireAllocationSite,
        audit_wire, enum_values, materialize_type, record_fields, resource_error, sum_variants,
        type_name,
    };
    use crate::EvidenceError;

    #[derive(Default)]
    struct State {
        fail_next: Option<(WireAllocationSite, usize)>,
        spy: Option<Spy>,
        allocation_events: Vec<AllocationEvent>,
    }

    pub(crate) struct AllocationEvent {
        pub(crate) site: WireAllocationSite,
        pub(crate) operation: &'static str,
        pub(crate) requested: usize,
        pub(crate) capacity_after_reserve: usize,
        pub(crate) capacity_after_write: usize,
    }

    #[derive(Default, Clone, Copy)]
    pub(crate) struct Spy {
        pub(crate) post_s0_calls: usize,
        pub(crate) utf8_calls: usize,
        pub(crate) tokenizer_calls: usize,
        pub(crate) parser_calls: usize,
        pub(crate) ast_allocation_calls: usize,
        pub(crate) typed_materialization_calls: usize,
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    pub(crate) struct AllocationFailureGuard {
        previous: Option<(WireAllocationSite, usize)>,
    }

    impl Drop for AllocationFailureGuard {
        fn drop(&mut self) {
            STATE.with(|state| state.borrow_mut().fail_next = self.previous.take());
        }
    }

    pub(crate) fn fail_next_allocation(site: WireAllocationSite) -> AllocationFailureGuard {
        fail_nth_allocation(site, 1)
    }

    pub(crate) fn fail_nth_allocation(
        site: WireAllocationSite,
        ordinal: usize,
    ) -> AllocationFailureGuard {
        let previous =
            STATE.with(|state| state.borrow_mut().fail_next.replace((site, ordinal.max(1))));
        AllocationFailureGuard { previous }
    }

    pub(crate) fn allocation_should_fail(site: WireAllocationSite) -> bool {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            match state.fail_next {
                Some((wanted, remaining)) if wanted == site && remaining <= 1 => {
                    state.fail_next = None;
                    true
                }
                Some((wanted, remaining)) if wanted == site => {
                    state.fail_next = Some((wanted, remaining - 1));
                    false
                }
                _ => false,
            }
        })
    }

    pub(crate) fn record_allocation_event(event: AllocationEvent) {
        STATE.with(|state| state.borrow_mut().allocation_events.push(event));
    }

    pub(crate) fn clear_allocation_events() {
        STATE.with(|state| state.borrow_mut().allocation_events.clear());
    }

    pub(crate) fn take_allocation_events() -> Vec<AllocationEvent> {
        STATE.with(|state| std::mem::take(&mut state.borrow_mut().allocation_events))
    }

    pub(crate) fn audit_with_spy(
        expected: ExpectedRoot,
        input: &[u8],
    ) -> (Result<AuditedDocumentCandidate, EvidenceError>, Spy) {
        STATE.with(|state| state.borrow_mut().spy = Some(Spy::default()));
        let result = audit_wire(expected, input);
        let spy = STATE.with(|state| state.borrow_mut().spy.take().unwrap_or_default());
        (result, spy)
    }

    pub(crate) fn record_post_s0() {
        record(|spy| spy.post_s0_calls += 1);
    }

    pub(crate) fn record_utf8() {
        record(|spy| spy.utf8_calls += 1);
    }

    pub(crate) fn record_tokenizer() {
        record(|spy| spy.tokenizer_calls += 1);
    }

    pub(crate) fn record_parser() {
        record(|spy| spy.parser_calls += 1);
    }

    pub(crate) fn record_ast_allocation() {
        record(|spy| spy.ast_allocation_calls += 1);
    }

    pub(crate) fn record_typed_materialization() {
        record(|spy| spy.typed_materialization_calls += 1);
    }

    fn record(operation: impl FnOnce(&mut Spy)) {
        STATE.with(|state| {
            if let Some(spy) = &mut state.borrow_mut().spy {
                operation(spy);
            }
        });
    }

    pub(crate) struct RetainedScan {
        root: AstValue,
        duplicate_seen: bool,
    }

    impl RetainedScan {
        pub(super) fn root_object_members(&self) -> &[AstMember] {
            match &self.root {
                AstValue::Object(members, _) => members,
                _ => &[],
            }
        }

        pub(crate) fn has_duplicate_key(&self) -> bool {
            self.duplicate_seen
        }
    }

    impl AstMember {
        pub(crate) fn decoded_key(&self) -> &str {
            &self.key
        }
    }

    pub(crate) fn scan_retained_ast(input: &[u8]) -> Result<RetainedScan, EvidenceError> {
        let mut parser = Parser::new(input, None, true, false);
        let root = parser.parse_document()?;
        Ok(RetainedScan {
            root,
            duplicate_seen: parser.duplicate_seen,
        })
    }

    pub(crate) struct ProjectionEntry {
        pub(crate) pointer: String,
        pub(crate) role: &'static str,
        pub(crate) kind: &'static str,
        pub(crate) value: Option<String>,
    }

    pub(crate) fn candidate_projection(
        candidate: &AuditedDocumentCandidate,
    ) -> Vec<ProjectionEntry> {
        let tree = match candidate {
            AuditedDocumentCandidate::Fixture(candidate) => &candidate.tree,
            AuditedDocumentCandidate::ExpectedPolicy(candidate) => &candidate.tree,
            AuditedDocumentCandidate::Run(candidate) => &candidate.tree,
            AuditedDocumentCandidate::IndexEntry(candidate) => &candidate.tree,
        };
        project_tree(tree)
    }

    pub(crate) fn exercise_materialization_routes() -> Vec<(&'static str, Option<&'static str>)> {
        let mut routes = Vec::new();
        for type_id in TYPE_IDS {
            if let Some(variants) = sum_variants(type_id) {
                for variant in variants {
                    let root = AstValue::Object(
                        vec![AstMember {
                            key: "kind".to_owned(),
                            value: AstValue::String(variant.name.to_owned(), Cell::new(None)),
                            rank: Cell::new(None),
                        }],
                        Cell::new(None),
                    );
                    materialize_type(type_id, &root);
                    let actual = match &root {
                        AstValue::Object(_, mark) => match mark.get() {
                            Some(TypedMark::Sum(actual_type, actual_variant))
                                if type_name(actual_type) == type_name(type_id) =>
                            {
                                Some(actual_variant)
                            }
                            _ => None,
                        },
                        _ => None,
                    };
                    routes.push((type_name(type_id), actual));
                }
            } else {
                let root = AstValue::Object(Vec::new(), Cell::new(None));
                materialize_type(type_id, &root);
                let reached = matches!(
                    &root,
                    AstValue::Object(_, mark)
                        if matches!(mark.get(), Some(TypedMark::Record(actual)) if type_name(actual) == type_name(type_id))
                );
                if reached {
                    routes.push((type_name(type_id), None));
                }
            }
        }
        routes
    }

    pub(crate) fn exercise_audited_materialization_route(
        role: &str,
        variant: Option<&str>,
    ) -> Result<Vec<ProjectionEntry>, EvidenceError> {
        let target = TYPE_IDS
            .into_iter()
            .find(|candidate| type_name(*candidate) == role)
            .ok_or_else(resource_error)?;
        let expected = [
            ExpectedRoot::Fixture,
            ExpectedRoot::ExpectedPolicy,
            ExpectedRoot::Run,
            ExpectedRoot::IndexEntry,
        ]
        .into_iter()
        .find(|root| type_reaches(root.root_type(), target, 0))
        .ok_or_else(resource_error)?;
        let mut input = String::new();
        write_valid_type(expected.root_type(), target, variant, &mut input, 0)
            .ok_or_else(resource_error)?;
        let candidate = audit_wire(expected, input.as_bytes())?;
        Ok(candidate_projection(&candidate))
    }

    fn type_reaches(current: TypeId, target: TypeId, depth: usize) -> bool {
        if type_name(current) == type_name(target) {
            return true;
        }
        if depth >= 64 {
            return false;
        }
        if let Some(fields) = record_fields(current) {
            return fields
                .iter()
                .any(|field| value_reaches(field.kind, target, depth + 1));
        }
        sum_variants(current).is_some_and(|variants| {
            variants.iter().any(|variant| {
                variant
                    .fields
                    .iter()
                    .any(|field| value_reaches(field.kind, target, depth + 1))
            })
        })
    }

    fn value_reaches(kind: ValueKind, target: TypeId, depth: usize) -> bool {
        match kind {
            ValueKind::Atom(atom)
            | ValueKind::Array { element: atom, .. }
            | ValueKind::Observation(atom) => atom_reaches(atom, target, depth),
        }
    }

    fn atom_reaches(kind: AtomKind, target: TypeId, depth: usize) -> bool {
        match kind {
            AtomKind::Type(type_id) => type_reaches(type_id, target, depth),
            _ => false,
        }
    }

    fn write_valid_type(
        type_id: TypeId,
        target: TypeId,
        target_variant: Option<&str>,
        output: &mut String,
        depth: usize,
    ) -> Option<()> {
        if depth >= 64 {
            return None;
        }
        output.push('{');
        if let Some(fields) = record_fields(type_id) {
            for (index, field) in fields.iter().enumerate() {
                if index != 0 {
                    output.push(',');
                }
                write_json_string(field.name, output);
                output.push(':');
                if field.name == "document_kind" {
                    let kind = match type_id {
                        TypeId::FixtureDocument => "fixture",
                        TypeId::ExpectedPolicyDocument => "expected_policy",
                        TypeId::RunDocument => "run",
                        TypeId::IndexEntryDocument => "index_entry",
                        _ => return None,
                    };
                    write_json_string(kind, output);
                } else {
                    write_valid_value(field.kind, target, target_variant, output, depth + 1)?;
                }
            }
            output.push('}');
            return Some(());
        }

        let variants = sum_variants(type_id)?;
        let selected = if type_name(type_id) == type_name(target) {
            target_variant
                .and_then(|wanted| variants.iter().find(|candidate| candidate.name == wanted))
        } else {
            variants.iter().find(|candidate| {
                candidate
                    .fields
                    .iter()
                    .any(|field| value_reaches(field.kind, target, depth + 1))
            })
        }
        .or_else(|| variants.first())?;
        write_json_string("kind", output);
        output.push(':');
        write_json_string(selected.name, output);
        for field in selected.fields {
            output.push(',');
            write_json_string(field.name, output);
            output.push(':');
            write_valid_value(field.kind, target, target_variant, output, depth + 1)?;
        }
        output.push('}');
        Some(())
    }

    fn write_valid_value(
        kind: ValueKind,
        target: TypeId,
        target_variant: Option<&str>,
        output: &mut String,
        depth: usize,
    ) -> Option<()> {
        match kind {
            ValueKind::Atom(atom) => write_valid_atom(atom, target, target_variant, output, depth),
            ValueKind::Array { element, .. } => {
                output.push('[');
                write_valid_atom(element, target, target_variant, output, depth)?;
                output.push(']');
                Some(())
            }
            ValueKind::Observation(element) => {
                output.push_str("{\"state\":\"observed\",\"value\":");
                write_valid_atom(element, target, target_variant, output, depth)?;
                output.push('}');
                Some(())
            }
        }
    }

    fn write_valid_atom(
        kind: AtomKind,
        target: TypeId,
        target_variant: Option<&str>,
        output: &mut String,
        depth: usize,
    ) -> Option<()> {
        match kind {
            AtomKind::Type(type_id) => {
                write_valid_type(type_id, target, target_variant, output, depth)
            }
            AtomKind::Enum(enum_id) => {
                write_json_string(enum_values(enum_id).first()?, output);
                Some(())
            }
            AtomKind::Primitive(primitive) => {
                let value = match primitive {
                    PrimitiveId::Sha256Digest => {
                        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                    }
                    PrimitiveId::ImmutableRevision => "0123456789abcdef0123456789abcdef01234567",
                    PrimitiveId::SafeToken => "token",
                    PrimitiveId::OpaqueId => "opaque-id",
                    PrimitiveId::SafeReferenceId => "reference-id",
                    PrimitiveId::PortablePathSegmentId => "segment",
                    PrimitiveId::PortableRelativeRef => "refs/item.json",
                    PrimitiveId::EvidenceArtifactStorageKey => "evidence/item.json",
                    PrimitiveId::LanguageTag => "en",
                };
                write_json_string(value, output);
                Some(())
            }
            AtomKind::Integer(integer) => {
                output.push_str(match integer {
                    IntegerId::JsonSafe | IntegerId::UnixMillis | IntegerId::ExitCode => "0",
                    IntegerId::PositiveSize
                    | IntegerId::AttemptNumber
                    | IntegerId::SignalNumber
                    | IntegerId::IterationCount
                    | IntegerId::ThreadCount
                    | IntegerId::PositiveDenominator
                    | IntegerId::LiteralOne => "1",
                });
                Some(())
            }
            AtomKind::Bool => {
                output.push_str("true");
                Some(())
            }
        }
    }

    fn write_json_string(value: &str, output: &mut String) {
        output.push('"');
        output.push_str(value);
        output.push('"');
    }

    fn project_tree(tree: &TypedTree) -> Vec<ProjectionEntry> {
        let mut output = Vec::new();
        project_node(&tree.root, "/", &mut output);
        output
    }

    fn project_node(node: &AstValue, pointer: &str, output: &mut Vec<ProjectionEntry>) {
        let mark = match node {
            AstValue::Object(_, mark)
            | AstValue::Array(_, mark)
            | AstValue::String(_, mark)
            | AstValue::Number(_, mark)
            | AstValue::Bool(mark)
            | AstValue::Null(mark) => mark.get(),
        };
        let (role, kind, marked_value) = projection_mark(mark, node);
        output.push(ProjectionEntry {
            pointer: pointer.to_owned(),
            role,
            kind,
            value: marked_value,
        });

        match node {
            AstValue::Object(members, _) => {
                for member in members {
                    let child = if pointer == "/" {
                        format!("/{}", member.key)
                    } else {
                        format!("{pointer}/{}", member.key)
                    };
                    if member.rank.get().is_none() {
                        output.push(ProjectionEntry {
                            pointer: child.clone(),
                            role: "<untyped>",
                            kind: "field",
                            value: None,
                        });
                    }
                    project_node(&member.value, &child, output);
                }
            }
            AstValue::Array(values, _) => {
                for (index, value) in values.iter().enumerate() {
                    let child = if pointer == "/" {
                        format!("/{index}")
                    } else {
                        format!("{pointer}/{index}")
                    };
                    project_node(value, &child, output);
                }
            }
            _ => {}
        }
    }

    fn projection_mark(
        mark: Option<TypedMark>,
        node: &AstValue,
    ) -> (&'static str, &'static str, Option<String>) {
        match mark {
            Some(TypedMark::Record(type_id)) => (type_name(type_id), "record", None),
            Some(TypedMark::Sum(type_id, variant)) => {
                (type_name(type_id), "sum", Some(variant.to_owned()))
            }
            Some(TypedMark::Array(element)) => (atom_name(element), "array", None),
            Some(TypedMark::Observation(state)) => ("Observation", "sum", Some(state.to_owned())),
            Some(TypedMark::Enum(enum_id)) => (enum_name(enum_id), "enum", scalar_spelling(node)),
            Some(TypedMark::Primitive(primitive)) => {
                let kind = if matches!(
                    primitive,
                    PrimitiveId::PortablePathSegmentId
                        | PrimitiveId::PortableRelativeRef
                        | PrimitiveId::EvidenceArtifactStorageKey
                ) {
                    "pending_path"
                } else {
                    "primitive"
                };
                (primitive_name(primitive), kind, scalar_spelling(node))
            }
            Some(TypedMark::Integer(integer)) => {
                (integer_name(integer), "integer", scalar_spelling(node))
            }
            Some(TypedMark::Bool) => ("bool", "boolean", None),
            Some(TypedMark::Discriminator(role)) => (role, "tag", scalar_spelling(node)),
            None => ("<untyped>", "unknown", None),
        }
    }

    fn scalar_spelling(node: &AstValue) -> Option<String> {
        match node {
            AstValue::String(value, _) | AstValue::Number(value, _) => Some(value.clone()),
            _ => None,
        }
    }

    fn atom_name(atom: AtomKind) -> &'static str {
        match atom {
            AtomKind::Type(type_id) => type_name(type_id),
            AtomKind::Enum(enum_id) => enum_name(enum_id),
            AtomKind::Primitive(primitive) => primitive_name(primitive),
            AtomKind::Integer(integer) => integer_name(integer),
            AtomKind::Bool => "bool",
        }
    }

    fn enum_name(id: EnumId) -> &'static str {
        match id {
            EnumId::DocumentKind => "DocumentKind",
            EnumId::FixtureKind => "FixtureKind",
            EnumId::MediaClass => "MediaClass",
            EnumId::DurationBucket => "DurationBucket",
            EnumId::AssertionKind => "AssertionKind",
            EnumId::RedistributionStatus => "RedistributionStatus",
            EnumId::ComponentRole => "ComponentRole",
            EnumId::ExecutionArtifactOwner => "ExecutionArtifactOwner",
            EnumId::ArtifactTargetRole => "ArtifactTargetRole",
            EnumId::ExecutionRole => "ExecutionRole",
            EnumId::OperatingSystem => "OperatingSystem",
            EnumId::Architecture => "Architecture",
            EnumId::MemoryDomain => "MemoryDomain",
            EnumId::AcceleratorClass => "AcceleratorClass",
            EnumId::ScenarioKind => "ScenarioKind",
            EnumId::LegKind => "LegKind",
            EnumId::FailureCategory => "FailureCategory",
            EnumId::UnitKind => "UnitKind",
            EnumId::OperationMode => "OperationMode",
            EnumId::CompileMode => "CompileMode",
            EnumId::NotAttemptedReason => "NotAttemptedReason",
            EnumId::UnavailableReason => "UnavailableReason",
            EnumId::MeasurementUnit => "MeasurementUnit",
        }
    }

    fn primitive_name(id: PrimitiveId) -> &'static str {
        match id {
            PrimitiveId::Sha256Digest => "Sha256Digest",
            PrimitiveId::ImmutableRevision => "ImmutableRevision",
            PrimitiveId::SafeToken => "SafeToken",
            PrimitiveId::OpaqueId => "OpaqueId",
            PrimitiveId::SafeReferenceId => "SafeReferenceId",
            PrimitiveId::PortablePathSegmentId => "PortablePathSegmentId",
            PrimitiveId::PortableRelativeRef => "PortableRelativeRef",
            PrimitiveId::EvidenceArtifactStorageKey => "EvidenceArtifactStorageKey",
            PrimitiveId::LanguageTag => "LanguageTag",
        }
    }

    fn integer_name(id: IntegerId) -> &'static str {
        match id {
            IntegerId::JsonSafe | IntegerId::PositiveSize | IntegerId::PositiveDenominator => {
                "JsonSafeU64"
            }
            IntegerId::UnixMillis => "UnixMillis",
            IntegerId::AttemptNumber => "AttemptNumber",
            IntegerId::ExitCode => "ExitCode",
            IntegerId::SignalNumber => "SignalNumber",
            IntegerId::IterationCount | IntegerId::ThreadCount | IntegerId::LiteralOne => {
                "JsonSafeU64"
            }
        }
    }
}

#[derive(Clone, Copy)]
enum TypeId {
    FixtureDocument,
    ExpectedPolicyDocument,
    RunDocument,
    IndexEntryDocument,
    InputIdentity,
    FixtureSource,
    ReferenceSourceIdentity,
    RightsRecord,
    ArtifactIdentity,
    ComponentIdentity,
    SourceIdentity,
    LogicalModelIdentity,
    ExecutionArtifactIdentity,
    SelectedExecutionArtifact,
    SubjectIdentity,
    ComponentAcquisitionFacts,
    SanitizedBuildRecipe,
    SanitizedToolchainIdentity,
    RedactedEnvironment,
    AcceleratorInventory,
    AcceleratorRecord,
    MemoryPoolRecord,
    SanitizedInvocation,
    InvocationRecord,
    ScenarioEvidence,
    ExecutionLeg,
    ArtifactTarget,
    LifecycleIterationSample,
    FailureObservation,
    ScenarioMeasurements,
    Milliseconds,
    ByteCount,
    PoolMemoryBytes,
    RealTimeFactor,
    ComparisonFacts,
    SourceRevision,
    PolicyExpectation,
    ReferenceState,
    DigestEncoding,
    Notice,
    ConversionIdentity,
    Acquisition,
    BuildRecipeOption,
    ToolchainRevision,
    BuildEnvironment,
    BuildOutcome,
    InvocationConversion,
    InvocationTarget,
    FixtureIdentity,
    InvocationOption,
    ScenarioInput,
    ScenarioSetup,
    ScenarioOutcome,
    ProcessTermination,
    EvidenceArtifact,
    AccessClass,
    PrivacyClass,
}

const TYPE_IDS: [TypeId; 57] = [
    TypeId::FixtureDocument,
    TypeId::ExpectedPolicyDocument,
    TypeId::RunDocument,
    TypeId::IndexEntryDocument,
    TypeId::InputIdentity,
    TypeId::FixtureSource,
    TypeId::ReferenceSourceIdentity,
    TypeId::RightsRecord,
    TypeId::ArtifactIdentity,
    TypeId::ComponentIdentity,
    TypeId::SourceIdentity,
    TypeId::LogicalModelIdentity,
    TypeId::ExecutionArtifactIdentity,
    TypeId::SelectedExecutionArtifact,
    TypeId::SubjectIdentity,
    TypeId::ComponentAcquisitionFacts,
    TypeId::SanitizedBuildRecipe,
    TypeId::SanitizedToolchainIdentity,
    TypeId::RedactedEnvironment,
    TypeId::AcceleratorInventory,
    TypeId::AcceleratorRecord,
    TypeId::MemoryPoolRecord,
    TypeId::SanitizedInvocation,
    TypeId::InvocationRecord,
    TypeId::ScenarioEvidence,
    TypeId::ExecutionLeg,
    TypeId::ArtifactTarget,
    TypeId::LifecycleIterationSample,
    TypeId::FailureObservation,
    TypeId::ScenarioMeasurements,
    TypeId::Milliseconds,
    TypeId::ByteCount,
    TypeId::PoolMemoryBytes,
    TypeId::RealTimeFactor,
    TypeId::ComparisonFacts,
    TypeId::SourceRevision,
    TypeId::PolicyExpectation,
    TypeId::ReferenceState,
    TypeId::DigestEncoding,
    TypeId::Notice,
    TypeId::ConversionIdentity,
    TypeId::Acquisition,
    TypeId::BuildRecipeOption,
    TypeId::ToolchainRevision,
    TypeId::BuildEnvironment,
    TypeId::BuildOutcome,
    TypeId::InvocationConversion,
    TypeId::InvocationTarget,
    TypeId::FixtureIdentity,
    TypeId::InvocationOption,
    TypeId::ScenarioInput,
    TypeId::ScenarioSetup,
    TypeId::ScenarioOutcome,
    TypeId::ProcessTermination,
    TypeId::EvidenceArtifact,
    TypeId::AccessClass,
    TypeId::PrivacyClass,
];

const fn type_name(type_id: TypeId) -> &'static str {
    match type_id {
        TypeId::FixtureDocument => "FixtureDocument",
        TypeId::ExpectedPolicyDocument => "ExpectedPolicyDocument",
        TypeId::RunDocument => "RunDocument",
        TypeId::IndexEntryDocument => "IndexEntryDocument",
        TypeId::InputIdentity => "InputIdentity",
        TypeId::FixtureSource => "FixtureSource",
        TypeId::ReferenceSourceIdentity => "ReferenceSourceIdentity",
        TypeId::RightsRecord => "RightsRecord",
        TypeId::ArtifactIdentity => "ArtifactIdentity",
        TypeId::ComponentIdentity => "ComponentIdentity",
        TypeId::SourceIdentity => "SourceIdentity",
        TypeId::LogicalModelIdentity => "LogicalModelIdentity",
        TypeId::ExecutionArtifactIdentity => "ExecutionArtifactIdentity",
        TypeId::SelectedExecutionArtifact => "SelectedExecutionArtifact",
        TypeId::SubjectIdentity => "SubjectIdentity",
        TypeId::ComponentAcquisitionFacts => "ComponentAcquisitionFacts",
        TypeId::SanitizedBuildRecipe => "SanitizedBuildRecipe",
        TypeId::SanitizedToolchainIdentity => "SanitizedToolchainIdentity",
        TypeId::RedactedEnvironment => "RedactedEnvironment",
        TypeId::AcceleratorInventory => "AcceleratorInventory",
        TypeId::AcceleratorRecord => "AcceleratorRecord",
        TypeId::MemoryPoolRecord => "MemoryPoolRecord",
        TypeId::SanitizedInvocation => "SanitizedInvocation",
        TypeId::InvocationRecord => "InvocationRecord",
        TypeId::ScenarioEvidence => "ScenarioEvidence",
        TypeId::ExecutionLeg => "ExecutionLeg",
        TypeId::ArtifactTarget => "ArtifactTarget",
        TypeId::LifecycleIterationSample => "LifecycleIterationSample",
        TypeId::FailureObservation => "FailureObservation",
        TypeId::ScenarioMeasurements => "ScenarioMeasurements",
        TypeId::Milliseconds => "Milliseconds",
        TypeId::ByteCount => "ByteCount",
        TypeId::PoolMemoryBytes => "PoolMemoryBytes",
        TypeId::RealTimeFactor => "RealTimeFactor",
        TypeId::ComparisonFacts => "ComparisonFacts",
        TypeId::SourceRevision => "SourceRevision",
        TypeId::PolicyExpectation => "PolicyExpectation",
        TypeId::ReferenceState => "ReferenceState",
        TypeId::DigestEncoding => "DigestEncoding",
        TypeId::Notice => "Notice",
        TypeId::ConversionIdentity => "ConversionIdentity",
        TypeId::Acquisition => "Acquisition",
        TypeId::BuildRecipeOption => "BuildRecipeOption",
        TypeId::ToolchainRevision => "ToolchainRevision",
        TypeId::BuildEnvironment => "BuildEnvironment",
        TypeId::BuildOutcome => "BuildOutcome",
        TypeId::InvocationConversion => "InvocationConversion",
        TypeId::InvocationTarget => "InvocationTarget",
        TypeId::FixtureIdentity => "FixtureIdentity",
        TypeId::InvocationOption => "InvocationOption",
        TypeId::ScenarioInput => "ScenarioInput",
        TypeId::ScenarioSetup => "ScenarioSetup",
        TypeId::ScenarioOutcome => "ScenarioOutcome",
        TypeId::ProcessTermination => "ProcessTermination",
        TypeId::EvidenceArtifact => "EvidenceArtifact",
        TypeId::AccessClass => "AccessClass",
        TypeId::PrivacyClass => "PrivacyClass",
    }
}

#[derive(Clone, Copy)]
enum EnumId {
    DocumentKind,
    FixtureKind,
    MediaClass,
    DurationBucket,
    AssertionKind,
    RedistributionStatus,
    ComponentRole,
    ExecutionArtifactOwner,
    ArtifactTargetRole,
    ExecutionRole,
    OperatingSystem,
    Architecture,
    MemoryDomain,
    AcceleratorClass,
    ScenarioKind,
    LegKind,
    FailureCategory,
    UnitKind,
    OperationMode,
    CompileMode,
    NotAttemptedReason,
    UnavailableReason,
    MeasurementUnit,
}

#[derive(Clone, Copy)]
enum PrimitiveId {
    Sha256Digest,
    ImmutableRevision,
    SafeToken,
    OpaqueId,
    SafeReferenceId,
    PortablePathSegmentId,
    PortableRelativeRef,
    EvidenceArtifactStorageKey,
    LanguageTag,
}

#[derive(Clone, Copy)]
enum IntegerId {
    JsonSafe,
    PositiveSize,
    UnixMillis,
    AttemptNumber,
    ExitCode,
    SignalNumber,
    IterationCount,
    ThreadCount,
    PositiveDenominator,
    LiteralOne,
}

#[derive(Clone, Copy)]
enum AtomKind {
    Type(TypeId),
    Enum(EnumId),
    Primitive(PrimitiveId),
    Integer(IntegerId),
    Bool,
}

#[derive(Clone, Copy)]
enum ValueKind {
    Atom(AtomKind),
    Array {
        element: AtomKind,
        minimum: usize,
        maximum: usize,
        ordered: bool,
    },
    Observation(AtomKind),
}

#[derive(Clone, Copy)]
enum TypedMark {
    Record(TypeId),
    Sum(TypeId, &'static str),
    Array(AtomKind),
    Observation(&'static str),
    Enum(EnumId),
    Primitive(PrimitiveId),
    Integer(IntegerId),
    Bool,
    Discriminator(&'static str),
}

struct FieldSpec {
    name: &'static str,
    kind: ValueKind,
}

struct VariantSpec {
    name: &'static str,
    fields: &'static [FieldSpec],
}

macro_rules! atom {
    ($atom:expr) => {
        ValueKind::Atom($atom)
    };
}

macro_rules! array {
    ($atom:expr, $minimum:expr, $maximum:expr) => {
        ValueKind::Array {
            element: $atom,
            minimum: $minimum,
            maximum: $maximum,
            ordered: false,
        }
    };
}

macro_rules! ordered {
    ($atom:expr, $minimum:expr, $maximum:expr) => {
        ValueKind::Array {
            element: $atom,
            minimum: $minimum,
            maximum: $maximum,
            ordered: true,
        }
    };
}

macro_rules! observation {
    ($atom:expr) => {
        ValueKind::Observation($atom)
    };
}

macro_rules! fields {
    ($($name:literal => $kind:expr),* $(,)?) => {
        &[$(FieldSpec { name: $name, kind: $kind }),*]
    };
}

macro_rules! variants {
    ($($name:literal => $fields:expr),* $(,)?) => {
        &[$(VariantSpec { name: $name, fields: $fields }),*]
    };
}

fn record_fields(type_id: TypeId) -> Option<&'static [FieldSpec]> {
    let fields: &'static [FieldSpec] = match type_id {
        TypeId::FixtureDocument => fields![
            "schema_version" => atom!(AtomKind::Integer(IntegerId::LiteralOne)),
            "document_kind" => atom!(AtomKind::Enum(EnumId::DocumentKind)),
            "fixture_id" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
            "fixture_version" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
            "fixture_kind" => atom!(AtomKind::Enum(EnumId::FixtureKind)),
            "input_identity" => atom!(AtomKind::Type(TypeId::InputIdentity)),
            "source" => atom!(AtomKind::Type(TypeId::FixtureSource)),
            "privacy_class" => atom!(AtomKind::Type(TypeId::PrivacyClass)),
            "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
            "expected_policy_ref" => atom!(AtomKind::Primitive(PrimitiveId::PortableRelativeRef)),
        ],
        TypeId::ExpectedPolicyDocument => fields![
            "schema_version" => atom!(AtomKind::Integer(IntegerId::LiteralOne)),
            "document_kind" => atom!(AtomKind::Enum(EnumId::DocumentKind)),
            "fixture_id" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
            "fixture_version" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
            "fixture_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "expectation" => atom!(AtomKind::Type(TypeId::PolicyExpectation)),
            "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
        ],
        TypeId::RunDocument => fields![
            "schema_version" => atom!(AtomKind::Integer(IntegerId::LiteralOne)),
            "document_kind" => atom!(AtomKind::Enum(EnumId::DocumentKind)),
            "run_id" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
            "recorded_at_unix_ms" => atom!(AtomKind::Integer(IntegerId::UnixMillis)),
            "runner" => atom!(AtomKind::Type(TypeId::ComponentIdentity)),
            "subjects" => array!(AtomKind::Type(TypeId::SubjectIdentity), MIN_RUN_SUBJECTS, MAX_RUN_SUBJECTS),
            "component_acquisitions" => array!(AtomKind::Type(TypeId::ComponentAcquisitionFacts), MIN_RUN_COMPONENT_ACQUISITIONS, MAX_RUN_COMPONENT_ACQUISITIONS),
            "environment" => atom!(AtomKind::Type(TypeId::RedactedEnvironment)),
            "invocations" => array!(AtomKind::Type(TypeId::InvocationRecord), MIN_RUN_INVOCATIONS, MAX_RUN_INVOCATIONS),
            "scenarios" => array!(AtomKind::Type(TypeId::ScenarioEvidence), MIN_RUN_SCENARIOS, MAX_RUN_SCENARIOS),
            "evidence_artifacts" => array!(AtomKind::Type(TypeId::EvidenceArtifact), MIN_RUN_EVIDENCE_ARTIFACTS, MAX_RUN_EVIDENCE_ARTIFACTS),
            "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
        ],
        TypeId::IndexEntryDocument => fields![
            "schema_version" => atom!(AtomKind::Integer(IntegerId::LiteralOne)),
            "document_kind" => atom!(AtomKind::Enum(EnumId::DocumentKind)),
            "run_id" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
            "run_document_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "run_storage_ref" => atom!(AtomKind::Primitive(PrimitiveId::PortableRelativeRef)),
            "recorded_at_unix_ms" => atom!(AtomKind::Integer(IntegerId::UnixMillis)),
            "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
        ],
        TypeId::InputIdentity => fields![
            "content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "size_bytes" => atom!(AtomKind::Integer(IntegerId::PositiveSize)),
            "media_class" => atom!(AtomKind::Enum(EnumId::MediaClass)),
            "duration_bucket" => atom!(AtomKind::Enum(EnumId::DurationBucket)),
            "language_tags" => array!(AtomKind::Primitive(PrimitiveId::LanguageTag), MIN_LANGUAGE_TAGS, MAX_LANGUAGE_TAGS),
        ],
        TypeId::FixtureSource => fields![
            "source_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "identity" => atom!(AtomKind::Type(TypeId::SourceRevision)),
            "rights" => atom!(AtomKind::Type(TypeId::RightsRecord)),
        ],
        TypeId::ReferenceSourceIdentity => fields![
            "source_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "identity" => atom!(AtomKind::Type(TypeId::SourceRevision)),
        ],
        TypeId::RightsRecord => fields![
            "license_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "review_reference_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "redistribution_status" => atom!(AtomKind::Enum(EnumId::RedistributionStatus)),
            "notice" => atom!(AtomKind::Type(TypeId::Notice)),
        ],
        TypeId::ArtifactIdentity => fields![
            "artifact_ref" => atom!(AtomKind::Primitive(PrimitiveId::PortableRelativeRef)),
            "size_bytes" => atom!(AtomKind::Integer(IntegerId::PositiveSize)),
            "sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "metadata_access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
            "rights" => atom!(AtomKind::Type(TypeId::RightsRecord)),
        ],
        TypeId::ComponentIdentity => fields![
            "component_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "artifacts" => array!(AtomKind::Type(TypeId::ArtifactIdentity), MIN_COMPONENT_ARTIFACTS, MAX_COMPONENT_ARTIFACTS),
            "artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "own_metadata_access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
            "rights" => atom!(AtomKind::Type(TypeId::RightsRecord)),
        ],
        TypeId::SourceIdentity => fields![
            "source_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "identity" => atom!(AtomKind::Type(TypeId::SourceRevision)),
            "artifacts" => array!(AtomKind::Type(TypeId::ArtifactIdentity), MIN_SOURCE_ARTIFACTS, MAX_SOURCE_ARTIFACTS),
            "artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "metadata_access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
            "rights" => atom!(AtomKind::Type(TypeId::RightsRecord)),
        ],
        TypeId::LogicalModelIdentity => fields![
            "component_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "component_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
        ],
        TypeId::ExecutionArtifactIdentity => fields![
            "owner" => atom!(AtomKind::Enum(EnumId::ExecutionArtifactOwner)),
            "execution_format_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "relevant_quantization_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "selected_artifacts" => array!(AtomKind::Type(TypeId::SelectedExecutionArtifact), MIN_SELECTED_EXECUTION_ARTIFACTS, MAX_SELECTED_EXECUTION_ARTIFACTS),
            "selected_artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
        ],
        TypeId::SelectedExecutionArtifact => fields![
            "artifact_ref" => atom!(AtomKind::Primitive(PrimitiveId::PortableRelativeRef)),
            "sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "size_bytes" => atom!(AtomKind::Integer(IntegerId::PositiveSize)),
            "execution_role" => atom!(AtomKind::Enum(EnumId::ExecutionRole)),
        ],
        TypeId::SubjectIdentity => fields![
            "subject_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "logical_model" => atom!(AtomKind::Type(TypeId::LogicalModelIdentity)),
            "model" => atom!(AtomKind::Type(TypeId::ComponentIdentity)),
            "runtime" => atom!(AtomKind::Type(TypeId::ComponentIdentity)),
            "conversion" => atom!(AtomKind::Type(TypeId::ConversionIdentity)),
            "execution_artifact" => atom!(AtomKind::Type(TypeId::ExecutionArtifactIdentity)),
            "sources" => array!(AtomKind::Type(TypeId::SourceIdentity), MIN_SUBJECT_SOURCES, MAX_SUBJECT_SOURCES),
            "implementation_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
        ],
        TypeId::ComponentAcquisitionFacts => fields![
            "component_role" => atom!(AtomKind::Enum(EnumId::ComponentRole)),
            "component_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "component_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "component_artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "acquisition" => atom!(AtomKind::Type(TypeId::Acquisition)),
        ],
        TypeId::SanitizedBuildRecipe => fields![
            "recipe_template_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "recipe_template_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "input_artifact_content_set_sha256s" => array!(AtomKind::Primitive(PrimitiveId::Sha256Digest), MIN_RECIPE_INPUT_DIGESTS, MAX_RECIPE_INPUT_DIGESTS),
            "options" => array!(AtomKind::Type(TypeId::BuildRecipeOption), MIN_BUILD_RECIPE_OPTIONS, MAX_BUILD_RECIPE_OPTIONS),
            "canonical_recipe_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
        ],
        TypeId::SanitizedToolchainIdentity => fields![
            "tool_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "version_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "target_os" => atom!(AtomKind::Enum(EnumId::OperatingSystem)),
            "target_arch" => atom!(AtomKind::Enum(EnumId::Architecture)),
            "revision_state" => atom!(AtomKind::Type(TypeId::ToolchainRevision)),
        ],
        TypeId::RedactedEnvironment => fields![
            "os" => atom!(AtomKind::Enum(EnumId::OperatingSystem)),
            "arch" => atom!(AtomKind::Enum(EnumId::Architecture)),
            "os_version_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "cpu_family_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "accelerator_inventory" => observation!(AtomKind::Type(TypeId::AcceleratorInventory)),
            "memory_pools" => array!(AtomKind::Type(TypeId::MemoryPoolRecord), MIN_ENVIRONMENT_MEMORY_POOLS, MAX_ENVIRONMENT_MEMORY_POOLS),
        ],
        TypeId::AcceleratorInventory => fields![
            "accelerators" => array!(AtomKind::Type(TypeId::AcceleratorRecord), MIN_ACCELERATORS, MAX_ACCELERATORS),
        ],
        TypeId::AcceleratorRecord => fields![
            "accelerator_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "class" => atom!(AtomKind::Enum(EnumId::AcceleratorClass)),
            "vendor_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "family_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "driver_version_id" => observation!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "runtime_version_id" => observation!(AtomKind::Primitive(PrimitiveId::SafeToken)),
        ],
        TypeId::MemoryPoolRecord => fields![
            "pool_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "domain" => atom!(AtomKind::Enum(EnumId::MemoryDomain)),
            "accelerator_ids" => array!(AtomKind::Primitive(PrimitiveId::OpaqueId), MIN_MEMORY_POOL_ACCELERATOR_IDS, MAX_MEMORY_POOL_ACCELERATOR_IDS),
            "installed" => observation!(AtomKind::Type(TypeId::ByteCount)),
            "usable" => observation!(AtomKind::Type(TypeId::ByteCount)),
        ],
        TypeId::SanitizedInvocation => fields![
            "invocation_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "command_template_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "command_template_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "runner_artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "subject_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "logical_model" => atom!(AtomKind::Type(TypeId::LogicalModelIdentity)),
            "runtime_artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "conversion" => atom!(AtomKind::Type(TypeId::InvocationConversion)),
            "execution_artifact" => atom!(AtomKind::Type(TypeId::ExecutionArtifactIdentity)),
            "target" => atom!(AtomKind::Type(TypeId::InvocationTarget)),
            "fixture_identity" => atom!(AtomKind::Type(TypeId::FixtureIdentity)),
            "options" => array!(AtomKind::Type(TypeId::InvocationOption), MIN_INVOCATION_OPTIONS, MAX_INVOCATION_OPTIONS),
        ],
        TypeId::InvocationRecord => fields![
            "invocation" => atom!(AtomKind::Type(TypeId::SanitizedInvocation)),
            "sanitized_invocation_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
        ],
        TypeId::ScenarioEvidence => fields![
            "scenario" => atom!(AtomKind::Enum(EnumId::ScenarioKind)),
            "attempt_number" => atom!(AtomKind::Integer(IntegerId::AttemptNumber)),
            "input" => atom!(AtomKind::Type(TypeId::ScenarioInput)),
            "setup" => atom!(AtomKind::Type(TypeId::ScenarioSetup)),
            "execution_legs" => ordered!(AtomKind::Type(TypeId::ExecutionLeg), MIN_EXECUTION_LEGS, MAX_EXECUTION_LEGS),
        ],
        TypeId::ExecutionLeg => fields![
            "leg_kind" => atom!(AtomKind::Enum(EnumId::LegKind)),
            "invocation_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "outcome" => observation!(AtomKind::Type(TypeId::ScenarioOutcome)),
            "measurements" => atom!(AtomKind::Type(TypeId::ScenarioMeasurements)),
            "comparison" => observation!(AtomKind::Type(TypeId::ComparisonFacts)),
        ],
        TypeId::ArtifactTarget => fields![
            "component_role" => atom!(AtomKind::Enum(EnumId::ArtifactTargetRole)),
            "component_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "component_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "artifact_ref" => atom!(AtomKind::Primitive(PrimitiveId::PortableRelativeRef)),
            "artifact_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
        ],
        TypeId::LifecycleIterationSample => fields![
            "iteration_number" => atom!(AtomKind::Integer(IntegerId::IterationCount)),
            "post_load_memory" => observation!(AtomKind::Type(TypeId::PoolMemoryBytes)),
            "post_unload_memory" => observation!(AtomKind::Type(TypeId::PoolMemoryBytes)),
        ],
        TypeId::FailureObservation => fields![
            "category" => atom!(AtomKind::Enum(EnumId::FailureCategory)),
            "runner_code" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
        ],
        TypeId::ScenarioMeasurements => fields![
            "cold_start_duration" => observation!(AtomKind::Type(TypeId::Milliseconds)),
            "load_duration" => observation!(AtomKind::Type(TypeId::Milliseconds)),
            "input_audio_duration" => observation!(AtomKind::Type(TypeId::Milliseconds)),
            "inference_duration" => observation!(AtomKind::Type(TypeId::Milliseconds)),
            "cancellation_latency" => observation!(AtomKind::Type(TypeId::Milliseconds)),
            "unload_duration" => observation!(AtomKind::Type(TypeId::Milliseconds)),
            "peak_memory" => observation!(AtomKind::Type(TypeId::PoolMemoryBytes)),
            "steady_memory" => observation!(AtomKind::Type(TypeId::PoolMemoryBytes)),
            "real_time_factor" => observation!(AtomKind::Type(TypeId::RealTimeFactor)),
        ],
        TypeId::Milliseconds => fields![
            "value" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "unit" => atom!(AtomKind::Enum(EnumId::MeasurementUnit)),
            "method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
        ],
        TypeId::ByteCount => fields![
            "value" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "unit" => atom!(AtomKind::Enum(EnumId::MeasurementUnit)),
            "method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
        ],
        TypeId::PoolMemoryBytes => fields![
            "pool_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            "value" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "unit" => atom!(AtomKind::Enum(EnumId::MeasurementUnit)),
            "method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
        ],
        TypeId::RealTimeFactor => fields![
            "numerator_runtime_ms" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "denominator_audio_ms" => atom!(AtomKind::Integer(IntegerId::PositiveDenominator)),
            "unit" => atom!(AtomKind::Enum(EnumId::MeasurementUnit)),
            "method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
        ],
        TypeId::ComparisonFacts => fields![
            "algorithm_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            "algorithm_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "normalization_policy_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "normalization_policy_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            "unit_kind" => atom!(AtomKind::Enum(EnumId::UnitKind)),
            "digest_encoding" => atom!(AtomKind::Type(TypeId::DigestEncoding)),
            "selected_artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "reference_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "hypothesis_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            "digest_export_review_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
            "reference_unit_count" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "hypothesis_unit_count" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "insertion_count" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "deletion_count" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "substitution_count" => atom!(AtomKind::Integer(IntegerId::JsonSafe)),
            "exact_match" => atom!(AtomKind::Bool),
        ],
        _ => return None,
    };
    Some(fields)
}

fn sum_variants(type_id: TypeId) -> Option<&'static [VariantSpec]> {
    let variants: &'static [VariantSpec] = match type_id {
        TypeId::SourceRevision => variants![
            "immutable_revision" => fields![
                "revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            ],
            "content_digest" => fields![
                "sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            ],
        ],
        TypeId::PolicyExpectation => variants![
            "reference_comparison" => fields![
                "assertion_kind" => atom!(AtomKind::Enum(EnumId::AssertionKind)),
                "reference_state" => atom!(AtomKind::Type(TypeId::ReferenceState)),
                "normalization_policy_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "normalization_policy_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
                "unit_kind" => atom!(AtomKind::Enum(EnumId::UnitKind)),
                "digest_encoding" => atom!(AtomKind::Type(TypeId::DigestEncoding)),
            ],
            "structural" => fields![
                "assertion_kind" => atom!(AtomKind::Enum(EnumId::AssertionKind)),
            ],
        ],
        TypeId::ReferenceState => variants![
            "available" => fields![
                "reference_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
                "source" => atom!(AtomKind::Type(TypeId::ReferenceSourceIdentity)),
                "rights" => atom!(AtomKind::Type(TypeId::RightsRecord)),
                "privacy_class" => atom!(AtomKind::Type(TypeId::PrivacyClass)),
                "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
            ],
            "withheld" => fields![
                "controlled_reference_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "reference_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
                "source" => atom!(AtomKind::Type(TypeId::ReferenceSourceIdentity)),
                "rights" => atom!(AtomKind::Type(TypeId::RightsRecord)),
                "privacy_class" => atom!(AtomKind::Type(TypeId::PrivacyClass)),
                "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
            ],
        ],
        TypeId::DigestEncoding => variants![
            "canonical_json_string_array" => fields![
                "encoding_version" => atom!(AtomKind::Integer(IntegerId::LiteralOne)),
            ],
        ],
        TypeId::Notice => variants![
            "not_required" => fields!["review_reference_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId))],
            "pending" => fields!["review_reference_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId))],
            "present" => fields![
                "review_reference_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "notice_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            ],
        ],
        TypeId::ConversionIdentity => variants![
            "not_used" => fields![],
            "used" => fields!["component" => atom!(AtomKind::Type(TypeId::ComponentIdentity))],
        ],
        TypeId::Acquisition => variants![
            "source_build" => ACQUISITION_FIELDS,
            "prebuilt" => fields![
                "source" => atom!(AtomKind::Type(TypeId::SourceIdentity)),
                "bundle_size" => observation!(AtomKind::Type(TypeId::ByteCount)),
                "acquired_artifact_content_set_sha256" => observation!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            ],
            "generated_conversion" => ACQUISITION_FIELDS,
        ],
        TypeId::BuildRecipeOption => variants![
            "feature" => fields![
                "feature_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
                "enabled" => atom!(AtomKind::Bool),
            ],
            "target" => fields![
                "os" => atom!(AtomKind::Enum(EnumId::OperatingSystem)),
                "arch" => atom!(AtomKind::Enum(EnumId::Architecture)),
            ],
            "profile" => fields!["profile_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken))],
            "compile_mode" => fields!["mode" => atom!(AtomKind::Enum(EnumId::CompileMode))],
        ],
        TypeId::ToolchainRevision => variants![
            "pinned_source" => fields!["revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision))],
            "release_only" => fields!["review_reference_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId))],
        ],
        TypeId::BuildEnvironment => variants![
            "same_as_run" => fields![],
            "redacted_build_host" => fields![
                "os" => atom!(AtomKind::Enum(EnumId::OperatingSystem)),
                "arch" => atom!(AtomKind::Enum(EnumId::Architecture)),
                "os_version_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
                "cpu_family_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
            ],
        ],
        TypeId::BuildOutcome => variants![
            "completed" => fields![],
            "failed" => fields!["failure" => atom!(AtomKind::Type(TypeId::FailureObservation))],
        ],
        TypeId::InvocationConversion => variants![
            "not_used" => fields![],
            "used" => fields!["artifact_content_set_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest))],
        ],
        TypeId::InvocationTarget => variants![
            "cpu" => fields!["memory_pool_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId))],
            "accelerator" => fields![
                "accelerator_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
                "provider_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
                "memory_pool_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
            ],
        ],
        TypeId::FixtureIdentity | TypeId::ScenarioInput => variants![
            "none" => fields![],
            "fixture" => FIXTURE_IDENTITY_FIELDS,
        ],
        TypeId::InvocationOption => variants![
            "thread_count" => fields!["value" => atom!(AtomKind::Integer(IntegerId::ThreadCount))],
            "feature" => fields![
                "feature_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeToken)),
                "enabled" => atom!(AtomKind::Bool),
            ],
            "operation_mode" => fields!["mode" => atom!(AtomKind::Enum(EnumId::OperationMode))],
        ],
        TypeId::ScenarioSetup => variants![
            "none" => fields![],
            "oom_injection" => fields![
                "method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "method_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
                "budget" => atom!(AtomKind::Type(TypeId::PoolMemoryBytes)),
            ],
            "corrupt_artifact" => fields![
                "target" => atom!(AtomKind::Type(TypeId::ArtifactTarget)),
                "mutation_method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "mutation_method_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
                "corrupted_artifact_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
            ],
            "crash_trigger" => fields![
                "trigger_method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "trigger_method_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
            ],
            "repeated_lifecycle" => fields![
                "method_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
                "method_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
                "iteration_count" => atom!(AtomKind::Integer(IntegerId::IterationCount)),
                "iteration_samples" => ordered!(AtomKind::Type(TypeId::LifecycleIterationSample), MIN_LIFECYCLE_ITERATION_SAMPLES, MAX_LIFECYCLE_ITERATION_SAMPLES),
            ],
        ],
        TypeId::ScenarioOutcome => variants![
            "completed" => fields![],
            "cancelled" => fields![],
            "failed" => fields!["failure" => atom!(AtomKind::Type(TypeId::FailureObservation))],
            "terminated" => fields![
                "failure" => atom!(AtomKind::Type(TypeId::FailureObservation)),
                "termination" => atom!(AtomKind::Type(TypeId::ProcessTermination)),
            ],
        ],
        TypeId::ProcessTermination => variants![
            "exit_code" => fields!["code" => atom!(AtomKind::Integer(IntegerId::ExitCode))],
            "signal" => fields!["number" => atom!(AtomKind::Integer(IntegerId::SignalNumber))],
            "terminated_without_code" => fields![],
        ],
        TypeId::EvidenceArtifact => variants![
            "normalized_output_digest" => NORMALIZED_OUTPUT_FIELDS,
            "event_digest" => OPAQUE_ARTIFACT_FIELDS,
            "measurement_digest" => OPAQUE_ARTIFACT_FIELDS,
            "build_manifest_digest" => OPAQUE_ARTIFACT_FIELDS,
            "notice_digest" => OPAQUE_ARTIFACT_FIELDS,
        ],
        TypeId::AccessClass => variants![
            "repository_safe" => fields![],
            "controlled" => fields![],
            "withheld" => fields![],
        ],
        TypeId::PrivacyClass => variants![
            "public_non_sensitive" => fields![],
            "non_personal_controlled" => fields![],
            "consented_restricted" => fields![],
            "withheld" => fields![],
        ],
        _ => return None,
    };
    Some(variants)
}

const ACQUISITION_FIELDS: &[FieldSpec] = fields![
    "source" => atom!(AtomKind::Type(TypeId::SourceIdentity)),
    "recipe" => atom!(AtomKind::Type(TypeId::SanitizedBuildRecipe)),
    "toolchains" => array!(AtomKind::Type(TypeId::SanitizedToolchainIdentity), MIN_ACQUISITION_TOOLCHAINS, MAX_ACQUISITION_TOOLCHAINS),
    "build_environment" => atom!(AtomKind::Type(TypeId::BuildEnvironment)),
    "build_outcome" => observation!(AtomKind::Type(TypeId::BuildOutcome)),
    "clean_build_duration" => observation!(AtomKind::Type(TypeId::Milliseconds)),
    "bundle_size" => observation!(AtomKind::Type(TypeId::ByteCount)),
    "acquired_artifact_content_set_sha256" => observation!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
];

const FIXTURE_IDENTITY_FIELDS: &[FieldSpec] = fields![
    "fixture_id" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
    "fixture_version" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
    "content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "fixture_document_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "expected_policy_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
];

const OPAQUE_ARTIFACT_FIELDS: &[FieldSpec] = fields![
    "sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "size_bytes" => atom!(AtomKind::Integer(IntegerId::PositiveSize)),
    "storage_key" => atom!(AtomKind::Primitive(PrimitiveId::EvidenceArtifactStorageKey)),
    "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
];

const NORMALIZED_OUTPUT_FIELDS: &[FieldSpec] = fields![
    "scenario" => atom!(AtomKind::Enum(EnumId::ScenarioKind)),
    "attempt_number" => atom!(AtomKind::Integer(IntegerId::AttemptNumber)),
    "leg_kind" => atom!(AtomKind::Enum(EnumId::LegKind)),
    "invocation_id" => atom!(AtomKind::Primitive(PrimitiveId::OpaqueId)),
    "fixture_id" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
    "fixture_version" => atom!(AtomKind::Primitive(PrimitiveId::PortablePathSegmentId)),
    "fixture_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "fixture_document_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "policy_document_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "normalization_policy_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
    "normalization_policy_revision" => atom!(AtomKind::Primitive(PrimitiveId::ImmutableRevision)),
    "unit_kind" => atom!(AtomKind::Enum(EnumId::UnitKind)),
    "digest_encoding" => atom!(AtomKind::Type(TypeId::DigestEncoding)),
    "normalized_content_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "digest_review_id" => atom!(AtomKind::Primitive(PrimitiveId::SafeReferenceId)),
    "artifact_sha256" => atom!(AtomKind::Primitive(PrimitiveId::Sha256Digest)),
    "size_bytes" => atom!(AtomKind::Integer(IntegerId::PositiveSize)),
    "storage_key" => atom!(AtomKind::Primitive(PrimitiveId::EvidenceArtifactStorageKey)),
    "access_class" => atom!(AtomKind::Type(TypeId::AccessClass)),
];

#[cfg(test)]
pub(crate) struct SchemaCatalogEntry {
    pub(crate) name: &'static str,
    pub(crate) normalized_shape: String,
}

#[cfg(test)]
pub(crate) fn schema_catalog() -> Vec<SchemaCatalogEntry> {
    TYPE_IDS
        .iter()
        .map(|type_id| SchemaCatalogEntry {
            name: type_name(*type_id),
            normalized_shape: normalized_shape(*type_id),
        })
        .collect()
}

#[cfg(test)]
fn normalized_shape(type_id: TypeId) -> String {
    if let Some(fields) = record_fields(type_id) {
        return fields
            .iter()
            .map(|field| {
                format!(
                    "{}:{}",
                    field.name,
                    catalog_wire_type(type_id, field.name, field.kind)
                )
            })
            .collect::<Vec<_>>()
            .join(";");
    }
    sum_variants(type_id)
        .into_iter()
        .flatten()
        .map(|variant| {
            let fields = variant
                .fields
                .iter()
                .map(|field| {
                    format!(
                        "{}:{}",
                        field.name,
                        catalog_wire_type(type_id, field.name, field.kind)
                    )
                })
                .collect::<Vec<_>>()
                .join(";");
            format!("{}{{{fields}}}", variant.name)
        })
        .collect::<Vec<_>>()
        .join("|")
}

#[cfg(test)]
pub(crate) struct SchemaFieldEntry {
    pub(crate) owner: &'static str,
    pub(crate) variant: Option<String>,
    pub(crate) field: String,
    pub(crate) wire_type: String,
    pub(crate) json_kind: &'static str,
    pub(crate) cardinality: String,
    pub(crate) declaration_rank: usize,
    pub(crate) error_owner: String,
}

#[cfg(test)]
pub(crate) fn field_catalog() -> Vec<SchemaFieldEntry> {
    let mut output = Vec::new();
    for type_id in TYPE_IDS {
        let owner = type_name(type_id);
        if let Some(fields) = record_fields(type_id) {
            for (rank, field) in fields.iter().enumerate() {
                output.push(field_catalog_entry(
                    type_id,
                    owner,
                    None,
                    field,
                    rank,
                    owner.to_owned(),
                ));
            }
        } else if let Some(variants) = sum_variants(type_id) {
            for variant in variants {
                let error_owner = format!("{owner}::{}", variant.name);
                output.push(SchemaFieldEntry {
                    owner,
                    variant: Some(variant.name.to_owned()),
                    field: "kind".to_owned(),
                    wire_type: format!("tag({})", variant.name),
                    json_kind: "string",
                    cardinality: "scalar".to_owned(),
                    declaration_rank: 0,
                    error_owner: error_owner.clone(),
                });
                for (rank, field) in variant.fields.iter().enumerate() {
                    output.push(field_catalog_entry(
                        type_id,
                        owner,
                        Some(variant.name),
                        field,
                        rank + 1,
                        error_owner.clone(),
                    ));
                }
            }
        }
    }
    output
}

#[cfg(test)]
fn field_catalog_entry(
    owner_id: TypeId,
    owner: &'static str,
    variant: Option<&'static str>,
    field: &FieldSpec,
    declaration_rank: usize,
    error_owner: String,
) -> SchemaFieldEntry {
    SchemaFieldEntry {
        owner,
        variant: variant.map(str::to_owned),
        field: field.name.to_owned(),
        wire_type: catalog_wire_type(owner_id, field.name, field.kind),
        json_kind: catalog_json_kind(field.name, field.kind),
        cardinality: catalog_cardinality(field.kind),
        declaration_rank,
        error_owner,
    }
}

#[cfg(test)]
fn catalog_wire_type(owner: TypeId, field: &str, kind: ValueKind) -> String {
    if field == "document_kind" {
        let literal = match owner {
            TypeId::FixtureDocument => "fixture",
            TypeId::ExpectedPolicyDocument => "expected_policy",
            TypeId::RunDocument => "run",
            TypeId::IndexEntryDocument => "index_entry",
            _ => "",
        };
        return format!("literal({literal})");
    }
    match kind {
        ValueKind::Atom(atom) => atom_wire_type(atom).to_owned(),
        ValueKind::Array {
            element,
            minimum,
            maximum,
            ordered,
        } => {
            let collection = if ordered { "Ordered" } else { "SortedUnique" };
            format!(
                "{collection}<{},{}..={maximum}>",
                atom_wire_type(element),
                minimum
            )
        }
        ValueKind::Observation(element) => {
            format!("Observation<{}>", atom_wire_type(element))
        }
    }
}

#[cfg(test)]
fn atom_wire_type(atom: AtomKind) -> &'static str {
    match atom {
        AtomKind::Type(type_id) => type_name(type_id),
        AtomKind::Enum(enum_id) => enum_type_name(enum_id),
        AtomKind::Primitive(primitive) => primitive_type_name(primitive),
        AtomKind::Integer(integer) => integer_wire_type(integer),
        AtomKind::Bool => "bool",
    }
}

#[cfg(test)]
fn catalog_json_kind(field: &str, kind: ValueKind) -> &'static str {
    if field == "document_kind" {
        return "string";
    }
    match kind {
        ValueKind::Atom(AtomKind::Type(_)) | ValueKind::Observation(_) => "object",
        ValueKind::Atom(AtomKind::Enum(_)) | ValueKind::Atom(AtomKind::Primitive(_)) => "string",
        ValueKind::Atom(AtomKind::Integer(_)) => "integer",
        ValueKind::Atom(AtomKind::Bool) => "boolean",
        ValueKind::Array { .. } => "array",
    }
}

#[cfg(test)]
fn catalog_cardinality(kind: ValueKind) -> String {
    match kind {
        ValueKind::Array {
            minimum, maximum, ..
        } => format!("{minimum}..={maximum}"),
        _ => "scalar".to_owned(),
    }
}

#[cfg(test)]
const fn enum_type_name(id: EnumId) -> &'static str {
    match id {
        EnumId::DocumentKind => "DocumentKind",
        EnumId::FixtureKind => "FixtureKind",
        EnumId::MediaClass => "MediaClass",
        EnumId::DurationBucket => "DurationBucket",
        EnumId::AssertionKind => "AssertionKind",
        EnumId::RedistributionStatus => "RedistributionStatus",
        EnumId::ComponentRole => "ComponentRole",
        EnumId::ExecutionArtifactOwner => "ExecutionArtifactOwner",
        EnumId::ArtifactTargetRole => "ArtifactTargetRole",
        EnumId::ExecutionRole => "ExecutionRole",
        EnumId::OperatingSystem => "OperatingSystem",
        EnumId::Architecture => "Architecture",
        EnumId::MemoryDomain => "MemoryDomain",
        EnumId::AcceleratorClass => "AcceleratorClass",
        EnumId::ScenarioKind => "ScenarioKind",
        EnumId::LegKind => "LegKind",
        EnumId::FailureCategory => "FailureCategory",
        EnumId::UnitKind => "UnitKind",
        EnumId::OperationMode => "OperationMode",
        EnumId::CompileMode => "CompileMode",
        EnumId::NotAttemptedReason => "NotAttemptedReason",
        EnumId::UnavailableReason => "UnavailableReason",
        EnumId::MeasurementUnit => "MeasurementUnit",
    }
}

#[cfg(test)]
const fn primitive_type_name(id: PrimitiveId) -> &'static str {
    match id {
        PrimitiveId::Sha256Digest => "Sha256Digest",
        PrimitiveId::ImmutableRevision => "ImmutableRevision",
        PrimitiveId::SafeToken => "SafeToken",
        PrimitiveId::OpaqueId => "OpaqueId",
        PrimitiveId::SafeReferenceId => "SafeReferenceId",
        PrimitiveId::PortablePathSegmentId => "PortablePathSegmentId",
        PrimitiveId::PortableRelativeRef => "PortableRelativeRef",
        PrimitiveId::EvidenceArtifactStorageKey => "EvidenceArtifactStorageKey",
        PrimitiveId::LanguageTag => "LanguageTag",
    }
}

#[cfg(test)]
const fn integer_wire_type(id: IntegerId) -> &'static str {
    match id {
        IntegerId::JsonSafe => "JsonSafeU64",
        IntegerId::PositiveSize | IntegerId::PositiveDenominator => "JsonSafeU64<1..=MAX>",
        IntegerId::UnixMillis => "UnixMillis",
        IntegerId::AttemptNumber => "AttemptNumber",
        IntegerId::ExitCode => "ExitCode",
        IntegerId::SignalNumber => "SignalNumber",
        IntegerId::IterationCount => "JsonSafeU64<1..=4096>",
        IntegerId::ThreadCount => "JsonSafeU64<1..=4294967295>",
        IntegerId::LiteralOne => "literal(1)",
    }
}

#[cfg(test)]
pub(crate) struct MaterializationCatalogEntry {
    pub(crate) role: &'static str,
    pub(crate) kind: &'static str,
    pub(crate) variant_count: usize,
    pub(crate) has_infallible_s8_route: bool,
}

#[cfg(test)]
pub(crate) fn materialization_catalog() -> Vec<MaterializationCatalogEntry> {
    TYPE_IDS
        .iter()
        .map(|type_id| {
            let variants = sum_variants(*type_id);
            MaterializationCatalogEntry {
                role: type_name(*type_id),
                kind: if variants.is_some() { "sum" } else { "record" },
                variant_count: variants.map_or(0, <[VariantSpec]>::len),
                has_infallible_s8_route: record_fields(*type_id).is_some() || variants.is_some(),
            }
        })
        .collect()
}

// Validation and the normative structural catalog follow below.

enum Coordinate {
    Field(&'static str),
    Index(usize),
}

fn validate_root(expected: ExpectedRoot, root: &AstValue) -> Result<(), EvidenceError> {
    let object = match root {
        AstValue::Object(object, _) => object,
        _ => {
            return Err(EvidenceError::fixed(
                "evidence.invalid_root",
                "evidence root must be an object",
                "/",
            ));
        }
    };

    let document_kind = member_value(object, "document_kind");
    let schema_version = member_value(object, "schema_version");
    if !matches!(document_kind, Some(AstValue::String(_, _))) {
        return Err(EvidenceError::fixed(
            "evidence.missing_header",
            "evidence header is missing or malformed",
            "/document_kind",
        ));
    }
    if !schema_version.is_some_and(is_integer_number) {
        return Err(EvidenceError::fixed(
            "evidence.missing_header",
            "evidence header is missing or malformed",
            "/schema_version",
        ));
    }
    let Some(AstValue::String(actual_kind, _)) = document_kind else {
        return Err(EvidenceError::fixed(
            "evidence.missing_header",
            "evidence header is missing or malformed",
            "/document_kind",
        ));
    };
    if actual_kind != expected.document_kind() {
        return Err(EvidenceError::fixed(
            "evidence.wrong_document_kind",
            "evidence document kind does not match parser",
            "/document_kind",
        ));
    }
    if !matches!(schema_version, Some(AstValue::Number(number, _)) if number == "1") {
        return Err(EvidenceError::fixed(
            "evidence.unsupported_schema",
            "evidence schema version is unsupported",
            "/schema_version",
        ));
    }

    let mut coordinate = Vec::new();
    if object
        .iter()
        .any(|member| is_foreign_root_field(expected, &member.key))
    {
        let error = owner_sentinel_error(
            &coordinate,
            "/$unknown",
            "evidence.mixed_layers",
            "evidence document layers are mixed",
        )?;
        return Err(error);
    }
    if let Some(error) = validate_prohibited_type(expected.root_type(), root, &mut coordinate)? {
        return Err(error);
    }
    if let Some(error) = validate_unknown_type(expected.root_type(), root, &mut coordinate)? {
        return Err(error);
    }

    for stage in 5_u8..=7 {
        let mut coordinate = Vec::new();
        if let Some(error) = validate_type(
            expected.root_type(),
            root,
            &mut coordinate,
            stage,
            Some(expected),
        )? {
            return Err(error);
        }
    }
    Ok(())
}

fn validate_prohibited_type(
    type_id: TypeId,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };
    if object
        .iter()
        .any(|member| PROHIBITED_FIELDS.contains(&member.key.as_str()))
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }

    if let Some(fields) = record_fields(type_id) {
        return validate_prohibited_fields(fields, object, coordinate);
    }
    let Some(variants) = sum_variants(type_id) else {
        return Ok(None);
    };
    let selected = member_value(object, "kind").and_then(|kind| match kind {
        AstValue::String(kind, _) => variants.iter().find(|variant| variant.name == kind),
        _ => None,
    });
    if let Some(selected) = selected
        && let Some(error) = validate_prohibited_fields(selected.fields, object, coordinate)?
    {
        return Ok(Some(error));
    }
    if selected.is_none()
        && object
            .iter()
            .any(|member| member.key != "kind" && contains_prohibited(&member.value))
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }
    Ok(None)
}

fn validate_prohibited_fields(
    fields: &'static [FieldSpec],
    object: &[AstMember],
    coordinate: &mut Vec<Coordinate>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let owner_length = coordinate.len();
    if object.iter().any(|member| {
        fields
            .iter()
            .find(|field| field.name == member.key)
            .map_or_else(
                || contains_prohibited(&member.value),
                |field| prohibited_belongs_to_owner(field.kind, &member.value),
            )
    }) {
        return owner_sentinel_error(
            &coordinate[..owner_length],
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }
    for field in fields {
        let Some(value) = member_value(object, field.name) else {
            continue;
        };
        push_coordinate(coordinate, Coordinate::Field(field.name))?;
        let nested = validate_prohibited_value(field.kind, value, coordinate, owner_length)?;
        coordinate.pop();
        if nested.is_some() {
            return Ok(nested);
        }
    }
    Ok(None)
}

fn prohibited_belongs_to_owner(kind: ValueKind, value: &AstValue) -> bool {
    match kind {
        ValueKind::Atom(AtomKind::Type(_)) | ValueKind::Observation(_)
            if matches!(value, AstValue::Object(_, _)) =>
        {
            false
        }
        ValueKind::Array { element, .. } => match value {
            AstValue::Array(values, _) => values.iter().any(|value| match element {
                AtomKind::Type(_) if matches!(value, AstValue::Object(_, _)) => false,
                _ => contains_prohibited(value),
            }),
            _ => contains_prohibited(value),
        },
        _ => contains_prohibited(value),
    }
}

fn validate_prohibited_value(
    kind: ValueKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    owner_length: usize,
) -> Result<Option<EvidenceError>, EvidenceError> {
    match kind {
        ValueKind::Atom(AtomKind::Type(type_id)) if matches!(value, AstValue::Object(_, _)) => {
            validate_prohibited_type(type_id, value, coordinate)
        }
        ValueKind::Array { element, .. } => {
            let AstValue::Array(values, _) = value else {
                return prohibited_in_unmatched_value(value, coordinate, owner_length);
            };
            for (index, element_value) in values.iter().enumerate() {
                push_coordinate(coordinate, Coordinate::Index(index))?;
                let nested = match element {
                    AtomKind::Type(type_id) if matches!(element_value, AstValue::Object(_, _)) => {
                        validate_prohibited_type(type_id, element_value, coordinate)?
                    }
                    _ => prohibited_in_unmatched_value(element_value, coordinate, owner_length)?,
                };
                coordinate.pop();
                if nested.is_some() {
                    return Ok(nested);
                }
            }
            Ok(None)
        }
        ValueKind::Observation(element) if matches!(value, AstValue::Object(_, _)) => {
            validate_prohibited_observation(element, value, coordinate)
        }
        _ => prohibited_in_unmatched_value(value, coordinate, owner_length),
    }
}

fn prohibited_in_unmatched_value(
    value: &AstValue,
    coordinate: &[Coordinate],
    owner_length: usize,
) -> Result<Option<EvidenceError>, EvidenceError> {
    if contains_prohibited(value) {
        owner_sentinel_error(
            &coordinate[..owner_length],
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some)
    } else {
        Ok(None)
    }
}

fn validate_prohibited_observation(
    element: AtomKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };
    if object
        .iter()
        .any(|member| PROHIBITED_FIELDS.contains(&member.key.as_str()))
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }
    let selected = member_value(object, "state").and_then(|state| match state {
        AstValue::String(state, _) => match state.as_str() {
            "observed" => Some(("value", element)),
            "not_attempted" => Some(("reason", AtomKind::Enum(EnumId::NotAttemptedReason))),
            "unavailable" => Some(("reason", AtomKind::Enum(EnumId::UnavailableReason))),
            _ => None,
        },
        _ => None,
    });
    if object.iter().any(|member| {
        if member.key == "state" {
            return false;
        }
        match selected {
            Some((payload, payload_kind)) if member.key == payload => {
                prohibited_belongs_to_owner(ValueKind::Atom(payload_kind), &member.value)
            }
            _ => contains_prohibited(&member.value),
        }
    }) {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }
    if let Some((payload, payload_kind)) = selected
        && let Some(payload_value) = member_value(object, payload)
    {
        let owner_length = coordinate.len();
        push_coordinate(coordinate, Coordinate::Field(payload))?;
        let nested = validate_prohibited_value(
            ValueKind::Atom(payload_kind),
            payload_value,
            coordinate,
            owner_length,
        )?;
        coordinate.pop();
        if nested.is_some() {
            return Ok(nested);
        }
    }
    Ok(None)
}

fn validate_unknown_type(
    type_id: TypeId,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };
    if let Some(fields) = record_fields(type_id) {
        return validate_unknown_fields(fields, object, coordinate, &[]);
    }
    let Some(variants) = sum_variants(type_id) else {
        return Ok(None);
    };
    let selected = member_value(object, "kind").and_then(|kind| match kind {
        AstValue::String(kind, _) => variants.iter().find(|variant| variant.name == kind),
        _ => None,
    });
    let fields = selected.map_or(&[][..], |variant| variant.fields);
    validate_unknown_fields(fields, object, coordinate, &["kind"])
}

fn validate_unknown_fields(
    fields: &[FieldSpec],
    object: &[AstMember],
    coordinate: &mut Vec<Coordinate>,
    fixed: &[&str],
) -> Result<Option<EvidenceError>, EvidenceError> {
    if object.iter().any(|member| {
        !fixed.contains(&member.key.as_str())
            && !fields.iter().any(|field| field.name == member.key)
    }) {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.unknown_field",
            "evidence contains an unknown field",
        )
        .map(Some);
    }
    let owner_length = coordinate.len();
    for field in fields {
        let Some(value) = member_value(object, field.name) else {
            continue;
        };
        push_coordinate(coordinate, Coordinate::Field(field.name))?;
        let nested = validate_unknown_value(field.kind, value, coordinate, owner_length)?;
        coordinate.pop();
        if nested.is_some() {
            return Ok(nested);
        }
    }
    Ok(None)
}

fn validate_unknown_value(
    kind: ValueKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    owner_length: usize,
) -> Result<Option<EvidenceError>, EvidenceError> {
    match kind {
        ValueKind::Atom(AtomKind::Type(type_id)) if matches!(value, AstValue::Object(_, _)) => {
            validate_unknown_type(type_id, value, coordinate)
        }
        ValueKind::Array { element, .. } => {
            let AstValue::Array(values, _) = value else {
                return unknown_in_unmatched_value(value, coordinate, owner_length);
            };
            for (index, element_value) in values.iter().enumerate() {
                push_coordinate(coordinate, Coordinate::Index(index))?;
                let nested = match element {
                    AtomKind::Type(type_id) if matches!(element_value, AstValue::Object(_, _)) => {
                        validate_unknown_type(type_id, element_value, coordinate)?
                    }
                    _ => unknown_in_unmatched_value(element_value, coordinate, owner_length)?,
                };
                coordinate.pop();
                if nested.is_some() {
                    return Ok(nested);
                }
            }
            Ok(None)
        }
        ValueKind::Observation(element) if matches!(value, AstValue::Object(_, _)) => {
            validate_unknown_observation(element, value, coordinate)
        }
        _ => unknown_in_unmatched_value(value, coordinate, owner_length),
    }
}

fn unknown_in_unmatched_value(
    value: &AstValue,
    coordinate: &[Coordinate],
    owner_length: usize,
) -> Result<Option<EvidenceError>, EvidenceError> {
    if contains_object_members(value) {
        owner_sentinel_error(
            &coordinate[..owner_length],
            "/$unknown",
            "evidence.unknown_field",
            "evidence contains an unknown field",
        )
        .map(Some)
    } else {
        Ok(None)
    }
}

fn validate_unknown_observation(
    element: AtomKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };
    let selected = member_value(object, "state").and_then(|state| match state {
        AstValue::String(state, _) => match state.as_str() {
            "observed" => Some(("value", element)),
            "not_attempted" => Some(("reason", AtomKind::Enum(EnumId::NotAttemptedReason))),
            "unavailable" => Some(("reason", AtomKind::Enum(EnumId::UnavailableReason))),
            _ => None,
        },
        _ => None,
    });
    let fields = selected
        .map(|(name, kind)| {
            [FieldSpec {
                name,
                kind: ValueKind::Atom(kind),
            }]
        })
        .unwrap_or([FieldSpec {
            name: "state",
            kind: ValueKind::Atom(AtomKind::Bool),
        }]);
    let payload_fields: &[FieldSpec] = if selected.is_some() { &fields } else { &[] };
    validate_unknown_fields(payload_fields, object, coordinate, &["state"])
}

fn materialize_type(type_id: TypeId, value: &AstValue) {
    if let Some(fields) = record_fields(type_id) {
        set_typed_mark(value, TypedMark::Record(type_id));
        let AstValue::Object(object, _) = value else {
            return;
        };
        for (rank, field) in fields.iter().enumerate() {
            if let Some(member) = member_entry(object, field.name) {
                member.rank.set(Some(rank));
                materialize_value(field.kind, &member.value);
            }
        }
        return;
    }

    let Some(variants) = sum_variants(type_id) else {
        return;
    };
    let AstValue::Object(object, _) = value else {
        return;
    };
    let Some(AstValue::String(kind, _)) = member_value(object, "kind") else {
        return;
    };
    let Some(variant) = variants.iter().find(|variant| variant.name == kind) else {
        return;
    };
    set_typed_mark(value, TypedMark::Sum(type_id, variant.name));
    if let Some(member) = member_entry(object, "kind") {
        member.rank.set(Some(0));
        set_typed_mark(&member.value, TypedMark::Discriminator(type_name(type_id)));
    }
    for (rank, field) in variant.fields.iter().enumerate() {
        if let Some(member) = member_entry(object, field.name) {
            member.rank.set(Some(rank + 1));
            materialize_value(field.kind, &member.value);
        }
    }
}

fn materialize_value(kind: ValueKind, value: &AstValue) {
    match kind {
        ValueKind::Atom(atom) => materialize_atom(atom, value),
        ValueKind::Array { element, .. } => {
            set_typed_mark(value, TypedMark::Array(element));
            if let AstValue::Array(values, _) = value {
                for value in values {
                    materialize_atom(element, value);
                }
            }
        }
        ValueKind::Observation(element) => materialize_observation(element, value),
    }
}

fn materialize_atom(kind: AtomKind, value: &AstValue) {
    match kind {
        AtomKind::Type(type_id) => materialize_type(type_id, value),
        AtomKind::Enum(enum_id) => set_typed_mark(value, TypedMark::Enum(enum_id)),
        AtomKind::Primitive(primitive) => set_typed_mark(value, TypedMark::Primitive(primitive)),
        AtomKind::Integer(integer) => set_typed_mark(value, TypedMark::Integer(integer)),
        AtomKind::Bool => set_typed_mark(value, TypedMark::Bool),
    }
}

fn materialize_observation(element: AtomKind, value: &AstValue) {
    let AstValue::Object(object, _) = value else {
        return;
    };
    let Some(AstValue::String(state, _)) = member_value(object, "state") else {
        return;
    };
    let state_literal = match state.as_str() {
        "observed" => "observed",
        "not_attempted" => "not_attempted",
        "unavailable" => "unavailable",
        _ => return,
    };
    set_typed_mark(value, TypedMark::Observation(state_literal));
    if let Some(member) = member_entry(object, "state") {
        member.rank.set(Some(0));
        set_typed_mark(&member.value, TypedMark::Discriminator("Observation"));
    }
    match state_literal {
        "observed" => {
            if let Some(member) = member_entry(object, "value") {
                member.rank.set(Some(1));
                materialize_atom(element, &member.value);
            }
        }
        "not_attempted" => {
            if let Some(member) = member_entry(object, "reason") {
                member.rank.set(Some(1));
                materialize_atom(AtomKind::Enum(EnumId::NotAttemptedReason), &member.value);
            }
        }
        "unavailable" => {
            if let Some(member) = member_entry(object, "reason") {
                member.rank.set(Some(1));
                materialize_atom(AtomKind::Enum(EnumId::UnavailableReason), &member.value);
            }
        }
        _ => {}
    }
}

fn set_typed_mark(value: &AstValue, mark: TypedMark) {
    match value {
        AstValue::Object(_, typed)
        | AstValue::Array(_, typed)
        | AstValue::String(_, typed)
        | AstValue::Number(_, typed)
        | AstValue::Bool(typed)
        | AstValue::Null(typed) => typed.set(Some(mark)),
    }
    spy_typed_materialization();
}

fn validate_type(
    type_id: TypeId,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    stage: u8,
    root: Option<ExpectedRoot>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    if let Some(fields) = record_fields(type_id) {
        validate_record(fields, value, coordinate, stage, root)
    } else if let Some(variants) = sum_variants(type_id) {
        validate_sum(variants, value, coordinate, stage)
    } else {
        Ok(None)
    }
}

fn validate_record(
    fields: &'static [FieldSpec],
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    stage: u8,
    root: Option<ExpectedRoot>,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };

    if stage == 3 {
        if let Some(expected) = root
            && object
                .iter()
                .any(|member| is_foreign_root_field(expected, &member.key))
        {
            return owner_sentinel_error(
                coordinate,
                "/$unknown",
                "evidence.mixed_layers",
                "evidence document layers are mixed",
            )
            .map(Some);
        }
        if object.iter().any(|member| {
            PROHIBITED_FIELDS.contains(&member.key.as_str())
                || (!fields.iter().any(|field| field.name == member.key)
                    && contains_prohibited(&member.value))
        }) {
            return owner_sentinel_error(
                coordinate,
                "/$unknown",
                "evidence.prohibited_field",
                "evidence contains a prohibited field",
            )
            .map(Some);
        }
    }

    if stage == 4
        && object
            .iter()
            .any(|member| !fields.iter().any(|field| field.name == member.key))
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.unknown_field",
            "evidence contains an unknown field",
        )
        .map(Some);
    }

    if stage == 5 {
        for field in fields {
            if member_value(object, field.name).is_none() {
                return field_error(
                    coordinate,
                    field.name,
                    "evidence.missing_field",
                    "evidence is missing a required field",
                )
                .map(Some);
            }
        }
    }

    if stage == 6 {
        for field in fields {
            if member_value(object, field.name)
                .is_some_and(|field_value| !value_has_kind(field_value, field.kind))
            {
                return field_error(
                    coordinate,
                    field.name,
                    "evidence.invalid_type",
                    "evidence field has the wrong JSON type",
                )
                .map(Some);
            }
        }
    }

    if stage == 7 {
        for field in fields {
            if member_value(object, field.name)
                .is_some_and(|field_value| !value_is_valid(field_value, field.kind))
            {
                return field_error(
                    coordinate,
                    field.name,
                    "evidence.invalid_value",
                    "evidence field value is invalid",
                )
                .map(Some);
            }
        }
    }

    for field in fields {
        let Some(field_value) = member_value(object, field.name) else {
            continue;
        };
        if !schema_can_descend(field.kind, field_value) {
            if stage == 3 && contains_prohibited(field_value) {
                return owner_sentinel_error(
                    coordinate,
                    "/$unknown",
                    "evidence.prohibited_field",
                    "evidence contains a prohibited field",
                )
                .map(Some);
            }
            if stage == 4 && contains_object_members(field_value) {
                return owner_sentinel_error(
                    coordinate,
                    "/$unknown",
                    "evidence.unknown_field",
                    "evidence contains an unknown field",
                )
                .map(Some);
            }
        }
        if value_has_kind(field_value, field.kind) {
            push_coordinate(coordinate, Coordinate::Field(field.name))?;
            let nested = validate_value(field.kind, field_value, coordinate, stage)?;
            coordinate.pop();
            if nested.is_some() {
                return Ok(nested);
            }
        }
    }
    Ok(None)
}

fn validate_sum(
    variants: &'static [VariantSpec],
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    stage: u8,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };
    let kind = member_value(object, "kind");
    let selected_for_stage3 = match kind {
        Some(AstValue::String(kind, _)) => variants.iter().find(|variant| variant.name == kind),
        _ => None,
    };
    if stage == 3
        && object.iter().any(|member| {
            PROHIBITED_FIELDS.contains(&member.key.as_str())
                || (member.key != "kind"
                    && !selected_for_stage3.is_some_and(|variant| {
                        variant.fields.iter().any(|field| field.name == member.key)
                    })
                    && contains_prohibited(&member.value))
        })
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }
    if stage == 5 && kind.is_none() {
        return field_error(
            coordinate,
            "kind",
            "evidence.missing_field",
            "evidence is missing a required field",
        )
        .map(Some);
    }
    if stage == 6 && kind.is_some_and(|kind| !matches!(kind, AstValue::String(_, _))) {
        return field_error(
            coordinate,
            "kind",
            "evidence.invalid_type",
            "evidence field has the wrong JSON type",
        )
        .map(Some);
    }
    let selected = match kind {
        Some(AstValue::String(kind, _)) => variants.iter().find(|variant| variant.name == kind),
        _ => None,
    };
    if stage == 4
        && object.iter().any(|member| {
            member.key != "kind"
                && !selected.is_some_and(|variant| {
                    variant.fields.iter().any(|field| field.name == member.key)
                })
        })
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.unknown_field",
            "evidence contains an unknown field",
        )
        .map(Some);
    }
    if stage == 7 && matches!(kind, Some(AstValue::String(_, _))) && selected.is_none() {
        return field_error(
            coordinate,
            "kind",
            "evidence.invalid_value",
            "evidence field value is invalid",
        )
        .map(Some);
    }
    let Some(selected) = selected else {
        return Ok(None);
    };

    if stage == 5 {
        for field in selected.fields {
            if member_value(object, field.name).is_none() {
                return field_error(
                    coordinate,
                    field.name,
                    "evidence.missing_field",
                    "evidence is missing a required field",
                )
                .map(Some);
            }
        }
    }
    if stage == 6 {
        for field in selected.fields {
            if member_value(object, field.name)
                .is_some_and(|field_value| !value_has_kind(field_value, field.kind))
            {
                return field_error(
                    coordinate,
                    field.name,
                    "evidence.invalid_type",
                    "evidence field has the wrong JSON type",
                )
                .map(Some);
            }
        }
    }
    if stage == 7 {
        for field in selected.fields {
            if member_value(object, field.name)
                .is_some_and(|field_value| !value_is_valid(field_value, field.kind))
            {
                return field_error(
                    coordinate,
                    field.name,
                    "evidence.invalid_value",
                    "evidence field value is invalid",
                )
                .map(Some);
            }
        }
    }
    for field in selected.fields {
        let Some(field_value) = member_value(object, field.name) else {
            continue;
        };
        if value_has_kind(field_value, field.kind) {
            push_coordinate(coordinate, Coordinate::Field(field.name))?;
            let nested = validate_value(field.kind, field_value, coordinate, stage)?;
            coordinate.pop();
            if nested.is_some() {
                return Ok(nested);
            }
        }
    }
    Ok(None)
}

fn validate_value(
    kind: ValueKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    stage: u8,
) -> Result<Option<EvidenceError>, EvidenceError> {
    match kind {
        ValueKind::Atom(AtomKind::Type(type_id)) => {
            validate_type(type_id, value, coordinate, stage, None)
        }
        ValueKind::Array { element, .. } => {
            let AstValue::Array(values, _) = value else {
                return Ok(None);
            };
            for (index, value) in values.iter().enumerate() {
                if !atom_has_kind(value, element) {
                    let owner_length = coordinate.len().saturating_sub(1);
                    if stage == 3 && contains_prohibited(value) {
                        return owner_sentinel_error(
                            &coordinate[..owner_length],
                            "/$unknown",
                            "evidence.prohibited_field",
                            "evidence contains a prohibited field",
                        )
                        .map(Some);
                    }
                    if stage == 4 && contains_object_members(value) {
                        return owner_sentinel_error(
                            &coordinate[..owner_length],
                            "/$unknown",
                            "evidence.unknown_field",
                            "evidence contains an unknown field",
                        )
                        .map(Some);
                    }
                }
                push_coordinate(coordinate, Coordinate::Index(index))?;
                if stage == 6 && !atom_has_kind(value, element) {
                    let error = coordinate_error(
                        coordinate,
                        "evidence.invalid_type",
                        "evidence field has the wrong JSON type",
                    )?;
                    coordinate.pop();
                    return Ok(Some(error));
                }
                if stage == 7 && !atom_is_valid(value, element) {
                    let error = coordinate_error(
                        coordinate,
                        "evidence.invalid_value",
                        "evidence field value is invalid",
                    )?;
                    coordinate.pop();
                    return Ok(Some(error));
                }
                let result = validate_atom(element, value, coordinate, stage)?;
                coordinate.pop();
                if result.is_some() {
                    return Ok(result);
                }
            }
            Ok(None)
        }
        ValueKind::Observation(element) => validate_observation(element, value, coordinate, stage),
        _ => Ok(None),
    }
}

fn validate_atom(
    kind: AtomKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    stage: u8,
) -> Result<Option<EvidenceError>, EvidenceError> {
    if let AtomKind::Type(type_id) = kind {
        validate_type(type_id, value, coordinate, stage, None)
    } else {
        Ok(None)
    }
}

fn validate_observation(
    element: AtomKind,
    value: &AstValue,
    coordinate: &mut Vec<Coordinate>,
    stage: u8,
) -> Result<Option<EvidenceError>, EvidenceError> {
    let AstValue::Object(object, _) = value else {
        return Ok(None);
    };
    let state = member_value(object, "state");
    if stage == 3
        && object.iter().any(|member| {
            PROHIBITED_FIELDS.contains(&member.key.as_str())
                || (member.key != "state"
                    && member.key != "value"
                    && member.key != "reason"
                    && contains_prohibited(&member.value))
        })
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.prohibited_field",
            "evidence contains a prohibited field",
        )
        .map(Some);
    }
    if stage == 5 && state.is_none() {
        return field_error(
            coordinate,
            "state",
            "evidence.missing_field",
            "evidence is missing a required field",
        )
        .map(Some);
    }
    if stage == 6 && state.is_some_and(|state| !matches!(state, AstValue::String(_, _))) {
        return field_error(
            coordinate,
            "state",
            "evidence.invalid_type",
            "evidence field has the wrong JSON type",
        )
        .map(Some);
    }
    let variant = match state {
        Some(AstValue::String(state, _)) => state.as_str(),
        _ => return Ok(None),
    };
    let selected_payload = match variant {
        "observed" => Some(("value", element)),
        "not_attempted" => Some(("reason", AtomKind::Enum(EnumId::NotAttemptedReason))),
        "unavailable" => Some(("reason", AtomKind::Enum(EnumId::UnavailableReason))),
        _ => None,
    };
    if stage == 4
        && object.iter().any(|member| {
            member.key != "state"
                && selected_payload.is_none_or(|(payload, _)| member.key != payload)
        })
    {
        return owner_sentinel_error(
            coordinate,
            "/$unknown",
            "evidence.unknown_field",
            "evidence contains an unknown field",
        )
        .map(Some);
    }
    if stage == 7 && !matches!(variant, "observed" | "not_attempted" | "unavailable") {
        return field_error(
            coordinate,
            "state",
            "evidence.invalid_value",
            "evidence field value is invalid",
        )
        .map(Some);
    }
    let Some((payload, payload_kind)) = selected_payload else {
        return Ok(None);
    };
    let payload_value = member_value(object, payload);
    if stage == 5 && payload_value.is_none() {
        return field_error(
            coordinate,
            payload,
            "evidence.missing_field",
            "evidence is missing a required field",
        )
        .map(Some);
    }
    let Some(payload_value) = payload_value else {
        return Ok(None);
    };
    if stage == 6 && !atom_has_kind(payload_value, payload_kind) {
        return field_error(
            coordinate,
            payload,
            "evidence.invalid_type",
            "evidence field has the wrong JSON type",
        )
        .map(Some);
    }
    if stage == 7 && !atom_is_valid(payload_value, payload_kind) {
        return field_error(
            coordinate,
            payload,
            "evidence.invalid_value",
            "evidence field value is invalid",
        )
        .map(Some);
    }
    push_coordinate(coordinate, Coordinate::Field(payload))?;
    let result = validate_atom(payload_kind, payload_value, coordinate, stage)?;
    coordinate.pop();
    Ok(result)
}

fn value_has_kind(value: &AstValue, kind: ValueKind) -> bool {
    match kind {
        ValueKind::Atom(atom) => atom_has_kind(value, atom),
        ValueKind::Array { .. } => matches!(value, AstValue::Array(_, _)),
        ValueKind::Observation(_) => matches!(value, AstValue::Object(_, _)),
    }
}

fn atom_has_kind(value: &AstValue, kind: AtomKind) -> bool {
    match kind {
        AtomKind::Type(_) => matches!(value, AstValue::Object(_, _)),
        AtomKind::Enum(_) | AtomKind::Primitive(_) => matches!(value, AstValue::String(_, _)),
        AtomKind::Integer(_) => is_integer_number(value),
        AtomKind::Bool => matches!(value, AstValue::Bool(_)),
    }
}

fn value_is_valid(value: &AstValue, kind: ValueKind) -> bool {
    match kind {
        ValueKind::Atom(atom) => atom_is_valid(value, atom),
        ValueKind::Array { .. } => matches!(value, AstValue::Array(_, _)),
        ValueKind::Observation(_) => true,
    }
}

fn atom_is_valid(value: &AstValue, kind: AtomKind) -> bool {
    match (kind, value) {
        (AtomKind::Enum(enum_id), AstValue::String(value, _)) => {
            enum_values(enum_id).contains(&value.as_str())
        }
        (AtomKind::Primitive(primitive), AstValue::String(value, _)) => {
            primitive_is_valid(primitive, value)
        }
        (AtomKind::Integer(integer), AstValue::Number(value, _)) => {
            integer_is_valid(integer, value)
        }
        (AtomKind::Bool, AstValue::Bool(_)) | (AtomKind::Type(_), AstValue::Object(_, _)) => true,
        _ => false,
    }
}

fn is_integer_number(value: &AstValue) -> bool {
    matches!(value, AstValue::Number(number, _) if !number.bytes().any(|byte| matches!(byte, b'.' | b'e' | b'E')))
}

fn integer_is_valid(kind: IntegerId, value: &str) -> bool {
    if value.bytes().any(|byte| matches!(byte, b'.' | b'e' | b'E')) {
        return false;
    }
    let Ok(value) = value.parse::<i128>() else {
        return false;
    };
    const JSON_SAFE_MAX: i128 = 9_007_199_254_740_991;
    match kind {
        IntegerId::JsonSafe | IntegerId::UnixMillis => (0..=JSON_SAFE_MAX).contains(&value),
        IntegerId::PositiveSize | IntegerId::PositiveDenominator => {
            (1..=JSON_SAFE_MAX).contains(&value)
        }
        IntegerId::AttemptNumber | IntegerId::ThreadCount => {
            (1..=i128::from(u32::MAX)).contains(&value)
        }
        IntegerId::ExitCode => (i128::from(i32::MIN)..=i128::from(i32::MAX)).contains(&value),
        IntegerId::SignalNumber => (1..=i128::from(u16::MAX)).contains(&value),
        IntegerId::IterationCount => (1..=4096).contains(&value),
        IntegerId::LiteralOne => value == 1,
    }
}

fn primitive_is_valid(kind: PrimitiveId, value: &str) -> bool {
    match kind {
        PrimitiveId::Sha256Digest => is_lower_hex(value, 64),
        PrimitiveId::ImmutableRevision => is_lower_hex(value, 40) || is_lower_hex(value, 64),
        PrimitiveId::SafeToken | PrimitiveId::OpaqueId => is_safe_token(value, 96),
        PrimitiveId::SafeReferenceId => is_safe_token(value, 128),
        PrimitiveId::PortablePathSegmentId => is_segment_token(value),
        PrimitiveId::PortableRelativeRef => true,
        PrimitiveId::EvidenceArtifactStorageKey => {
            (1..=240).contains(&value.len()) && value.is_ascii()
        }
        PrimitiveId::LanguageTag => is_language_tag(value),
    }
}

fn is_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_safe_token(value: &str, maximum: usize) -> bool {
    let bytes = value.as_bytes();
    (1..=maximum).contains(&bytes.len())
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-'))
}

fn is_segment_token(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=96).contains(&bytes.len())
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

fn is_language_tag(value: &str) -> bool {
    if !(1..=35).contains(&value.len()) {
        return false;
    }
    let mut needs_alphanumeric = true;
    for byte in value.bytes() {
        if byte == b'-' {
            if needs_alphanumeric {
                return false;
            }
            needs_alphanumeric = true;
        } else if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            needs_alphanumeric = false;
        } else {
            return false;
        }
    }
    !needs_alphanumeric
}

fn enum_values(id: EnumId) -> &'static [&'static str] {
    match id {
        EnumId::DocumentKind => &["fixture", "expected_policy", "run", "index_entry"],
        EnumId::FixtureKind => &[
            "speech",
            "silence",
            "invalid_media",
            "long_audio",
            "cancel_boundary",
        ],
        EnumId::MediaClass => &["audio", "invalid_bytes"],
        EnumId::DurationBucket => &[
            "not_audio",
            "under_30_seconds",
            "between_30_seconds_and_5_minutes",
            "over_5_minutes",
            "not_recorded",
        ],
        EnumId::AssertionKind => &[
            "recognize_speech",
            "recognize_silence",
            "reject_invalid_media",
            "handle_long_audio",
            "cancellation_boundary",
        ],
        EnumId::RedistributionStatus => &["pending", "approved", "denied"],
        EnumId::ComponentRole => &["model", "runtime", "runner", "conversion"],
        EnumId::ExecutionArtifactOwner | EnumId::ArtifactTargetRole => &["model", "conversion"],
        EnumId::ExecutionRole => &[
            "model_payload",
            "tokenizer",
            "configuration",
            "adapter",
            "auxiliary",
        ],
        EnumId::OperatingSystem => &["macos", "windows", "linux"],
        EnumId::Architecture => &["aarch64", "x86_64"],
        EnumId::MemoryDomain => &["system", "unified", "device_local"],
        EnumId::AcceleratorClass => &[
            "integrated_gpu",
            "neural_processor",
            "discrete_gpu",
            "other",
        ],
        EnumId::ScenarioKind => &[
            "probe",
            "validate",
            "load",
            "infer",
            "stream",
            "cancel",
            "metrics",
            "unload",
            "invalid_media",
            "long_audio",
            "oom_simulation",
            "corrupt_model",
            "crash_recovery",
            "repeated_load_unload",
            "cpu_fallback",
        ],
        EnumId::LegKind => &["primary", "fallback", "recovery"],
        EnumId::FailureCategory => &[
            "input_rejected",
            "artifact_invalid",
            "artifact_missing",
            "build_failed",
            "load_failed",
            "out_of_memory",
            "cancellation_failed",
            "runtime_error",
            "runner_crash",
            "timeout",
            "unsupported_operation",
            "measurement_failed",
        ],
        EnumId::UnitKind => &["unicode_scalar", "grapheme_cluster", "word", "segment"],
        EnumId::OperationMode => &[
            "file",
            "batch",
            "offline",
            "simulated_streaming",
            "streaming",
        ],
        EnumId::CompileMode => &["debug", "release"],
        EnumId::NotAttemptedReason => &["not_run", "not_supported_by_runner", "not_applicable"],
        EnumId::UnavailableReason => {
            &["setup_failed", "measurement_failed", "withheld_for_privacy"]
        }
        EnumId::MeasurementUnit => &["milliseconds", "bytes", "runtime_ms_per_audio_ms"],
    }
}

fn member_value<'a>(object: &'a [AstMember], name: &str) -> Option<&'a AstValue> {
    member_entry(object, name).map(|member| &member.value)
}

fn member_entry<'a>(object: &'a [AstMember], name: &str) -> Option<&'a AstMember> {
    object.iter().find(|member| member.key == name)
}

fn contains_prohibited(value: &AstValue) -> bool {
    match value {
        AstValue::Object(object, _) => object.iter().any(|member| {
            PROHIBITED_FIELDS.contains(&member.key.as_str()) || contains_prohibited(&member.value)
        }),
        AstValue::Array(values, _) => values.iter().any(contains_prohibited),
        _ => false,
    }
}

fn contains_object_members(value: &AstValue) -> bool {
    match value {
        AstValue::Object(object, _) => !object.is_empty(),
        AstValue::Array(values, _) => values.iter().any(contains_object_members),
        _ => false,
    }
}

fn schema_can_descend(kind: ValueKind, value: &AstValue) -> bool {
    match kind {
        ValueKind::Atom(AtomKind::Type(_)) | ValueKind::Observation(_) => {
            matches!(value, AstValue::Object(_, _))
        }
        ValueKind::Array { .. } => matches!(value, AstValue::Array(_, _)),
        _ => false,
    }
}

fn is_foreign_root_field(expected: ExpectedRoot, field: &str) -> bool {
    let current = record_fields(expected.root_type())
        .is_some_and(|fields| fields.iter().any(|candidate| candidate.name == field));
    if current {
        return false;
    }
    [
        ExpectedRoot::Fixture,
        ExpectedRoot::ExpectedPolicy,
        ExpectedRoot::Run,
        ExpectedRoot::IndexEntry,
    ]
    .iter()
    .filter(|candidate| **candidate != expected)
    .any(|candidate| {
        record_fields(candidate.root_type())
            .is_some_and(|fields| fields.iter().any(|candidate| candidate.name == field))
    })
}

fn push_coordinate(
    coordinate: &mut Vec<Coordinate>,
    part: Coordinate,
) -> Result<(), EvidenceError> {
    push_vec(coordinate, part, WireAllocationSite::ValidationCoordinate)
}

fn field_error(
    coordinate: &[Coordinate],
    field: &'static str,
    code: &'static str,
    summary: &'static str,
) -> Result<EvidenceError, EvidenceError> {
    build_ordinary_error(coordinate, Some(field), "", code, summary)
}

fn owner_sentinel_error(
    coordinate: &[Coordinate],
    suffix: &'static str,
    code: &'static str,
    summary: &'static str,
) -> Result<EvidenceError, EvidenceError> {
    build_ordinary_error(coordinate, None, suffix, code, summary)
}

fn coordinate_error(
    coordinate: &[Coordinate],
    code: &'static str,
    summary: &'static str,
) -> Result<EvidenceError, EvidenceError> {
    build_ordinary_error(coordinate, None, "", code, summary)
}

fn build_ordinary_error(
    coordinate: &[Coordinate],
    child: Option<&'static str>,
    suffix: &'static str,
    code: &'static str,
    summary: &'static str,
) -> Result<EvidenceError, EvidenceError> {
    let mut bytes = suffix.len();
    for part in coordinate {
        let part_bytes = match part {
            Coordinate::Field(field) => field.len().checked_add(1),
            Coordinate::Index(index) => decimal_len(*index).checked_add(1),
        }
        .ok_or_else(resource_error)?;
        bytes = bytes.checked_add(part_bytes).ok_or_else(resource_error)?;
    }
    if let Some(child) = child {
        bytes = bytes
            .checked_add(child.len().checked_add(1).ok_or_else(resource_error)?)
            .ok_or_else(resource_error)?;
    }
    if bytes == 0 {
        return Ok(EvidenceError::fixed(code, summary, "/"));
    }
    let mut pointer = String::new();
    let capacity_after_reserve =
        reserve_string(&mut pointer, bytes, WireAllocationSite::DecodedValue)?;
    for part in coordinate {
        pointer.push('/');
        match part {
            Coordinate::Field(field) => pointer.push_str(field),
            Coordinate::Index(index) => push_decimal(&mut pointer, *index),
        }
    }
    if let Some(child) = child {
        pointer.push('/');
        pointer.push_str(child);
    }
    pointer.push_str(suffix);
    if pointer.is_empty() {
        pointer.push('/');
    }
    record_string_write(
        WireAllocationSite::DecodedValue,
        bytes,
        capacity_after_reserve,
        &pointer,
    );
    Ok(EvidenceError::owned(code, summary, pointer))
}

#[cfg(test)]
mod tests;
