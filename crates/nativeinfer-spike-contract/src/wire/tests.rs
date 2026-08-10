use super::{AuditedDocumentCandidate, ExpectedRoot, WireAllocationSite};
use crate::{
    AttemptNumber, EvidenceError, ImmutableRevision, JsonSafeU64, LanguageTag, OpaqueId,
    PrimitiveBuildError, SafeReferenceId, SafeToken, Sha256Digest, UnixMillis,
};

const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

const RESOURCE_CODE: &str = "evidence.resource_limit";
const RESOURCE_SUMMARY: &str = "evidence exceeds a schema-v1 resource limit";
const INVALID_JSON_CODE: &str = "evidence.invalid_json";
const INVALID_JSON_SUMMARY: &str = "evidence JSON is invalid";

#[test]
fn raw_document_limits_have_the_exact_stage_specific_names_and_values() {
    use crate::limits::wire::{
        MAX_FIXTURE_DOCUMENT_RAW_BYTES, MAX_INDEX_DOCUMENT_RAW_BYTES,
        MAX_POLICY_DOCUMENT_RAW_BYTES, MAX_RUN_DOCUMENT_RAW_BYTES,
    };

    assert_eq!(MAX_FIXTURE_DOCUMENT_RAW_BYTES, 1_048_576);
    assert_eq!(MAX_POLICY_DOCUMENT_RAW_BYTES, 1_048_576);
    assert_eq!(MAX_RUN_DOCUMENT_RAW_BYTES, 8_388_608);
    assert_eq!(MAX_INDEX_DOCUMENT_RAW_BYTES, 65_536);
}

