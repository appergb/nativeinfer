use std::error::Error;

use nativeinfer_core::manifest::{ManifestError, parse_model_manifest, parse_runtime_manifest};
use nativeinfer_core::portable::{
    PortablePathErrorKind, PortablePathIdentityKey, ValidatedPortablePath,
    ValidatedPortablePathSegment,
};
use nativeinfer_spike_contract::{
    EvidenceArtifactStorageKey, PortablePathSegmentId, PortableRelativeRef, PrimitiveBuildError,
};

#[test]
fn shared_portable_path_corpus_matches_core_manifests_and_evidence() {
    let maximum_segment = "a".repeat(96);
    let valid_paths = [
        "a",
        "models/model.bin",
        "model weights/file_name-v1.bin",
        "Mixed/Case.Name",
        ".hidden",
        "models/COM10",
        "models/lpt10.bin",
        maximum_segment.as_str(),
    ];

    for path in valid_paths {
        let parsed = ValidatedPortablePath::parse(path);
        assert!(parsed.is_ok(), "core path rejected valid corpus member");
        let evidence = PortableRelativeRef::parse(path);
        assert!(
            evidence.is_ok(),
            "evidence path rejected valid corpus member"
        );
        assert_manifest_path_accepts(path);
    }

    let invalid_paths = [
        "",
        "/absolute",
        "\\absolute",
        "C:/drive-qualified",
        "a\\b",
        "a:b",
        ".",
        "..",
        "a/.",
        "a/..",
        "a//b",
        "a/",
        " leading",
        "trailing.",
        "trailing ",
        "a/\u{0000}b",
        "a/\u{001f}b",
        "a/<b",
        "a/b>",
        "a/b\"c",
        "a/b|c",
        "a/b?c",
        "a/b*c",
        "models/CON",
        "models/prn.bin",
        "models/AUX",
        "models/nul.data",
        "models/COM1",
        "models/com9.bin",
        "models/LPT1",
        "models/lpt9.bin",
        "models/COM¹.bin",
        "models/com²",
        "models/COM³",
        "models/LPT¹",
        "models/lpt².bin",
        "models/LPT³",
        "models/modél.bin",
        "models/mode\u{301}l.bin",
    ];

    for path in invalid_paths {
        let core_error = take_portable_error(ValidatedPortablePath::parse(path));
        assert_eq!(core_error.kind(), PortablePathErrorKind::InvalidPortableRef);
        assert_eq!(
            take_primitive_error(PortableRelativeRef::parse(path)),
            PrimitiveBuildError::InvalidPortableRef
        );
        assert_manifest_path_rejects(path);
    }
}

#[test]
fn shared_segment_corpus_preserves_foundation_and_evidence_boundaries() {
    let maximum_id = "a".repeat(96);
    for segment in ["a", "a_b", "a.b", "a-b", maximum_id.as_str()] {
        let core = ValidatedPortablePathSegment::parse(segment);
        assert!(core.is_ok(), "core rejected valid segment corpus member");
        let evidence = PortablePathSegmentId::parse(segment);
        assert!(
            evidence.is_ok(),
            "evidence rejected valid segment corpus member"
        );
    }

    for segment in [
        "",
        ".",
        "..",
        "a/b",
        "a\\b",
        "a:b",
        " leading",
        "trailing.",
        "trailing ",
        "a\u{0000}b",
        "a?b",
        "CON",
        "prn.bin",
        "COM¹.bin",
        "modél",
    ] {
        let error = take_portable_error(ValidatedPortablePathSegment::parse(segment));
        assert_eq!(error.kind(), PortablePathErrorKind::InvalidPortableRef);
        assert_eq!(
            take_primitive_error(PortablePathSegmentId::parse(segment)),
            PrimitiveBuildError::InvalidPortableRef
        );
    }

    let overlong_id = "a".repeat(97);
    for segment in ["Upper", "a+b", "a b", overlong_id.as_str()] {
        assert!(ValidatedPortablePathSegment::parse(segment).is_ok());
        assert_eq!(
            take_primitive_error(PortablePathSegmentId::parse(segment)),
            PrimitiveBuildError::InvalidPortableRef
        );
    }
    assert!(ValidatedPortablePath::parse(&overlong_id).is_ok());
    assert!(PortableRelativeRef::parse(&overlong_id).is_ok());
    assert_manifest_path_accepts(&overlong_id);
}