#[test]
fn bounded_wire_entrypoint_is_absent_before_implementation() {
    let _ = super::bounded_preflight(br#"{}"#);
}

#[test]
fn each_root_accepts_its_exact_raw_maximum_and_stops_before_all_later_work_at_max_plus_one() {
    let cases = [
        (ExpectedRoot::Fixture, valid_fixture(), 1_048_576_usize),
        (
            ExpectedRoot::ExpectedPolicy,
            valid_policy(),
            1_048_576_usize,
        ),
        (ExpectedRoot::Run, valid_run(), 8_388_608_usize),
        (ExpectedRoot::IndexEntry, valid_index(), 65_536_usize),
    ];

    for (root, canonical, maximum) in cases {
        let exact = padded_json(&canonical, maximum);
        let (result, exact_spy) = super::test_support::audit_with_spy(root, &exact);
        assert!(result.is_ok(), "{root:?} exact raw maximum must reach S8");
        assert_eq!(exact_spy.post_s0_calls, 1);
        assert!(exact_spy.tokenizer_calls > 0);
        assert!(exact_spy.ast_allocation_calls > 0);

        let mut too_large = exact;
        too_large.push(b' ');
        let (result, oversized_spy) = super::test_support::audit_with_spy(root, &too_large);
        assert_error(result, RESOURCE_CODE, RESOURCE_SUMMARY, "/$resource");
        assert_eq!(oversized_spy.post_s0_calls, 0);
        assert_eq!(oversized_spy.utf8_calls, 0);
        assert_eq!(oversized_spy.tokenizer_calls, 0);
        assert_eq!(oversized_spy.parser_calls, 0);
        assert_eq!(oversized_spy.ast_allocation_calls, 0);
        assert_eq!(oversized_spy.typed_materialization_calls, 0);
    }
}

#[test]
fn streaming_preflight_enforces_depth_node_member_array_string_and_number_boundaries() {
    let depth_32 = format!("{}0{}", "[".repeat(32), "]".repeat(32));
    let depth_33 = format!("{}0{}", "[".repeat(33), "]".repeat(33));
    assert!(super::bounded_preflight(depth_32.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(depth_33.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let nodes_131_072 = json_with_node_count(false);
    let nodes_131_073 = json_with_node_count(true);
    assert!(super::bounded_preflight(nodes_131_072.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(nodes_131_073.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let keyed_nodes_131_072 = json_with_keyed_node_count(false);
    let keyed_nodes_131_073 = json_with_keyed_node_count(true);
    assert!(super::bounded_preflight(keyed_nodes_131_072.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(keyed_nodes_131_073.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let members_256 = object_with_members(256, None);
    let members_257 = object_with_members(257, None);
    assert!(super::bounded_preflight(members_256.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(members_257.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let array_4096 = array_with_items(4_096);
    let array_4097 = array_with_items(4_097);
    assert!(super::bounded_preflight(array_4096.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(array_4097.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let string_4096 = format!("\"{}\"", "a".repeat(4_096));
    let string_4097 = format!("\"{}\"", "a".repeat(4_097));
    assert!(super::bounded_preflight(string_4096.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(string_4097.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let escaped_4096 = format!("\"{}{}\"", "\\u0061".repeat(682), "a".repeat(4));
    let escaped_4097 = format!("\"{}{}\"", "\\u0061".repeat(682), "a".repeat(5));
    assert_eq!(escaped_4096.len() - 2, 4_096);
    assert!(super::bounded_preflight(escaped_4096.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(escaped_4097.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    super::test_support::clear_allocation_events();
    assert_error(
        super::bounded_preflight(string_4097.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
    assert!(
        super::test_support::take_allocation_events()
            .iter()
            .all(|event| event.site != WireAllocationSite::DecodedValue),
        "encoded source ceiling must precede decoded-value allocation"
    );

    let overlong_key = format!("{{\"{}\":0}}", "a".repeat(4_097));
    super::test_support::clear_allocation_events();
    assert_error(
        super::bounded_preflight(overlong_key.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
    assert!(
        super::test_support::take_allocation_events()
            .iter()
            .all(|event| event.site != WireAllocationSite::DecodedKey),
        "encoded key ceiling must precede decoded-key allocation"
    );

    let number_32 = "1".repeat(32);
    let number_33 = "1".repeat(33);
    assert!(super::bounded_preflight(number_32.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(number_33.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
}

#[test]
fn a_trailing_comma_never_fabricates_an_over_limit_member_item_or_node() {
    let members = object_with_members(256, None);
    let members_without_close = members
        .strip_suffix('}')
        .expect("generated object has a closing delimiter");
    for input in [
        format!("{members_without_close},}}"),
        format!("{members_without_close},]"),
        format!("{members_without_close},"),
    ] {
        assert_error(
            super::bounded_preflight(input.as_bytes()),
            INVALID_JSON_CODE,
            INVALID_JSON_SUMMARY,
            "/",
        );
    }

    let items = array_with_items(4_096);
    let items_without_close = items
        .strip_suffix(']')
        .expect("generated array has a closing delimiter");
    for input in [
        format!("{items_without_close},]"),
        format!("{items_without_close},}}"),
        format!("{items_without_close},"),
    ] {
        assert_error(
            super::bounded_preflight(input.as_bytes()),
            INVALID_JSON_CODE,
            INVALID_JSON_SUMMARY,
            "/",
        );
    }

    let schema_items =
        fixture_with_language_count(64).replacen(r#""en"]},"source"#, r#""en",]},"source"#, 1);
    assert_error(
        super::audit_fixture_wire(schema_items.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );

    let exact_nodes = json_with_node_count(false);
    let nodes_without_close = exact_nodes
        .strip_suffix(']')
        .expect("generated node witness has a closing delimiter");
    assert_error(
        super::bounded_preflight(format!("{nodes_without_close},]").as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );
}

#[test]
fn eof_never_fabricates_a_node_after_an_unclosed_container_or_member_colon() {
    let exact_nodes = json_with_node_count(false);
    let without_last_scalar = exact_nodes
        .strip_suffix("0]]")
        .expect("generated node witness ends in its final scalar and delimiters");
    for opener in ['[', '{'] {
        let input = format!("{without_last_scalar}{opener}");
        assert_error(
            super::bounded_preflight(input.as_bytes()),
            INVALID_JSON_CODE,
            INVALID_JSON_SUMMARY,
            "/",
        );
    }

    let without_last_two_scalars = exact_nodes
        .strip_suffix(",0,0]]")
        .expect("generated node witness ends in its final two scalars and delimiters");
    let missing_member_value = format!(r#"{without_last_two_scalars},{{"k":"#);
    assert_error(
        super::bounded_preflight(missing_member_value.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );
}

#[test]
fn schema_specific_array_ceiling_is_checked_before_ast_retention() {
    let accepted = fixture_with_language_count(64);
    let rejected = fixture_with_language_count(65);
    assert!(super::audit_fixture_wire(accepted.as_bytes()).is_ok());
    assert_error(
        super::audit_fixture_wire(rejected.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/input_identity/language_tags/$resource",
    );

    let accepted_subjects = run_with_subject_count(64);
    let rejected_subjects = run_with_subject_count(65);
    assert!(super::audit_run_wire(accepted_subjects.as_bytes()).is_ok());
    assert_error(
        super::audit_run_wire(rejected_subjects.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/subjects/$resource",
    );
}

#[test]
fn schema_specific_limits_are_independent_of_header_and_discriminator_member_order() {
    let fixture = move_input_identity_before_headers(&fixture_with_language_count(65));
    assert_error(
        super::audit_fixture_wire(fixture.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/input_identity/language_tags/$resource",
    );

    let toolchains = (0..65).map(|_| "null").collect::<Vec<_>>().join(",");
    let acquisition = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        &format!(r#""acquisition":{{"toolchains":[{toolchains}],"kind":"source_build""#),
        1,
    );
    assert_error(
        super::audit_run_wire(acquisition.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/component_acquisitions/0/acquisition/toolchains/$resource",
    );

    for replacement in [
        format!(r#""acquisition":{{"toolchains":[{toolchains}],"kind":"bogus""#),
        format!(r#""acquisition":{{"toolchains":[{toolchains}],"unused":"prebuilt""#),
    ] {
        let invalid = valid_run().replacen(r#""acquisition":{"kind":"prebuilt""#, &replacement, 1);
        let result = super::audit_run_wire(invalid.as_bytes());
        assert!(
            !matches!(result.as_ref(), Err(error) if error.code() == RESOURCE_CODE),
            "an invalid or absent discriminator must not prove its provisional schema bound"
        );
    }

    let excluded_by_selected_variant = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        &format!(r#""acquisition":{{"toolchains":[{toolchains}],"kind":"prebuilt""#),
        1,
    );
    assert_error(
        super::audit_run_wire(excluded_by_selected_variant.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/component_acquisitions/0/acquisition/$unknown",
    );
    let excluded_after_selected_variant = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        &format!(r#""acquisition":{{"kind":"prebuilt","toolchains":[{toolchains}]"#),
        1,
    );
    assert_error(
        super::audit_run_wire(excluded_after_selected_variant.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/component_acquisitions/0/acquisition/$unknown",
    );

    let syntax_before_kind = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        &format!(r#""acquisition":{{"toolchains":[{toolchains}] "kind":"source_build""#),
        1,
    );
    assert_error(
        super::audit_run_wire(syntax_before_kind.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );

    let duplicate_before_kind = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        &format!(
            r#""acquisition":{{"toolchains":[{toolchains}],"x":0,"\u0078":1,"kind":"source_build""#
        ),
        1,
    );
    assert_error(
        super::audit_run_wire(duplicate_before_kind.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/component_acquisitions/0/$duplicate",
    );

    let accelerators = (0..33).map(|_| "null").collect::<Vec<_>>().join(",");
    let observation = valid_run().replacen(
        r#""accelerator_inventory":{"state":"observed","value":{"accelerators":[]}}"#,
        &format!(
            r#""accelerator_inventory":{{"value":{{"accelerators":[{accelerators}]}},"state":"observed"}}"#
        ),
        1,
    );
    assert_error(
        super::audit_run_wire(observation.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/environment/accelerator_inventory/value/accelerators/$resource",
    );
    let observation_before_headers =
        move_root_member_before_headers(&observation, r#""environment":"#, r#","invocations"#);
    assert_error(
        super::audit_run_wire(observation_before_headers.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/environment/accelerator_inventory/value/accelerators/$resource",
    );

    for excluded_observation in [
        format!(
            r#""accelerator_inventory":{{"value":{{"accelerators":[{accelerators}]}},"state":"not_attempted","reason":"not_run"}}"#
        ),
        format!(
            r#""accelerator_inventory":{{"state":"not_attempted","value":{{"accelerators":[{accelerators}] }},"reason":"not_run"}}"#
        ),
    ] {
        let run = valid_run().replacen(
            r#""accelerator_inventory":{"state":"observed","value":{"accelerators":[]}}"#,
            &excluded_observation,
            1,
        );
        assert_error(
            super::audit_run_wire(run.as_bytes()),
            "evidence.unknown_field",
            "evidence contains an unknown field",
            "/environment/accelerator_inventory/$unknown",
        );
    }
}

#[test]
fn delayed_schema_resource_pointer_allocation_fails_closed_only_after_the_branch_is_proven() {
    let toolchains = (0..65).map(|_| "null").collect::<Vec<_>>().join(",");
    let input = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        &format!(r#""acquisition":{{"toolchains":[{toolchains}],"kind":"source_build""#),
        1,
    );

    super::test_support::clear_allocation_events();
    assert_error(
        super::audit_run_wire(input.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/component_acquisitions/0/acquisition/toolchains/$resource",
    );
    let decoded_value_reserves = super::test_support::take_allocation_events()
        .iter()
        .filter(|event| event.site == WireAllocationSite::DecodedValue)
        .count();
    assert!(decoded_value_reserves > 0);

    let _guard = super::test_support::fail_nth_allocation(
        WireAllocationSite::DecodedValue,
        decoded_value_reserves,
    );
    assert_error(
        super::audit_run_wire(input.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
}

#[test]
fn streaming_preflight_rejects_incremental_utf8_escape_number_delimiter_and_eof_faults() {
    let malformed: [&[u8]; 10] = [
        &[0xff],
        br#""\x""#,
        br#""\u12xz""#,
        br#""\ud800""#,
        br#""\udc00""#,
        br#"01"#,
        br#"1."#,
        br#"1e"#,
        br#"{"a" 1}"#,
        br#"[1,2"#,
    ];

    for input in malformed {
        assert_error(
            super::bounded_preflight(input),
            INVALID_JSON_CODE,
            INVALID_JSON_SUMMARY,
            "/",
        );
    }

    assert!(super::bounded_preflight(br#"-1.25e+3"#).is_ok());
    assert!(super::bounded_preflight("\"😀\"".as_bytes()).is_ok());
    assert!(super::bounded_preflight(br#""\ud83d\ude00""#).is_ok());
}

#[test]
fn string_limit_counts_only_supplied_payload_bytes_before_utf8_or_escape_syntax() {
    let mut lead_then_eof = Vec::from(b"\"".as_slice());
    lead_then_eof.extend(std::iter::repeat_n(b'a', 4_095));
    lead_then_eof.push(0xf0);
    assert_error(
        super::bounded_preflight(&lead_then_eof),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );

    let mut lead_then_quote = lead_then_eof.clone();
    lead_then_quote.push(b'"');
    assert_error(
        super::bounded_preflight(&lead_then_quote),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );

    let mut lead_then_payload = lead_then_eof;
    lead_then_payload.push(b'x');
    lead_then_payload.push(b'"');
    assert_error(
        super::bounded_preflight(&lead_then_payload),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let exact_utf8 = format!("\"{}😀\"", "a".repeat(4_092));
    let over_utf8 = format!("\"{}😀a\"", "a".repeat(4_092));
    assert_eq!(exact_utf8.len() - 2, 4_096);
    assert!(super::bounded_preflight(exact_utf8.as_bytes()).is_ok());
    assert_error(
        super::bounded_preflight(over_utf8.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    for incomplete_escape in [r#"\ud800"#, r#"\u1"#] {
        let prefix = "a".repeat(4_096 - incomplete_escape.len());
        for suffix in ["", "\""] {
            let input = format!("\"{prefix}{incomplete_escape}{suffix}");
            assert_eq!(
                input
                    .as_bytes()
                    .iter()
                    .skip(1)
                    .take_while(|byte| **byte != b'"')
                    .count(),
                4_096
            );
            assert_error(
                super::bounded_preflight(input.as_bytes()),
                INVALID_JSON_CODE,
                INVALID_JSON_SUMMARY,
                "/",
            );
        }
    }
}

#[test]
fn decoded_duplicate_keys_are_preserved_in_the_retained_ast_and_rejected_before_conversion() {
    let scan = super::test_support::scan_retained_ast(br#"{"a":1,"\u0061":2}"#)
        .expect("duplicate-preserving AST scan must complete");
    let members = scan.root_object_members();
    assert_eq!(members.len(), 2);
    assert_eq!(members[0].decoded_key(), "a");
    assert_eq!(members[1].decoded_key(), "a");
    assert!(scan.has_duplicate_key());

    assert_error(
        super::bounded_preflight(br#"{"a":1,"\u0061":2}"#),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let _guard = super::test_support::fail_nth_allocation(WireAllocationSite::KeyTable, 2);
    assert_error(
        super::bounded_preflight(br#"{"a":1,"\u0061":2}"#),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
}

#[test]
fn same_byte_priority_is_resource_then_duplicate_then_syntax_and_earlier_bytes_still_win() {
    let member_resource = object_with_members(256, Some(r#""k0" 1"#));
    assert_error(
        super::bounded_preflight(member_resource.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    assert_error(
        super::bounded_preflight(br#"{"a":0,"\u0061" 1}"#),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let earlier_duplicate_later_resource =
        format!("{{\"a\":0,\"\\u0061\":1,\"b\":\"{}\"}}", "a".repeat(4_097));
    assert_error(
        super::bounded_preflight(earlier_duplicate_later_resource.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let mut string_resource_before_utf8 = Vec::from(b"\"".as_slice());
    string_resource_before_utf8.extend(std::iter::repeat_n(b'a', 4_096));
    string_resource_before_utf8.push(0xff);
    string_resource_before_utf8.push(b'"');
    assert_error(
        super::bounded_preflight(&string_resource_before_utf8),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let earlier_syntax = format!("{{\"a\" 0,\"b\":\"{}\"}}", "a".repeat(4_097));
    assert_error(
        super::bounded_preflight(earlier_syntax.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/",
    );
}

#[test]
fn every_wire_allocation_site_is_fallible_and_redacted() {
    let fixed_sites = [
        WireAllocationSite::WireStack,
        WireAllocationSite::DecodedKey,
        WireAllocationSite::KeyTable,
        WireAllocationSite::AstObject,
        WireAllocationSite::AstArray,
        WireAllocationSite::DecodedValue,
        WireAllocationSite::ValidationCoordinate,
    ];
    assert_eq!(WireAllocationSite::ALL.len(), fixed_sites.len());
    assert_eq!(WireAllocationSite::ALL, fixed_sites);

    super::test_support::clear_allocation_events();
    assert!(super::audit_run_wire(valid_run().as_bytes()).is_ok());
    let events = super::test_support::take_allocation_events();
    for site in fixed_sites {
        let matching = events
            .iter()
            .filter(|event| event.site == site)
            .collect::<Vec<_>>();
        assert!(!matching.is_empty(), "site {site:?} needs a real reserve");
        for event in matching {
            assert_ne!(event.operation, "probe", "synthetic site {site:?}");
            assert!(event.requested > 0);
            assert!(event.requested <= event.capacity_after_reserve);
            assert_eq!(event.capacity_after_write, event.capacity_after_reserve);
        }
    }

    let run = valid_run();
    for site in fixed_sites {
        let _guard = super::test_support::fail_next_allocation(site);
        let error = match super::audit_run_wire(run.as_bytes()) {
            Ok(_) => panic!("injected wire allocation must fail closed"),
            Err(error) => error,
        };
        assert_eq!(error.code(), RESOURCE_CODE, "site {site:?}");
        assert_eq!(error.summary(), RESOURCE_SUMMARY, "site {site:?}");
        assert_eq!(error.pointer(), "/$resource", "site {site:?}");
        let public = format!("{error:?} {error}");
        assert!(!public.contains("alloc"));
        assert!(!public.contains("capacity"));
        assert!(!public.contains("Layout"));
    }
}

#[test]
fn duplicate_pointer_uses_only_the_nearest_successfully_matched_schema_parent() {
    let nested = valid_fixture().replacen(
        r#""content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size_bytes""#,
        r#""content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size_bytes""#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(nested.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/input_identity/$duplicate",
    );

    let array_element = valid_run().replacen(
        r#""subject_id":"subject","logical_model""#,
        r#""subject_id":"subject","subject_id":"subject","logical_model""#,
        1,
    );
    assert_error(
        super::audit_run_wire(array_element.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/subjects/0/$duplicate",
    );

    assert_error(
        super::audit_fixture_wire(br#"{"x":0,"\u0078":1}"#),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let unmatched_variant = valid_policy().replacen(
        r#""expectation":{"kind":"structural","assertion_kind":"reject_invalid_media"}"#,
        r#""expectation":{"kind":"bogus","x":0,"\u0078":1}"#,
        1,
    );
    assert_error(
        super::audit_policy_wire(unmatched_variant.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let invalid_observation = valid_run().replacen(
        r#""installed":{"state":"not_attempted","reason":"not_applicable"}"#,
        r#""installed":{"state":"bogus","x":0,"\u0078":1}"#,
        1,
    );
    assert_error(
        super::audit_run_wire(invalid_observation.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/environment/memory_pools/0/$duplicate",
    );

    let invalid_acquisition = valid_run()
        .replacen(
            r#""acquisition":{"kind":"prebuilt""#,
            r#""acquisition":{"kind":"bogus""#,
            1,
        )
        .replacen(
            r#""source_id":"acquisition-source","identity""#,
            r#""source_id":"acquisition-source","source_id":"acquisition-source","identity""#,
            1,
        );
    assert_error(
        super::audit_run_wire(invalid_acquisition.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/component_acquisitions/0/$duplicate",
    );

    let matched_acquisition = valid_run().replacen(
        r#""acquisition":{"kind":"prebuilt""#,
        r#""acquisition":{"kind":"prebuilt","kind":"prebuilt""#,
        1,
    );
    assert_error(
        super::audit_run_wire(matched_acquisition.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/component_acquisitions/0/acquisition/$duplicate",
    );
}

#[test]
fn resource_pointer_never_descends_through_an_invalid_sum_discriminator() {
    let oversized = "a".repeat(4_097);
    for child in ["assertion_kind", "surprise"] {
        let invalid_policy = valid_policy().replacen(
            r#""expectation":{"kind":"structural","assertion_kind":"reject_invalid_media"}"#,
            &format!(r#""expectation":{{"kind":"bogus","{child}":"{oversized}"}}"#),
            1,
        );
        assert_error(
            super::audit_policy_wire(invalid_policy.as_bytes()),
            RESOURCE_CODE,
            RESOURCE_SUMMARY,
            "/$resource",
        );
    }

    let valid_policy = valid_policy().replacen(
        r#""assertion_kind":"reject_invalid_media""#,
        &format!(r#""assertion_kind":"{oversized}""#),
        1,
    );
    assert_error(
        super::audit_policy_wire(valid_policy.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/expectation/assertion_kind/$resource",
    );

    let valid_observation = valid_run().replacen(
        r#""installed":{"state":"not_attempted","reason":"not_applicable"}"#,
        &format!(r#""installed":{{"state":"not_attempted","reason":"{oversized}"}}"#),
        1,
    );
    assert_error(
        super::audit_run_wire(valid_observation.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/environment/memory_pools/0/installed/reason/$resource",
    );
}

#[test]
fn wrong_layer_known_names_use_generic_s1_limits_and_root_fallback_pointers() {
    let foreign_subjects = insert_root_fields(
        &valid_fixture(),
        &format!(r#""subjects":{},"#, array_with_items(65)),
    );
    assert_error(
        super::audit_fixture_wire(foreign_subjects.as_bytes()),
        "evidence.mixed_layers",
        "evidence document layers are mixed",
        "/$unknown",
    );

    let foreign_duplicate = insert_root_fields(
        &valid_fixture(),
        r#""runner":{"component_id":"a","\u0063omponent_id":"b"},"#,
    );
    assert_error(
        super::audit_fixture_wire(foreign_duplicate.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let foreign_resource = insert_root_fields(
        &valid_fixture(),
        &format!(r#""runner":{{"component_id":"{}"}},"#, "a".repeat(4_097)),
    );
    assert_error(
        super::audit_fixture_wire(foreign_resource.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
}

#[test]
fn s2_root_and_header_failures_use_the_registered_order_and_exact_triples() {
    assert_error(
        super::audit_fixture_wire(br#"[]"#),
        "evidence.invalid_root",
        "evidence root must be an object",
        "/",
    );
    assert_error(
        super::audit_fixture_wire(br#"{}"#),
        "evidence.missing_header",
        "evidence header is missing or malformed",
        "/document_kind",
    );
    assert_error(
        super::audit_fixture_wire(br#"{"schema_version":{},"document_kind":[]}"#),
        "evidence.missing_header",
        "evidence header is missing or malformed",
        "/document_kind",
    );
    assert_error(
        super::audit_fixture_wire(br#"{"schema_version":2,"document_kind":"run"}"#),
        "evidence.wrong_document_kind",
        "evidence document kind does not match parser",
        "/document_kind",
    );
    assert_error(
        super::audit_fixture_wire(br#"{"schema_version":2,"document_kind":"fixture"}"#),
        "evidence.unsupported_schema",
        "evidence schema version is unsupported",
        "/schema_version",
    );
}

#[test]
fn only_the_top_level_object_can_activate_the_expected_document_schema() {
    let shaped = fixture_with_language_count(65);
    for wrapped in [format!("[{shaped}]"), format!("[[{shaped}]]")] {
        assert_error(
            super::audit_fixture_wire(wrapped.as_bytes()),
            "evidence.invalid_root",
            "evidence root must be an object",
            "/",
        );
    }

    let duplicate = valid_fixture().replacen(
        r#""fixture_id":"fixture""#,
        r#""fixture_id":"fixture","\u0066ixture_id":"fixture""#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(format!("[{duplicate}]").as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let overlong = valid_fixture().replacen(
        r#""fixture_id":"fixture""#,
        &format!(r#""fixture_id":"{}""#, "a".repeat(4_097)),
        1,
    );
    assert_error(
        super::audit_fixture_wire(format!("[[{overlong}]]").as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );
}

#[test]
fn matched_nested_discriminators_publish_an_owner_only_after_ancestors_match() {
    let policy = move_root_member_before_headers(
        &valid_policy().replacen(
            r#""assertion_kind":"reject_invalid_media""#,
            &format!(r#""assertion_kind":"{}""#, "a".repeat(4_097)),
            1,
        ),
        r#""expectation":"#,
        r#","access_class"#,
    );
    assert_error(
        super::audit_policy_wire(policy.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let policy_duplicate = move_root_member_before_headers(
        &valid_policy().replacen(
            r#""kind":"structural""#,
            r#""kind":"structural","x":0,"\u0078":1"#,
            1,
        ),
        r#""expectation":"#,
        r#","access_class"#,
    );
    assert_error(
        super::audit_policy_wire(policy_duplicate.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );

    let overlong_observation = valid_run().replacen(
        r#""accelerator_inventory":{"state":"observed","value":{"accelerators":[]}}"#,
        &format!(
            r#""accelerator_inventory":{{"state":"observed","value":{{"accelerators":[]}},"x":"{}"}}"#,
            "a".repeat(4_097)
        ),
        1,
    );
    let overlong_observation = move_root_member_before_headers(
        &overlong_observation,
        r#""environment":"#,
        r#","invocations"#,
    );
    assert_error(
        super::audit_run_wire(overlong_observation.as_bytes()),
        RESOURCE_CODE,
        RESOURCE_SUMMARY,
        "/$resource",
    );

    let duplicate_observation = valid_run().replacen(
        r#""accelerator_inventory":{"state":"observed","value":{"accelerators":[]}}"#,
        r#""accelerator_inventory":{"state":"observed","value":{"accelerators":[]},"x":0,"\u0078":1}"#,
        1,
    );
    let duplicate_observation = move_root_member_before_headers(
        &duplicate_observation,
        r#""environment":"#,
        r#","invocations"#,
    );
    assert_error(
        super::audit_run_wire(duplicate_observation.as_bytes()),
        INVALID_JSON_CODE,
        INVALID_JSON_SUMMARY,
        "/$duplicate",
    );
}

#[test]
fn s3_layer_and_prohibited_fields_precede_s4_unknown_fields_without_echoing_keys() {
    let mixed = insert_root_fields(
        &valid_fixture(),
        r#""raw_log":"secret","run_id":"other","surprise":"private","#,
    );
    let error = match super::audit_fixture_wire(mixed.as_bytes()) {
        Ok(_) => panic!("mixed layer must fail"),
        Err(error) => error,
    };
    assert_exact_error(
        &error,
        "evidence.mixed_layers",
        "evidence document layers are mixed",
        "/$unknown",
    );
    assert_redacted(
        &error,
        &[
            "raw_log", "secret", "run_id", "other", "surprise", "private",
        ],
    );

    let prohibited = valid_fixture().replacen(
        r#""content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
        r#""raw_log":"secret","content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
        1,
    );
    let error = match super::audit_fixture_wire(prohibited.as_bytes()) {
        Ok(_) => panic!("recursive prohibited key must fail"),
        Err(error) => error,
    };
    assert_exact_error(
        &error,
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/input_identity/$unknown",
    );
    assert_redacted(&error, &["raw_log", "secret"]);

    let prohibited_below_unknown =
        insert_root_fields(&valid_fixture(), r#""surprise":{"raw_log":"secret"},"#);
    assert_error(
        super::audit_fixture_wire(prohibited_below_unknown.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/$unknown",
    );

    let nested_and_root =
        insert_root_fields(&prohibited, r#""surprise":{"raw_log":"root-secret"},"#);
    assert_error(
        super::audit_fixture_wire(nested_and_root.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/$unknown",
    );
    let root_after_declared = prohibited.replacen(
        r#""expected_policy_ref":"fixtures/fixture/v1/policy.json""#,
        r#""expected_policy_ref":"fixtures/fixture/v1/policy.json","surprise":{"raw_log":"root-secret"}"#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(root_after_declared.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/$unknown",
    );

    let nested_other_layer = valid_fixture().replacen(
        r#""content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
        r#""run_id":"nested","content_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(nested_other_layer.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/input_identity/$unknown",
    );
}

#[test]
fn s4_unknown_child_precedes_s7_invalid_sum_or_observation_discriminator() {
    let invalid_sum = valid_policy().replacen(
        r#""expectation":{"kind":"structural","assertion_kind":"reject_invalid_media"}"#,
        r#""expectation":{"kind":"bogus","surprise":0}"#,
        1,
    );
    assert_error(
        super::audit_policy_wire(invalid_sum.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/expectation/$unknown",
    );

    let invalid_observation = valid_run().replacen(
        r#""installed":{"state":"not_attempted","reason":"not_applicable"}"#,
        r#""installed":{"state":"bogus","surprise":0}"#,
        1,
    );
    assert_error(
        super::audit_run_wire(invalid_observation.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/environment/memory_pools/0/installed/$unknown",
    );
}

#[test]
fn s3_and_s4_walk_wrong_kind_subtrees_before_s6_without_treating_them_as_schema_objects() {
    let scalar_prohibited = valid_fixture().replacen(
        r#""fixture_id":"fixture""#,
        r#""fixture_id":{"raw_log":"secret"}"#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(scalar_prohibited.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/$unknown",
    );

    let scalar_unknown = valid_fixture().replacen(
        r#""fixture_id":"fixture""#,
        r#""fixture_id":{"surprise":0}"#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(scalar_unknown.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/$unknown",
    );

    let array_scalar_prohibited = valid_fixture().replacen(
        r#""language_tags":["en"]"#,
        r#""language_tags":[{"raw_log":"secret"}]"#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(array_scalar_prohibited.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/input_identity/$unknown",
    );

    let array_scalar_unknown = valid_fixture().replacen(
        r#""language_tags":["en"]"#,
        r#""language_tags":[{"surprise":0}]"#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(array_scalar_unknown.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/input_identity/$unknown",
    );

    let sum_scalar_prohibited = valid_policy().replacen(
        r#""assertion_kind":"reject_invalid_media""#,
        r#""assertion_kind":{"raw_log":"secret"}"#,
        1,
    );
    assert_error(
        super::audit_policy_wire(sum_scalar_prohibited.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/expectation/$unknown",
    );

    let sum_scalar_unknown = valid_policy().replacen(
        r#""assertion_kind":"reject_invalid_media""#,
        r#""assertion_kind":{"surprise":0}"#,
        1,
    );
    assert_error(
        super::audit_policy_wire(sum_scalar_unknown.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/expectation/$unknown",
    );

    let observation_scalar_prohibited = valid_run().replacen(
        r#""installed":{"state":"not_attempted","reason":"not_applicable"}"#,
        r#""installed":{"state":"not_attempted","reason":{"raw_log":"secret"}}"#,
        1,
    );
    assert_error(
        super::audit_run_wire(observation_scalar_prohibited.as_bytes()),
        "evidence.prohibited_field",
        "evidence contains a prohibited field",
        "/environment/memory_pools/0/installed/$unknown",
    );

    let observation_scalar_unknown = valid_run().replacen(
        r#""installed":{"state":"not_attempted","reason":"not_applicable"}"#,
        r#""installed":{"state":"not_attempted","reason":{"surprise":0}}"#,
        1,
    );
    assert_error(
        super::audit_run_wire(observation_scalar_unknown.as_bytes()),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/environment/memory_pools/0/installed/$unknown",
    );
}

#[test]
fn layer_mix_is_the_frozen_four_root_by_other_root_exclusive_field_matrix() {
    let cases: [(ExpectedRoot, String, &[&str]); 4] = [
        (
            ExpectedRoot::Fixture,
            valid_fixture(),
            &["expectation", "runner", "run_id", "run_document_sha256"],
        ),
        (
            ExpectedRoot::ExpectedPolicy,
            valid_policy(),
            &["fixture_kind", "subjects", "run_storage_ref"],
        ),
        (
            ExpectedRoot::Run,
            valid_run(),
            &[
                "fixture_id",
                "input_identity",
                "expectation",
                "run_document_sha256",
            ],
        ),
        (
            ExpectedRoot::IndexEntry,
            valid_index(),
            &["fixture_kind", "expectation", "scenarios"],
        ),
    ];

    for (root, valid, foreign_fields) in cases {
        for foreign in foreign_fields {
            let mixed = insert_root_fields(&valid, &format!(r#""{foreign}":null,"#));
            let result = match root {
                ExpectedRoot::Fixture => super::audit_fixture_wire(mixed.as_bytes()),
                ExpectedRoot::ExpectedPolicy => super::audit_policy_wire(mixed.as_bytes()),
                ExpectedRoot::Run => super::audit_run_wire(mixed.as_bytes()),
                ExpectedRoot::IndexEntry => super::audit_index_wire(mixed.as_bytes()),
            };
            assert_error(
                result,
                "evidence.mixed_layers",
                "evidence document layers are mixed",
                "/$unknown",
            );
        }
    }

    assert!(super::audit_fixture_wire(valid_fixture().as_bytes()).is_ok());
    assert!(super::audit_policy_wire(valid_policy().as_bytes()).is_ok());
    assert!(super::audit_run_wire(valid_run().as_bytes()).is_ok());
    assert!(super::audit_index_wire(valid_index().as_bytes()).is_ok());
}

#[test]
fn s5_s6_and_s7_use_global_stage_then_declaration_order_not_input_member_order() {
    assert_error(
        super::audit_fixture_wire(
            br#"{"schema_version":1,"document_kind":"fixture","surprise":0}"#,
        ),
        "evidence.unknown_field",
        "evidence contains an unknown field",
        "/$unknown",
    );

    assert_error(
        super::audit_fixture_wire(
            br#"{"schema_version":1,"document_kind":"fixture","fixture_id":7}"#,
        ),
        "evidence.missing_field",
        "evidence is missing a required field",
        "/fixture_version",
    );

    let wrong_type_and_value = valid_fixture()
        .replacen(r#""fixture_id":"fixture""#, r#""fixture_id":7"#, 1)
        .replacen(r#""fixture_kind":"speech""#, r#""fixture_kind":"bogus""#, 1);
    assert_error(
        super::audit_fixture_wire(wrong_type_and_value.as_bytes()),
        "evidence.invalid_type",
        "evidence field has the wrong JSON type",
        "/fixture_id",
    );

    let two_values_reversed_in_input = input_identity_before_fixture_kind(&valid_fixture())
        .replacen(r#""fixture_kind":"speech""#, r#""fixture_kind":"bogus""#, 1)
        .replacen(r#""media_class":"audio""#, r#""media_class":"bogus""#, 1);
    assert_error(
        super::audit_fixture_wire(two_values_reversed_in_input.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/fixture_kind",
    );
}

#[test]
fn an_owning_object_cell_precedes_errors_owned_by_its_nested_children() {
    let missing = valid_run()
        .replacen(&format!(",\"sha256\":\"{SHA_A}\""), "", 1)
        .replacen(
            &format!(",\"artifact_content_set_sha256\":\"{SHA_A}\""),
            "",
            1,
        );
    assert_error(
        super::audit_run_wire(missing.as_bytes()),
        "evidence.missing_field",
        "evidence is missing a required field",
        "/runner/artifact_content_set_sha256",
    );

    let wrong_type = valid_run()
        .replacen(&format!("\"sha256\":\"{SHA_A}\""), r#""sha256":0"#, 1)
        .replacen(
            &format!("\"artifact_content_set_sha256\":\"{SHA_A}\""),
            r#""artifact_content_set_sha256":0"#,
            1,
        );
    assert_error(
        super::audit_run_wire(wrong_type.as_bytes()),
        "evidence.invalid_type",
        "evidence field has the wrong JSON type",
        "/runner/artifact_content_set_sha256",
    );

    let invalid_value = valid_run()
        .replacen(&format!("\"sha256\":\"{SHA_A}\""), r#""sha256":"bad""#, 1)
        .replacen(
            &format!("\"artifact_content_set_sha256\":\"{SHA_A}\""),
            r#""artifact_content_set_sha256":"bad""#,
            1,
        );
    assert_error(
        super::audit_run_wire(invalid_value.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/runner/artifact_content_set_sha256",
    );
}

#[test]
fn integer_fields_reject_json_float_and_exponent_forms_at_s6() {
    let float = valid_fixture().replacen(r#""size_bytes":1"#, r#""size_bytes":1.0"#, 1);
    assert_error(
        super::audit_fixture_wire(float.as_bytes()),
        "evidence.invalid_type",
        "evidence field has the wrong JSON type",
        "/input_identity/size_bytes",
    );

    let exponent = valid_fixture().replacen(r#""size_bytes":1"#, r#""size_bytes":1e0"#, 1);
    assert_error(
        super::audit_fixture_wire(exponent.as_bytes()),
        "evidence.invalid_type",
        "evidence field has the wrong JSON type",
        "/input_identity/size_bytes",
    );
}

#[test]
fn collection_minima_are_pending_for_s9_and_never_reported_as_s7_values() {
    let empty_languages =
        valid_fixture().replacen(r#""language_tags":["en"]"#, r#""language_tags":[]"#, 1);
    assert!(super::audit_fixture_wire(empty_languages.as_bytes()).is_ok());

    let empty_artifacts = valid_run().replacen(
        &format!(r#""artifacts":[{}]"#, artifact("runner")),
        r#""artifacts":[]"#,
        1,
    );
    assert!(super::audit_run_wire(empty_artifacts.as_bytes()).is_ok());

    let restored = valid_run();
    let subjects_start = restored.find(r#""subjects":["#).unwrap_or(0);
    let acquisitions_start = restored
        .find(r#"],"component_acquisitions""#)
        .unwrap_or(restored.len());
    let mut empty_subjects = restored;
    empty_subjects.replace_range(subjects_start..acquisitions_start + 1, r#""subjects":[]"#);
    assert!(super::audit_run_wire(empty_subjects.as_bytes()).is_ok());
}

#[test]
fn s7_checks_non_path_primitive_vocabulary_range_and_fixed_literals() {
    let bad_digest = valid_fixture().replacen(SHA_A, &"A".repeat(64), 1);
    assert_error(
        super::audit_fixture_wire(bad_digest.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/input_identity/content_sha256",
    );

    let zero_size = valid_fixture().replacen(r#""size_bytes":1"#, r#""size_bytes":0"#, 1);
    assert_error(
        super::audit_fixture_wire(zero_size.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/input_identity/size_bytes",
    );

    let bad_enum = valid_fixture().replacen(
        r#""duration_bucket":"under_30_seconds""#,
        r#""duration_bucket":"short""#,
        1,
    );
    assert_error(
        super::audit_fixture_wire(bad_enum.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/input_identity/duration_bucket",
    );

    let bad_encoding_version =
        reference_policy().replacen(r#""encoding_version":1"#, r#""encoding_version":2"#, 1);
    assert_error(
        super::audit_policy_wire(bad_encoding_version.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/expectation/digest_encoding/encoding_version",
    );
}

#[test]
fn s7_primitive_differential_and_field_specific_tightening_are_registry_owned() {
    let constructor_cases = [
        Sha256Digest::parse(&"A".repeat(64)).map(|_| ()),
        ImmutableRevision::parse("not-a-revision").map(|_| ()),
        SafeToken::parse("bad/token").map(|_| ()),
        OpaqueId::parse("bad/token").map(|_| ()),
        SafeReferenceId::parse("bad/token").map(|_| ()),
        LanguageTag::parse("EN").map(|_| ()),
        JsonSafeU64::new(9_007_199_254_740_992).map(|_| ()),
        UnixMillis::new(9_007_199_254_740_992).map(|_| ()),
        AttemptNumber::new(0).map(|_| ()),
    ];
    for result in constructor_cases {
        assert!(matches!(result, Err(PrimitiveBuildError::InvalidValue)));
    }

    let wire_cases = [
        (
            valid_fixture().replacen(SHA_A, &"A".repeat(64), 1),
            "/input_identity/content_sha256",
        ),
        (
            valid_fixture().replacen(REVISION, "not-a-revision", 1),
            "/source/identity/revision",
        ),
        (
            valid_run().replacen(
                r#""implementation_id":"implementation""#,
                r#""implementation_id":"bad/token""#,
                1,
            ),
            "/subjects/0/implementation_id",
        ),
        (
            valid_run().replacen(
                r#""subject_id":"subject""#,
                r#""subject_id":"bad/token""#,
                1,
            ),
            "/subjects/0/subject_id",
        ),
        (
            valid_fixture().replacen(
                r#""source_id":"fixture-source""#,
                r#""source_id":"bad/token""#,
                1,
            ),
            "/source/source_id",
        ),
        (
            valid_fixture().replacen(r#""language_tags":["en"]"#, r#""language_tags":["EN"]"#, 1),
            "/input_identity/language_tags/0",
        ),
        (
            valid_fixture().replacen(r#""size_bytes":1"#, r#""size_bytes":9007199254740992"#, 1),
            "/input_identity/size_bytes",
        ),
        (
            valid_index().replacen(
                r#""recorded_at_unix_ms":0"#,
                r#""recorded_at_unix_ms":9007199254740992"#,
                1,
            ),
            "/recorded_at_unix_ms",
        ),
        (
            valid_run().replacen(r#""attempt_number":1"#, r#""attempt_number":0"#, 1),
            "/scenarios/0/attempt_number",
        ),
    ];
    for (wire, pointer) in wire_cases {
        let result = match pointer {
            "/recorded_at_unix_ms" => super::audit_index_wire(wire.as_bytes()),
            pointer if pointer.starts_with("/input_identity") || pointer.starts_with("/source") => {
                super::audit_fixture_wire(wire.as_bytes())
            }
            _ => super::audit_run_wire(wire.as_bytes()),
        };
        assert!(
            result.is_err(),
            "wire S7 case unexpectedly passed at {pointer}"
        );
        assert_error(
            result,
            "evidence.invalid_value",
            "evidence field value is invalid",
            pointer,
        );
    }

    assert!(JsonSafeU64::new(0).is_ok());
    let zero_size = valid_fixture().replacen(r#""size_bytes":1"#, r#""size_bytes":0"#, 1);
    assert_error(
        super::audit_fixture_wire(zero_size.as_bytes()),
        "evidence.invalid_value",
        "evidence field value is invalid",
        "/input_identity/size_bytes",
    );
}

#[test]
fn s7_applies_only_the_frozen_path_token_envelopes() {
    for rejected in ["Upper".to_owned(), "a+b".to_owned(), "a".repeat(97)] {
        let fixture = valid_fixture().replacen(
            r#""fixture_id":"fixture""#,
            &format!(r#""fixture_id":"{rejected}""#),
            1,
        );
        assert_error(
            super::audit_fixture_wire(fixture.as_bytes()),
            "evidence.invalid_value",
            "evidence field value is invalid",
            "/fixture_id",
        );
    }

    for rejected in [String::new(), "é".to_owned(), "a".repeat(241)] {
        let run = run_with_storage_key(&rejected, "run");
        assert_error(
            super::audit_run_wire(run.as_bytes()),
            "evidence.invalid_value",
            "evidence field value is invalid",
            "/evidence_artifacts/0/storage_key",
        );
    }
}

#[test]
fn path_composition_and_namespace_predicates_remain_pending_after_s8() {
    for fixture_id in ["con", "prn.bin", "com1"] {
        let fixture = valid_fixture().replacen(
            r#""fixture_id":"fixture""#,
            &format!(r#""fixture_id":"{fixture_id}""#),
            1,
        );
        assert!(super::audit_fixture_wire(fixture.as_bytes()).is_ok());
    }

    for relative_ref in ["", "/a", "a//b", "a/..", "a\\b", "a:b", "a/CON", "é"] {
        let fixture = valid_fixture().replacen(
            r#""expected_policy_ref":"fixtures/fixture/v1/policy.json""#,
            &format!(
                r#""expected_policy_ref":{}"#,
                json_string_literal(relative_ref)
            ),
            1,
        );
        assert!(
            super::audit_fixture_wire(fixture.as_bytes()).is_ok(),
            "relative ref {relative_ref:?} must remain pending for S9"
        );
    }

    let pending_storage_keys = [
        ("a/b/c/d/e/f/g/h/i/j/k/l/m/n/o/p/q", "run"),
        ("runs/x", "run"),
        ("a//b", "run"),
        ("a/CON", "run"),
        ("r/x", "r"),
    ];
    for (storage_key, run_id) in pending_storage_keys {
        let run = run_with_storage_key(storage_key, run_id);
        assert!(
            super::audit_run_wire(run.as_bytes()).is_ok(),
            "storage key {storage_key:?} must remain pending for S9"
        );
    }
}

#[test]
fn s8_materializes_only_private_role_specific_candidates_without_allocating() {
    let (fixture, fixture_spy) =
        super::test_support::audit_with_spy(ExpectedRoot::Fixture, valid_fixture().as_bytes());
    assert!(matches!(fixture, Ok(AuditedDocumentCandidate::Fixture(_))));
    assert_candidate_projection(
        result_ref(&fixture),
        &[
            ("/", "FixtureDocument", "record", None),
            ("/fixture_kind", "FixtureKind", "enum", Some("speech")),
            (
                "/source/identity",
                "SourceRevision",
                "sum",
                Some("immutable_revision"),
            ),
            (
                "/privacy_class",
                "PrivacyClass",
                "sum",
                Some("public_non_sensitive"),
            ),
        ],
    );
    assert!(fixture_spy.typed_materialization_calls > 0);

    let (policy, policy_spy) = super::test_support::audit_with_spy(
        ExpectedRoot::ExpectedPolicy,
        valid_policy().as_bytes(),
    );
    assert!(matches!(
        policy,
        Ok(AuditedDocumentCandidate::ExpectedPolicy(_))
    ));
    assert_candidate_projection(
        result_ref(&policy),
        &[
            ("/", "ExpectedPolicyDocument", "record", None),
            (
                "/expectation",
                "PolicyExpectation",
                "sum",
                Some("structural"),
            ),
        ],
    );
    assert!(policy_spy.typed_materialization_calls > 0);

    let (run, run_spy) =
        super::test_support::audit_with_spy(ExpectedRoot::Run, valid_run().as_bytes());
    assert!(matches!(run, Ok(AuditedDocumentCandidate::Run(_))));
    assert_candidate_projection(
        result_ref(&run),
        &[
            ("/", "RunDocument", "record", None),
            (
                "/component_acquisitions/0/acquisition",
                "Acquisition",
                "sum",
                Some("prebuilt"),
            ),
            (
                "/scenarios/0/execution_legs/0/outcome/value",
                "ScenarioOutcome",
                "sum",
                Some("completed"),
            ),
            ("/evidence_artifacts", "EvidenceArtifact", "array", None),
        ],
    );
    assert!(run_spy.typed_materialization_calls > 0);

    let (index, index_spy) =
        super::test_support::audit_with_spy(ExpectedRoot::IndexEntry, valid_index().as_bytes());
    assert!(matches!(index, Ok(AuditedDocumentCandidate::IndexEntry(_))));
    assert_candidate_projection(
        result_ref(&index),
        &[
            ("/", "IndexEntryDocument", "record", None),
            (
                "/run_storage_ref",
                "PortableRelativeRef",
                "pending_path",
                Some("runs/run/run.json"),
            ),
        ],
    );
    assert!(index_spy.typed_materialization_calls > 0);

    let invalid =
        valid_fixture().replacen(r#""fixture_kind":"speech""#, r#""fixture_kind":"bogus""#, 1);
    let (invalid, invalid_spy) =
        super::test_support::audit_with_spy(ExpectedRoot::Fixture, invalid.as_bytes());
    assert!(invalid.is_err());
    assert_eq!(invalid_spy.typed_materialization_calls, 0);
}

#[test]
fn structural_catalog_contains_the_exact_57_named_rows_once_in_normative_order() {
    let actual = super::schema_catalog();
    let expected = expected_schema_catalog();
    assert_eq!(actual.len(), 57);
    assert_eq!(actual.len(), expected.len());
    for (actual, (expected_name, expected_shape)) in actual.iter().zip(expected) {
        assert_eq!(actual.name, *expected_name);
        assert_eq!(
            actual.normalized_shape, *expected_shape,
            "row {expected_name}"
        );
    }

    let mut names = actual.iter().map(|entry| entry.name).collect::<Vec<_>>();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(names.len(), before, "catalog names must be unique");
}

#[test]
fn field_catalog_is_bidirectional_and_freezes_kind_cardinality_rank_and_error_owner() {
    let rows = expected_schema_catalog();
    let expected = expected_field_entries(rows);
    let actual = super::field_catalog();
    assert_eq!(actual.len(), expected.len());

    for (actual, expected) in actual.iter().zip(&expected) {
        assert_eq!(actual.owner, expected.owner);
        assert_eq!(actual.variant, expected.variant);
        assert_eq!(actual.field, expected.field);
        assert_eq!(actual.wire_type, expected.wire_type);
        assert_eq!(actual.json_kind, expected.json_kind);
        assert_eq!(actual.cardinality, expected.cardinality);
        assert_eq!(actual.declaration_rank, expected.declaration_rank);
        assert_eq!(actual.error_owner, expected.error_owner);
    }

    for (owner, _) in rows {
        assert!(actual.iter().any(|field| field.owner == *owner));
    }
    for field in actual {
        assert!(rows.iter().any(|(owner, _)| *owner == field.owner));
        assert!(field.error_owner.starts_with(field.owner));
    }
}

#[test]
fn materialization_catalog_exhaustively_maps_all_57_roles_before_candidates_can_escape_s8() {
    let expected = expected_schema_catalog();
    let actual = super::materialization_catalog();
    assert_eq!(actual.len(), 57);
    for (actual, (role, shape)) in actual.iter().zip(expected) {
        let expected_kind = if shape.contains('{') { "sum" } else { "record" };
        let expected_variants = if expected_kind == "sum" {
            shape.split('|').count()
        } else {
            0
        };
        assert_eq!(actual.role, *role);
        assert_eq!(actual.kind, expected_kind);
        assert_eq!(actual.variant_count, expected_variants);
        assert!(actual.has_infallible_s8_route);
    }
}

#[test]
fn actual_s8_materializer_reaches_every_record_and_every_sum_variant() {
    let mut expected = Vec::new();
    for (role, shape) in expected_schema_catalog() {
        if shape.contains('{') {
            for variant in shape.split('|') {
                let name = variant
                    .split_once('{')
                    .map(|(name, _)| name)
                    .expect("sum catalog variant has a payload delimiter");
                expected.push((*role, Some(name)));
            }
        } else {
            expected.push((*role, None));
        }
    }

    assert_eq!(
        super::test_support::exercise_materialization_routes(),
        expected
    );
}

#[test]
fn audited_s8_materializer_recursively_types_every_reachable_role_and_variant() {
    for (role, shape) in expected_schema_catalog() {
        let variants = if shape.contains('{') {
            shape
                .split('|')
                .map(|variant| {
                    variant
                        .split_once('{')
                        .map(|(name, _)| Some(name))
                        .expect("sum catalog variant has a payload delimiter")
                })
                .collect::<Vec<_>>()
        } else {
            vec![None]
        };

        for variant in variants {
            let projection =
                super::test_support::exercise_audited_materialization_route(role, variant)
                    .expect("every catalog role must be reachable from a valid root audit");
            assert!(
                projection.iter().all(|entry| entry.role != "<untyped>"),
                "audited route for {role} {variant:?} retained an untyped node"
            );
            assert!(
                projection.iter().any(|entry| {
                    entry.role == *role
                        && match variant {
                            Some(variant) => {
                                entry.kind == "sum" && entry.value.as_deref() == Some(variant)
                            }
                            None => entry.kind == "record",
                        }
                }),
                "audited route did not materialize {role} {variant:?}"
            );
        }
    }
}

fn result_ref(
    result: &Result<AuditedDocumentCandidate, EvidenceError>,
) -> &AuditedDocumentCandidate {
    match result {
        Ok(candidate) => candidate,
        Err(_) => panic!("valid evidence must produce an audited candidate"),
    }
}

fn assert_candidate_projection(
    candidate: &AuditedDocumentCandidate,
    expected: &[(&str, &str, &str, Option<&str>)],
) {
    let projection = super::test_support::candidate_projection(candidate);
    for (pointer, role, kind, value) in expected {
        assert!(
            projection.iter().any(|entry| {
                entry.pointer == *pointer
                    && entry.role == *role
                    && entry.kind == *kind
                    && entry.value.as_deref() == *value
            }),
            "missing typed projection {pointer} {role} {kind} {value:?}"
        );
    }
    assert!(
        projection.iter().all(|entry| entry.role != "<untyped>"),
        "S8 candidate retained an unclassified wire node"
    );
}

fn assert_error<T>(
    result: Result<T, EvidenceError>,
    code: &'static str,
    summary: &'static str,
    pointer: &str,
) {
    let error = match result {
        Ok(_) => panic!("operation must fail"),
        Err(error) => error,
    };
    assert_exact_error(&error, code, summary, pointer);
}

struct ExpectedFieldEntry {
    owner: &'static str,
    variant: Option<String>,
    field: String,
    wire_type: String,
    json_kind: &'static str,
    cardinality: String,
    declaration_rank: usize,
    error_owner: String,
}

fn expected_field_entries(
    rows: &'static [(&'static str, &'static str)],
) -> Vec<ExpectedFieldEntry> {
    let mut output = Vec::new();
    for (owner, shape) in rows {
        if shape.contains('{') {
            for variant_shape in shape.split('|') {
                let (variant, fields) = variant_shape
                    .split_once('{')
                    .expect("sum variant has an opening brace");
                let fields = fields
                    .strip_suffix('}')
                    .expect("sum variant has a closing brace");
                let error_owner = format!("{owner}::{variant}");
                output.push(ExpectedFieldEntry {
                    owner,
                    variant: Some(variant.to_owned()),
                    field: "kind".to_owned(),
                    wire_type: format!("tag({variant})"),
                    json_kind: "string",
                    cardinality: "scalar".to_owned(),
                    declaration_rank: 0,
                    error_owner: error_owner.clone(),
                });
                append_expected_fields(&mut output, owner, Some(variant), fields, 1, &error_owner);
            }
        } else {
            append_expected_fields(&mut output, owner, None, shape, 0, owner);
        }
    }
    output
}

fn append_expected_fields(
    output: &mut Vec<ExpectedFieldEntry>,
    owner: &'static str,
    variant: Option<&str>,
    fields: &str,
    rank_offset: usize,
    error_owner: &str,
) {
    if fields.is_empty() {
        return;
    }
    for (rank, field_shape) in fields.split(';').enumerate() {
        let (field, wire_type) = field_shape
            .split_once(':')
            .expect("field shape includes its wire type");
        output.push(ExpectedFieldEntry {
            owner,
            variant: variant.map(str::to_owned),
            field: field.to_owned(),
            wire_type: wire_type.to_owned(),
            json_kind: expected_json_kind(wire_type),
            cardinality: expected_cardinality(wire_type),
            declaration_rank: rank + rank_offset,
            error_owner: error_owner.to_owned(),
        });
    }
}

fn expected_json_kind(wire_type: &str) -> &'static str {
    if wire_type.starts_with("literal(") {
        return if wire_type == "literal(1)" {
            "integer"
        } else {
            "string"
        };
    }
    if wire_type.starts_with("SortedUnique<") || wire_type.starts_with("Ordered<") {
        return "array";
    }
    if wire_type == "bool" {
        return "boolean";
    }
    if matches!(
        wire_type,
        "JsonSafeU64"
            | "JsonSafeU64<1..=MAX>"
            | "JsonSafeU64<1..=4096>"
            | "JsonSafeU64<1..=4294967295>"
            | "UnixMillis"
            | "AttemptNumber"
            | "ExitCode"
            | "SignalNumber"
    ) {
        return "integer";
    }
    if wire_type.starts_with("Observation<")
        || matches!(
            wire_type,
            "InputIdentity"
                | "FixtureSource"
                | "ReferenceSourceIdentity"
                | "RightsRecord"
                | "ArtifactIdentity"
                | "ComponentIdentity"
                | "SourceIdentity"
                | "LogicalModelIdentity"
                | "ExecutionArtifactIdentity"
                | "SelectedExecutionArtifact"
                | "SubjectIdentity"
                | "ComponentAcquisitionFacts"
                | "SanitizedBuildRecipe"
                | "SanitizedToolchainIdentity"
                | "RedactedEnvironment"
                | "AcceleratorInventory"
                | "AcceleratorRecord"
                | "MemoryPoolRecord"
                | "SanitizedInvocation"
                | "InvocationRecord"
                | "ScenarioEvidence"
                | "ExecutionLeg"
                | "ArtifactTarget"
                | "LifecycleIterationSample"
                | "FailureObservation"
                | "ScenarioMeasurements"
                | "Milliseconds"
                | "ByteCount"
                | "PoolMemoryBytes"
                | "RealTimeFactor"
                | "ComparisonFacts"
                | "SourceRevision"
                | "PolicyExpectation"
                | "ReferenceState"
                | "DigestEncoding"
                | "Notice"
                | "ConversionIdentity"
                | "Acquisition"
                | "BuildRecipeOption"
                | "ToolchainRevision"
                | "BuildEnvironment"
                | "BuildOutcome"
                | "InvocationConversion"
                | "InvocationTarget"
                | "FixtureIdentity"
                | "InvocationOption"
                | "ScenarioInput"
                | "ScenarioSetup"
                | "ScenarioOutcome"
                | "ProcessTermination"
                | "EvidenceArtifact"
                | "AccessClass"
                | "PrivacyClass"
        )
    {
        "object"
    } else {
        "string"
    }
}

fn expected_cardinality(wire_type: &str) -> String {
    if wire_type.starts_with("SortedUnique<") || wire_type.starts_with("Ordered<") {
        wire_type
            .rsplit_once(',')
            .map(|(_, bounds)| bounds.trim_end_matches('>').to_owned())
            .expect("collection wire type has bounds")
    } else {
        "scalar".to_owned()
    }
}

fn assert_exact_error(
    error: &EvidenceError,
    code: &'static str,
    summary: &'static str,
    pointer: &str,
) {
    assert_eq!(error.code(), code);
    assert_eq!(error.summary(), summary);
    assert_eq!(error.pointer(), pointer);
    assert_eq!(error.to_string(), summary);
    assert!(std::error::Error::source(error).is_none());
}

fn assert_redacted(error: &EvidenceError, forbidden: &[&str]) {
    let public = format!("{error:?} {error}");
    for value in forbidden {
        assert!(!public.contains(value), "public error leaked {value:?}");
    }
}

fn padded_json(input: &str, exact_len: usize) -> Vec<u8> {
    assert!(input.len() <= exact_len);
    let mut bytes = input.as_bytes().to_vec();
    bytes.resize(exact_len, b' ');
    bytes
}

fn array_with_items(count: usize) -> String {
    let mut output = String::from("[");
    for index in 0..count {
        if index != 0 {
            output.push(',');
        }
        output.push('0');
    }
    output.push(']');
    output
}

fn object_with_members(count: usize, trailing_member: Option<&str>) -> String {
    let mut output = String::from("{");
    for index in 0..count {
        if index != 0 {
            output.push(',');
        }
        output.push_str(&format!("\"k{index}\":0"));
    }
    if let Some(member) = trailing_member {
        if count != 0 {
            output.push(',');
        }
        output.push_str(member);
    }
    output.push('}');
    output
}

fn json_with_node_count(plus_one: bool) -> String {
    let mut output = String::from("[");
    for array_index in 0..4_096 {
        if array_index != 0 {
            output.push(',');
        }
        output.push('[');
        let leaf_count = if array_index == 4_095 {
            30 + usize::from(plus_one)
        } else {
            31
        };
        for leaf_index in 0..leaf_count {
            if leaf_index != 0 {
                output.push(',');
            }
            output.push('0');
        }
        output.push(']');
    }
    output.push(']');
    output
}

fn json_with_keyed_node_count(plus_one: bool) -> String {
    let mut output = String::from("[");
    for array_index in 0..4_096 {
        if array_index != 0 {
            output.push(',');
        }
        output.push('[');
        let leaf_count = if array_index == 4_095 {
            28 + usize::from(plus_one)
        } else {
            31
        };
        for leaf_index in 0..leaf_count {
            if leaf_index != 0 {
                output.push(',');
            }
            if array_index == 0 && leaf_index == 0 {
                output.push_str(r#"{"k":0}"#);
            } else {
                output.push('0');
            }
        }
        output.push(']');
    }
    output.push(']');
    output
}

fn input_identity_before_fixture_kind(input: &str) -> String {
    let fixture_start = input
        .find(r#""fixture_kind":"#)
        .expect("fixture kind member exists");
    let input_start = input
        .find(r#""input_identity":"#)
        .expect("input identity member exists");
    let source_start = input.find(r#""source":"#).expect("source member exists");
    format!(
        "{}{}{}{}",
        &input[..fixture_start],
        &input[input_start..source_start],
        &input[fixture_start..input_start],
        &input[source_start..]
    )
}

fn fixture_with_language_count(count: usize) -> String {
    let languages = (0..count).map(|_| "\"en\"").collect::<Vec<_>>().join(",");
    valid_fixture().replacen(
        r#""language_tags":["en"]"#,
        &format!(r#""language_tags":[{languages}]"#),
        1,
    )
}

fn run_with_subject_count(count: usize) -> String {
    let valid = valid_run();
    let subjects_start = valid
        .find(r#""subjects":["#)
        .expect("subjects member exists");
    let value_start = subjects_start + r#""subjects":["#.len();
    let value_end = valid[value_start..]
        .find(r#"],"component_acquisitions""#)
        .map(|relative| value_start + relative)
        .expect("component acquisitions follows subjects");
    let subject = &valid[value_start..value_end];
    let subjects = (0..count).map(|_| subject).collect::<Vec<_>>().join(",");
    let mut output = valid;
    output.replace_range(value_start..value_end, &subjects);
    output
}

fn move_input_identity_before_headers(input: &str) -> String {
    let input_start = input
        .find(r#""input_identity":"#)
        .expect("input identity member exists");
    let source_start = input.find(r#""source":"#).expect("source member exists");
    format!(
        "{{{}{}{}",
        &input[input_start..source_start],
        &input[1..input_start],
        &input[source_start..]
    )
}

fn move_root_member_before_headers(input: &str, member: &str, following: &str) -> String {
    let member_start = input.find(member).expect("root member exists");
    let separator = member_start
        .checked_sub(1)
        .expect("root member follows an earlier member");
    assert_eq!(input.as_bytes().get(separator), Some(&b','));
    let member_end = input[member_start..]
        .find(following)
        .map(|relative| member_start + relative)
        .expect("following root member exists");
    let suffix_start = member_end + 1;
    format!(
        "{{{},{},{}",
        &input[member_start..member_end],
        &input[1..separator],
        &input[suffix_start..]
    )
}

fn insert_root_fields(input: &str, fields: &str) -> String {
    let body = input
        .strip_prefix('{')
        .expect("fixture root starts with object");
    format!("{{{fields}{body}")
}

fn json_string_literal(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

fn rights() -> String {
    String::from(
        "{\"license_id\":\"mit\",\"review_reference_id\":\"review\",\"redistribution_status\":\"approved\",\"notice\":{\"kind\":\"not_required\",\"review_reference_id\":\"review\"}}",
    )
}

fn source_revision() -> String {
    format!("{{\"kind\":\"immutable_revision\",\"revision\":\"{REVISION}\"}}")
}

fn artifact(name: &str) -> String {
    format!(
        "{{\"artifact_ref\":\"artifacts/{name}.bin\",\"size_bytes\":1,\"sha256\":\"{SHA_A}\",\"metadata_access_class\":{{\"kind\":\"repository_safe\"}},\"rights\":{}}}",
        rights()
    )
}

fn component(name: &str) -> String {
    format!(
        "{{\"component_id\":\"{name}\",\"revision\":\"{REVISION}\",\"artifacts\":[{}],\"artifact_content_set_sha256\":\"{SHA_A}\",\"own_metadata_access_class\":{{\"kind\":\"repository_safe\"}},\"rights\":{}}}",
        artifact(name),
        rights()
    )
}

fn source(name: &str) -> String {
    format!(
        "{{\"source_id\":\"{name}\",\"identity\":{},\"artifacts\":[{}],\"artifact_content_set_sha256\":\"{SHA_A}\",\"metadata_access_class\":{{\"kind\":\"repository_safe\"}},\"rights\":{}}}",
        source_revision(),
        artifact(name),
        rights()
    )
}

fn logical_model() -> String {
    format!(
        "{{\"component_id\":\"model\",\"component_revision\":\"{REVISION}\",\"artifact_content_set_sha256\":\"{SHA_A}\"}}"
    )
}

fn execution_artifact() -> String {
    format!(
        "{{\"owner\":\"model\",\"execution_format_id\":\"format\",\"relevant_quantization_id\":\"quant\",\"selected_artifacts\":[{{\"artifact_ref\":\"artifacts/model.bin\",\"sha256\":\"{SHA_A}\",\"size_bytes\":1,\"execution_role\":\"model_payload\"}}],\"selected_artifact_content_set_sha256\":\"{SHA_A}\"}}"
    )
}

fn not_applicable() -> &'static str {
    r#"{"state":"not_attempted","reason":"not_applicable"}"#
}

fn valid_fixture() -> String {
    format!(
        "{{\"schema_version\":1,\"document_kind\":\"fixture\",\"fixture_id\":\"fixture\",\"fixture_version\":\"v1\",\"fixture_kind\":\"speech\",\"input_identity\":{{\"content_sha256\":\"{SHA_A}\",\"size_bytes\":1,\"media_class\":\"audio\",\"duration_bucket\":\"under_30_seconds\",\"language_tags\":[\"en\"]}},\"source\":{{\"source_id\":\"fixture-source\",\"identity\":{},\"rights\":{}}},\"privacy_class\":{{\"kind\":\"public_non_sensitive\"}},\"access_class\":{{\"kind\":\"repository_safe\"}},\"expected_policy_ref\":\"fixtures/fixture/v1/policy.json\"}}",
        source_revision(),
        rights()
    )
}

fn valid_policy() -> String {
    format!(
        "{{\"schema_version\":1,\"document_kind\":\"expected_policy\",\"fixture_id\":\"fixture\",\"fixture_version\":\"v1\",\"fixture_content_sha256\":\"{SHA_A}\",\"expectation\":{{\"kind\":\"structural\",\"assertion_kind\":\"reject_invalid_media\"}},\"access_class\":{{\"kind\":\"repository_safe\"}}}}"
    )
}

fn reference_policy() -> String {
    format!(
        "{{\"schema_version\":1,\"document_kind\":\"expected_policy\",\"fixture_id\":\"fixture\",\"fixture_version\":\"v1\",\"fixture_content_sha256\":\"{SHA_A}\",\"expectation\":{{\"kind\":\"reference_comparison\",\"assertion_kind\":\"recognize_speech\",\"reference_state\":{{\"kind\":\"available\",\"reference_content_sha256\":\"{SHA_A}\",\"source\":{{\"source_id\":\"reference\",\"identity\":{}}},\"rights\":{},\"privacy_class\":{{\"kind\":\"public_non_sensitive\"}},\"access_class\":{{\"kind\":\"repository_safe\"}}}},\"normalization_policy_id\":\"normalizer\",\"normalization_policy_revision\":\"{REVISION}\",\"unit_kind\":\"word\",\"digest_encoding\":{{\"kind\":\"canonical_json_string_array\",\"encoding_version\":1}}}},\"access_class\":{{\"kind\":\"repository_safe\"}}}}",
        source_revision(),
        rights()
    )
}

fn valid_index() -> String {
    format!(
        "{{\"schema_version\":1,\"document_kind\":\"index_entry\",\"run_id\":\"run\",\"run_document_sha256\":\"{SHA_A}\",\"run_storage_ref\":\"runs/run/run.json\",\"recorded_at_unix_ms\":0,\"access_class\":{{\"kind\":\"repository_safe\"}}}}"
    )
}

fn valid_run() -> String {
    let measurements = format!(
        "{{\"cold_start_duration\":{na},\"load_duration\":{na},\"input_audio_duration\":{na},\"inference_duration\":{na},\"cancellation_latency\":{na},\"unload_duration\":{na},\"peak_memory\":{na},\"steady_memory\":{na},\"real_time_factor\":{na}}}",
        na = not_applicable()
    );
    let subject = format!(
        "{{\"subject_id\":\"subject\",\"logical_model\":{},\"model\":{},\"runtime\":{},\"conversion\":{{\"kind\":\"not_used\"}},\"execution_artifact\":{},\"sources\":[{}],\"implementation_id\":\"implementation\"}}",
        logical_model(),
        component("model"),
        component("runtime"),
        execution_artifact(),
        source("subject-source")
    );
    let acquisition = format!(
        "{{\"component_role\":\"runner\",\"component_id\":\"runner\",\"component_revision\":\"{REVISION}\",\"component_artifact_content_set_sha256\":\"{SHA_A}\",\"acquisition\":{{\"kind\":\"prebuilt\",\"source\":{},\"bundle_size\":{},\"acquired_artifact_content_set_sha256\":{}}}}}",
        source("acquisition-source"),
        not_applicable(),
        not_applicable()
    );
    let environment = format!(
        "{{\"os\":\"linux\",\"arch\":\"x86_64\",\"os_version_id\":\"os1\",\"cpu_family_id\":\"cpu1\",\"accelerator_inventory\":{{\"state\":\"observed\",\"value\":{{\"accelerators\":[]}}}},\"memory_pools\":[{{\"pool_id\":\"system\",\"domain\":\"system\",\"accelerator_ids\":[],\"installed\":{na},\"usable\":{na}}}]}}",
        na = not_applicable()
    );
    let invocation = format!(
        "{{\"invocation\":{{\"invocation_id\":\"invocation\",\"command_template_id\":\"command\",\"command_template_revision\":\"{REVISION}\",\"runner_artifact_content_set_sha256\":\"{SHA_A}\",\"subject_id\":\"subject\",\"logical_model\":{},\"runtime_artifact_content_set_sha256\":\"{SHA_A}\",\"conversion\":{{\"kind\":\"not_used\"}},\"execution_artifact\":{},\"target\":{{\"kind\":\"cpu\",\"memory_pool_id\":\"system\"}},\"fixture_identity\":{{\"kind\":\"none\"}},\"options\":[]}},\"sanitized_invocation_sha256\":\"{SHA_A}\"}}",
        logical_model(),
        execution_artifact()
    );
    let scenario = format!(
        "{{\"scenario\":\"probe\",\"attempt_number\":1,\"input\":{{\"kind\":\"none\"}},\"setup\":{{\"kind\":\"none\"}},\"execution_legs\":[{{\"leg_kind\":\"primary\",\"invocation_id\":\"invocation\",\"outcome\":{{\"state\":\"observed\",\"value\":{{\"kind\":\"completed\"}}}},\"measurements\":{measurements},\"comparison\":{na}}}]}}",
        na = not_applicable()
    );
    format!(
        "{{\"schema_version\":1,\"document_kind\":\"run\",\"run_id\":\"run\",\"recorded_at_unix_ms\":0,\"runner\":{},\"subjects\":[{subject}],\"component_acquisitions\":[{acquisition}],\"environment\":{environment},\"invocations\":[{invocation}],\"scenarios\":[{scenario}],\"evidence_artifacts\":[],\"access_class\":{{\"kind\":\"repository_safe\"}}}}",
        component("runner")
    )
}

fn run_with_storage_key(storage_key: &str, run_id: &str) -> String {
    let artifact = format!(
        "{{\"kind\":\"event_digest\",\"sha256\":\"{SHA_A}\",\"size_bytes\":1,\"storage_key\":\"{storage_key}\",\"access_class\":{{\"kind\":\"repository_safe\"}}}}"
    );
    valid_run()
        .replacen(r#""run_id":"run""#, &format!(r#""run_id":"{run_id}""#), 1)
        .replacen(
            r#""evidence_artifacts":[]"#,
            &format!(r#""evidence_artifacts":[{artifact}]"#),
            1,
        )
}

fn expected_schema_catalog() -> &'static [(&'static str, &'static str)] {
    &[
        (
            "FixtureDocument",
            "schema_version:literal(1);document_kind:literal(fixture);fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;fixture_kind:FixtureKind;input_identity:InputIdentity;source:FixtureSource;privacy_class:PrivacyClass;access_class:AccessClass;expected_policy_ref:PortableRelativeRef",
        ),
        (
            "ExpectedPolicyDocument",
            "schema_version:literal(1);document_kind:literal(expected_policy);fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;fixture_content_sha256:Sha256Digest;expectation:PolicyExpectation;access_class:AccessClass",
        ),
        (
            "RunDocument",
            "schema_version:literal(1);document_kind:literal(run);run_id:PortablePathSegmentId;recorded_at_unix_ms:UnixMillis;runner:ComponentIdentity;subjects:SortedUnique<SubjectIdentity,1..=64>;component_acquisitions:SortedUnique<ComponentAcquisitionFacts,1..=256>;environment:RedactedEnvironment;invocations:SortedUnique<InvocationRecord,1..=4096>;scenarios:SortedUnique<ScenarioEvidence,1..=4096>;evidence_artifacts:SortedUnique<EvidenceArtifact,0..=4096>;access_class:AccessClass",
        ),
        (
            "IndexEntryDocument",
            "schema_version:literal(1);document_kind:literal(index_entry);run_id:PortablePathSegmentId;run_document_sha256:Sha256Digest;run_storage_ref:PortableRelativeRef;recorded_at_unix_ms:UnixMillis;access_class:AccessClass",
        ),
        (
            "InputIdentity",
            "content_sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;media_class:MediaClass;duration_bucket:DurationBucket;language_tags:SortedUnique<LanguageTag,1..=64>",
        ),
        (
            "FixtureSource",
            "source_id:SafeReferenceId;identity:SourceRevision;rights:RightsRecord",
        ),
        (
            "ReferenceSourceIdentity",
            "source_id:SafeReferenceId;identity:SourceRevision",
        ),
        (
            "RightsRecord",
            "license_id:SafeReferenceId;review_reference_id:SafeReferenceId;redistribution_status:RedistributionStatus;notice:Notice",
        ),
        (
            "ArtifactIdentity",
            "artifact_ref:PortableRelativeRef;size_bytes:JsonSafeU64<1..=MAX>;sha256:Sha256Digest;metadata_access_class:AccessClass;rights:RightsRecord",
        ),
        (
            "ComponentIdentity",
            "component_id:OpaqueId;revision:ImmutableRevision;artifacts:SortedUnique<ArtifactIdentity,1..=256>;artifact_content_set_sha256:Sha256Digest;own_metadata_access_class:AccessClass;rights:RightsRecord",
        ),
        (
            "SourceIdentity",
            "source_id:SafeReferenceId;identity:SourceRevision;artifacts:SortedUnique<ArtifactIdentity,1..=256>;artifact_content_set_sha256:Sha256Digest;metadata_access_class:AccessClass;rights:RightsRecord",
        ),
        (
            "LogicalModelIdentity",
            "component_id:OpaqueId;component_revision:ImmutableRevision;artifact_content_set_sha256:Sha256Digest",
        ),
        (
            "ExecutionArtifactIdentity",
            "owner:ExecutionArtifactOwner;execution_format_id:SafeToken;relevant_quantization_id:SafeToken;selected_artifacts:SortedUnique<SelectedExecutionArtifact,1..=256>;selected_artifact_content_set_sha256:Sha256Digest",
        ),
        (
            "SelectedExecutionArtifact",
            "artifact_ref:PortableRelativeRef;sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;execution_role:ExecutionRole",
        ),
        (
            "SubjectIdentity",
            "subject_id:OpaqueId;logical_model:LogicalModelIdentity;model:ComponentIdentity;runtime:ComponentIdentity;conversion:ConversionIdentity;execution_artifact:ExecutionArtifactIdentity;sources:SortedUnique<SourceIdentity,1..=64>;implementation_id:SafeToken",
        ),
        (
            "ComponentAcquisitionFacts",
            "component_role:ComponentRole;component_id:OpaqueId;component_revision:ImmutableRevision;component_artifact_content_set_sha256:Sha256Digest;acquisition:Acquisition",
        ),
        (
            "SanitizedBuildRecipe",
            "recipe_template_id:SafeReferenceId;recipe_template_revision:ImmutableRevision;input_artifact_content_set_sha256s:SortedUnique<Sha256Digest,1..=256>;options:SortedUnique<BuildRecipeOption,0..=128>;canonical_recipe_sha256:Sha256Digest",
        ),
        (
            "SanitizedToolchainIdentity",
            "tool_id:SafeToken;version_id:SafeToken;target_os:OperatingSystem;target_arch:Architecture;revision_state:ToolchainRevision",
        ),
        (
            "RedactedEnvironment",
            "os:OperatingSystem;arch:Architecture;os_version_id:SafeToken;cpu_family_id:SafeToken;accelerator_inventory:Observation<AcceleratorInventory>;memory_pools:SortedUnique<MemoryPoolRecord,1..=64>",
        ),
        (
            "AcceleratorInventory",
            "accelerators:SortedUnique<AcceleratorRecord,0..=32>",
        ),
        (
            "AcceleratorRecord",
            "accelerator_id:OpaqueId;class:AcceleratorClass;vendor_id:SafeToken;family_id:SafeToken;driver_version_id:Observation<SafeToken>;runtime_version_id:Observation<SafeToken>",
        ),
        (
            "MemoryPoolRecord",
            "pool_id:OpaqueId;domain:MemoryDomain;accelerator_ids:SortedUnique<OpaqueId,0..=32>;installed:Observation<ByteCount>;usable:Observation<ByteCount>",
        ),
        (
            "SanitizedInvocation",
            "invocation_id:OpaqueId;command_template_id:SafeReferenceId;command_template_revision:ImmutableRevision;runner_artifact_content_set_sha256:Sha256Digest;subject_id:OpaqueId;logical_model:LogicalModelIdentity;runtime_artifact_content_set_sha256:Sha256Digest;conversion:InvocationConversion;execution_artifact:ExecutionArtifactIdentity;target:InvocationTarget;fixture_identity:FixtureIdentity;options:SortedUnique<InvocationOption,0..=64>",
        ),
        (
            "InvocationRecord",
            "invocation:SanitizedInvocation;sanitized_invocation_sha256:Sha256Digest",
        ),
        (
            "ScenarioEvidence",
            "scenario:ScenarioKind;attempt_number:AttemptNumber;input:ScenarioInput;setup:ScenarioSetup;execution_legs:Ordered<ExecutionLeg,1..=2>",
        ),
        (
            "ExecutionLeg",
            "leg_kind:LegKind;invocation_id:OpaqueId;outcome:Observation<ScenarioOutcome>;measurements:ScenarioMeasurements;comparison:Observation<ComparisonFacts>",
        ),
        (
            "ArtifactTarget",
            "component_role:ArtifactTargetRole;component_id:OpaqueId;component_revision:ImmutableRevision;artifact_ref:PortableRelativeRef;artifact_sha256:Sha256Digest",
        ),
        (
            "LifecycleIterationSample",
            "iteration_number:JsonSafeU64<1..=4096>;post_load_memory:Observation<PoolMemoryBytes>;post_unload_memory:Observation<PoolMemoryBytes>",
        ),
        (
            "FailureObservation",
            "category:FailureCategory;runner_code:SafeToken",
        ),
        (
            "ScenarioMeasurements",
            "cold_start_duration:Observation<Milliseconds>;load_duration:Observation<Milliseconds>;input_audio_duration:Observation<Milliseconds>;inference_duration:Observation<Milliseconds>;cancellation_latency:Observation<Milliseconds>;unload_duration:Observation<Milliseconds>;peak_memory:Observation<PoolMemoryBytes>;steady_memory:Observation<PoolMemoryBytes>;real_time_factor:Observation<RealTimeFactor>",
        ),
        (
            "Milliseconds",
            "value:JsonSafeU64;unit:MeasurementUnit;method_id:SafeReferenceId",
        ),
        (
            "ByteCount",
            "value:JsonSafeU64;unit:MeasurementUnit;method_id:SafeReferenceId",
        ),
        (
            "PoolMemoryBytes",
            "pool_id:OpaqueId;value:JsonSafeU64;unit:MeasurementUnit;method_id:SafeReferenceId",
        ),
        (
            "RealTimeFactor",
            "numerator_runtime_ms:JsonSafeU64;denominator_audio_ms:JsonSafeU64<1..=MAX>;unit:MeasurementUnit;method_id:SafeReferenceId",
        ),
        (
            "ComparisonFacts",
            "algorithm_id:SafeToken;algorithm_revision:ImmutableRevision;normalization_policy_id:SafeReferenceId;normalization_policy_revision:ImmutableRevision;unit_kind:UnitKind;digest_encoding:DigestEncoding;selected_artifact_content_set_sha256:Sha256Digest;reference_content_sha256:Sha256Digest;hypothesis_content_sha256:Sha256Digest;digest_export_review_id:SafeReferenceId;reference_unit_count:JsonSafeU64;hypothesis_unit_count:JsonSafeU64;insertion_count:JsonSafeU64;deletion_count:JsonSafeU64;substitution_count:JsonSafeU64;exact_match:bool",
        ),
        (
            "SourceRevision",
            "immutable_revision{revision:ImmutableRevision}|content_digest{sha256:Sha256Digest}",
        ),
        (
            "PolicyExpectation",
            "reference_comparison{assertion_kind:AssertionKind;reference_state:ReferenceState;normalization_policy_id:SafeReferenceId;normalization_policy_revision:ImmutableRevision;unit_kind:UnitKind;digest_encoding:DigestEncoding}|structural{assertion_kind:AssertionKind}",
        ),
        (
            "ReferenceState",
            "available{reference_content_sha256:Sha256Digest;source:ReferenceSourceIdentity;rights:RightsRecord;privacy_class:PrivacyClass;access_class:AccessClass}|withheld{controlled_reference_id:SafeReferenceId;reference_content_sha256:Sha256Digest;source:ReferenceSourceIdentity;rights:RightsRecord;privacy_class:PrivacyClass;access_class:AccessClass}",
        ),
        (
            "DigestEncoding",
            "canonical_json_string_array{encoding_version:literal(1)}",
        ),
        (
            "Notice",
            "not_required{review_reference_id:SafeReferenceId}|pending{review_reference_id:SafeReferenceId}|present{review_reference_id:SafeReferenceId;notice_sha256:Sha256Digest}",
        ),
        (
            "ConversionIdentity",
            "not_used{}|used{component:ComponentIdentity}",
        ),
        (
            "Acquisition",
            "source_build{source:SourceIdentity;recipe:SanitizedBuildRecipe;toolchains:SortedUnique<SanitizedToolchainIdentity,1..=64>;build_environment:BuildEnvironment;build_outcome:Observation<BuildOutcome>;clean_build_duration:Observation<Milliseconds>;bundle_size:Observation<ByteCount>;acquired_artifact_content_set_sha256:Observation<Sha256Digest>}|prebuilt{source:SourceIdentity;bundle_size:Observation<ByteCount>;acquired_artifact_content_set_sha256:Observation<Sha256Digest>}|generated_conversion{source:SourceIdentity;recipe:SanitizedBuildRecipe;toolchains:SortedUnique<SanitizedToolchainIdentity,1..=64>;build_environment:BuildEnvironment;build_outcome:Observation<BuildOutcome>;clean_build_duration:Observation<Milliseconds>;bundle_size:Observation<ByteCount>;acquired_artifact_content_set_sha256:Observation<Sha256Digest>}",
        ),
        (
            "BuildRecipeOption",
            "feature{feature_id:SafeToken;enabled:bool}|target{os:OperatingSystem;arch:Architecture}|profile{profile_id:SafeToken}|compile_mode{mode:CompileMode}",
        ),
        (
            "ToolchainRevision",
            "pinned_source{revision:ImmutableRevision}|release_only{review_reference_id:SafeReferenceId}",
        ),
        (
            "BuildEnvironment",
            "same_as_run{}|redacted_build_host{os:OperatingSystem;arch:Architecture;os_version_id:SafeToken;cpu_family_id:SafeToken}",
        ),
        (
            "BuildOutcome",
            "completed{}|failed{failure:FailureObservation}",
        ),
        (
            "InvocationConversion",
            "not_used{}|used{artifact_content_set_sha256:Sha256Digest}",
        ),
        (
            "InvocationTarget",
            "cpu{memory_pool_id:OpaqueId}|accelerator{accelerator_id:OpaqueId;provider_id:SafeToken;memory_pool_id:OpaqueId}",
        ),
        (
            "FixtureIdentity",
            "none{}|fixture{fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;content_sha256:Sha256Digest;fixture_document_sha256:Sha256Digest;expected_policy_sha256:Sha256Digest}",
        ),
        (
            "InvocationOption",
            "thread_count{value:JsonSafeU64<1..=4294967295>}|feature{feature_id:SafeToken;enabled:bool}|operation_mode{mode:OperationMode}",
        ),
        (
            "ScenarioInput",
            "none{}|fixture{fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;content_sha256:Sha256Digest;fixture_document_sha256:Sha256Digest;expected_policy_sha256:Sha256Digest}",
        ),
        (
            "ScenarioSetup",
            "none{}|oom_injection{method_id:SafeReferenceId;method_revision:ImmutableRevision;budget:PoolMemoryBytes}|corrupt_artifact{target:ArtifactTarget;mutation_method_id:SafeReferenceId;mutation_method_revision:ImmutableRevision;corrupted_artifact_sha256:Sha256Digest}|crash_trigger{trigger_method_id:SafeReferenceId;trigger_method_revision:ImmutableRevision}|repeated_lifecycle{method_id:SafeReferenceId;method_revision:ImmutableRevision;iteration_count:JsonSafeU64<1..=4096>;iteration_samples:Ordered<LifecycleIterationSample,1..=4096>}",
        ),
        (
            "ScenarioOutcome",
            "completed{}|cancelled{}|failed{failure:FailureObservation}|terminated{failure:FailureObservation;termination:ProcessTermination}",
        ),
        (
            "ProcessTermination",
            "exit_code{code:ExitCode}|signal{number:SignalNumber}|terminated_without_code{}",
        ),
        (
            "EvidenceArtifact",
            "normalized_output_digest{scenario:ScenarioKind;attempt_number:AttemptNumber;leg_kind:LegKind;invocation_id:OpaqueId;fixture_id:PortablePathSegmentId;fixture_version:PortablePathSegmentId;fixture_content_sha256:Sha256Digest;fixture_document_sha256:Sha256Digest;policy_document_sha256:Sha256Digest;normalization_policy_id:SafeReferenceId;normalization_policy_revision:ImmutableRevision;unit_kind:UnitKind;digest_encoding:DigestEncoding;normalized_content_sha256:Sha256Digest;digest_review_id:SafeReferenceId;artifact_sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;storage_key:EvidenceArtifactStorageKey;access_class:AccessClass}|event_digest{sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;storage_key:EvidenceArtifactStorageKey;access_class:AccessClass}|measurement_digest{sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;storage_key:EvidenceArtifactStorageKey;access_class:AccessClass}|build_manifest_digest{sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;storage_key:EvidenceArtifactStorageKey;access_class:AccessClass}|notice_digest{sha256:Sha256Digest;size_bytes:JsonSafeU64<1..=MAX>;storage_key:EvidenceArtifactStorageKey;access_class:AccessClass}",
        ),
        ("AccessClass", "repository_safe{}|controlled{}|withheld{}"),
        (
            "PrivacyClass",
            "public_non_sensitive{}|non_personal_controlled{}|consented_restricted{}|withheld{}",
        ),
    ]
}