#[test]
fn portable_identity_is_ascii_folded_and_borrowed_without_recomputation() {
    let upper = ValidatedPortablePath::parse("Models/Weight.BIN")
        .expect("valid uppercase portable path must parse");
    let lower = ValidatedPortablePath::parse("models/weight.bin")
        .expect("valid lowercase portable path must parse");

    let upper_spelling: &str = upper.as_str();
    let lower_spelling: &str = lower.as_str();
    let upper_key: &PortablePathIdentityKey = upper.identity_key();
    let same_borrow: &PortablePathIdentityKey = upper.identity_key();

    assert_eq!(upper_spelling, "Models/Weight.BIN");
    assert_eq!(lower_spelling, "models/weight.bin");
    assert!(upper_key == lower.identity_key());
    assert!(std::ptr::eq(upper_key, same_borrow));

    let segment = ValidatedPortablePathSegment::parse("model.bin")
        .expect("valid portable segment must parse");
    let segment_spelling: &str = segment.as_str();
    assert_eq!(segment_spelling, "model.bin");

    let evidence =
        PortableRelativeRef::parse("Models/Weight.BIN").expect("valid evidence path must parse");
    let evidence_key: &PortablePathIdentityKey = evidence.identity_key();
    assert!(evidence_key == lower.identity_key());
}

#[test]
fn storage_keys_enforce_exact_length_segment_and_global_namespace_boundaries() {
    let sixteen_segments = storage_key_with_lengths(16, 240);
    assert_eq!(sixteen_segments.len(), 240);
    let maximum = EvidenceArtifactStorageKey::parse(&sixteen_segments)
        .expect("240-byte sixteen-segment key must parse");
    assert_eq!(maximum.as_str(), sixteen_segments);

    let over_length = storage_key_with_lengths(16, 241);
    assert_eq!(over_length.len(), 241);
    assert!(ValidatedPortablePath::parse(&over_length).is_ok());
    assert!(PortableRelativeRef::parse(&over_length).is_ok());
    assert_manifest_path_accepts(&over_length);
    assert_eq!(
        take_primitive_error(EvidenceArtifactStorageKey::parse(&over_length)),
        PrimitiveBuildError::InvalidPortableRef
    );

    let seventeen_segments = vec!["a"; 17].join("/");
    assert_eq!(seventeen_segments.split('/').count(), 17);
    assert!(ValidatedPortablePath::parse(&seventeen_segments).is_ok());
    assert!(PortableRelativeRef::parse(&seventeen_segments).is_ok());
    assert_manifest_path_accepts(&seventeen_segments);
    assert_eq!(
        take_primitive_error(EvidenceArtifactStorageKey::parse(&seventeen_segments)),
        PrimitiveBuildError::InvalidPortableRef
    );

    for reserved in [
        "runs/x",
        "RuNs/x",
        "index/x",
        "tmp/x",
        "locks/x",
        "artifacts/x",
    ] {
        assert_eq!(
            take_primitive_error(EvidenceArtifactStorageKey::parse(reserved)),
            PrimitiveBuildError::InvalidPortableRef
        );
    }

    let run_relative = EvidenceArtifactStorageKey::parse("r/x")
        .expect("context-free construction has no containing run ID");
    assert_eq!(run_relative.as_str(), "r/x");
}

#[test]
fn portable_errors_are_fixed_and_reveal_no_rejected_path() {
    let rejected = "secret:C:\\caller\\token";
    let error = take_portable_error(ValidatedPortablePath::parse(rejected));

    assert_eq!(error.kind(), PortablePathErrorKind::InvalidPortableRef);
    assert_eq!(error.to_string(), "portable path is invalid");
    assert_eq!(
        format!("{error:?}"),
        "PortablePathError { kind: InvalidPortableRef }"
    );
    assert!(Error::source(&error).is_none());
    assert!(!error.to_string().contains(rejected));
    assert!(!format!("{error:?}").contains(rejected));
}

#[test]
fn manifest_duplicate_detection_uses_folded_identity_and_preserves_second_spelling() {
    let model_bytes = model_manifest(&["Weights/Model.bin", "weights/model.BIN"]);
    let runtime_bytes = runtime_manifest(&["Weights/Model.bin", "weights/model.BIN"]);
    let errors = [
        parse_model_manifest(&model_bytes).expect_err("model duplicate must fail"),
        parse_runtime_manifest(&runtime_bytes).expect_err("runtime duplicate must fail"),
    ];
    for error in errors {
        assert_eq!(error.code(), "manifest.duplicate_path");
        assert_eq!(error.to_string(), "artifact path is duplicated");
        assert!(matches!(
            error,
            ManifestError::DuplicatePath { path } if path == "weights/model.BIN"
        ));
    }
}

#[test]
fn manifest_artifact_validation_precedes_the_separate_duplicate_pass() {
    for bytes in [
        model_manifest(&["Weights/Model.bin", "weights/model.BIN"]),
        runtime_manifest(&["Weights/Model.bin", "weights/model.BIN"]),
    ] {
        let mut value: serde_json::Value =
            serde_json::from_slice(&bytes).expect("test manifest must be JSON");
        value["artifacts"][1]["size_bytes"] = serde_json::json!(0);
        let mutated = serde_json::to_vec(&value).expect("test manifest must serialize");
        let error = if value.get("model_id").is_some() {
            parse_model_manifest(&mutated).expect_err("invalid size must precede duplicate")
        } else {
            parse_runtime_manifest(&mutated).expect_err("invalid size must precede duplicate")
        };
        assert_eq!(error.code(), "manifest.invalid_size");
        assert!(matches!(
            error,
            ManifestError::InvalidSize { path } if path == "weights/model.BIN"
        ));
    }
}

#[test]
fn manifest_serialized_bytes_remain_in_the_legacy_field_order() {
    let model = parse_model_manifest(&model_manifest(&["weights/model.bin"]))
        .expect("model manifest must parse");
    let runtime = parse_runtime_manifest(&runtime_manifest(&["bin/runtime"]))
        .expect("runtime manifest must parse");

    assert_eq!(
        serde_json::to_vec(&model).expect("model manifest must serialize"),
        br#"{"schema_version":1,"model_id":"model","revision":"0123456789abcdef0123456789abcdef01234567","license":"MIT","artifacts":[{"path":"weights/model.bin","size_bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}],"runtime_ids":["runtime"]}"#
    );
    assert_eq!(
        serde_json::to_vec(&runtime).expect("runtime manifest must serialize"),
        br#"{"schema_version":1,"runtime_id":"runtime","revision":"0123456789abcdef0123456789abcdef01234567","license":"MIT","backend":"cpu","artifacts":[{"path":"bin/runtime","size_bytes":1,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}],"platforms":[{"os":"linux","arch":"x86_64"}]}"#
    );
}

fn assert_manifest_path_accepts(path: &str) {
    let model = parse_model_manifest(&model_manifest(&[path]));
    let runtime = parse_runtime_manifest(&runtime_manifest(&[path]));
    assert!(model.is_ok(), "model parser rejected valid shared path");
    assert!(runtime.is_ok(), "runtime parser rejected valid shared path");
}

fn assert_manifest_path_rejects(path: &str) {
    for result in [
        parse_model_manifest(&model_manifest(&[path])).map(|_| ()),
        parse_runtime_manifest(&runtime_manifest(&[path])).map(|_| ()),
    ] {
        let error = result.expect_err("manifest parser accepted invalid shared path");
        assert_eq!(error.code(), "manifest.unsafe_path");
        assert_eq!(error.to_string(), "artifact path is unsafe");
        assert!(matches!(
            error,
            ManifestError::UnsafePath { path: actual } if actual == path
        ));
    }
}

fn model_manifest(paths: &[&str]) -> Vec<u8> {
    manifest(paths, true)
}

fn runtime_manifest(paths: &[&str]) -> Vec<u8> {
    manifest(paths, false)
}

fn manifest(paths: &[&str], model: bool) -> Vec<u8> {
    let artifacts: Vec<_> = paths
        .iter()
        .map(|path| {
            serde_json::json!({
                "path": path,
                "size_bytes": 1,
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            })
        })
        .collect();
    let value = if model {
        serde_json::json!({
            "schema_version": 1,
            "model_id": "model",
            "revision": "0123456789abcdef0123456789abcdef01234567",
            "license": "MIT",
            "artifacts": artifacts,
            "runtime_ids": ["runtime"]
        })
    } else {
        serde_json::json!({
            "schema_version": 1,
            "runtime_id": "runtime",
            "revision": "0123456789abcdef0123456789abcdef01234567",
            "license": "MIT",
            "backend": "cpu",
            "artifacts": artifacts,
            "platforms": [{ "os": "linux", "arch": "x86_64" }]
        })
    };
    serde_json::to_vec(&value).expect("test manifest must serialize")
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

fn take_portable_error<T>(
    result: Result<T, nativeinfer_core::portable::PortablePathError>,
) -> nativeinfer_core::portable::PortablePathError {
    match result {
        Ok(_) => panic!("invalid portable value unexpectedly parsed"),
        Err(error) => error,
    }
}

fn take_primitive_error<T>(result: Result<T, PrimitiveBuildError>) -> PrimitiveBuildError {
    match result {
        Ok(_) => panic!("invalid primitive unexpectedly parsed"),
        Err(error) => error,
    }
}
