use nativeinfer_core::manifest::{
    Architecture, BackendKind, ManifestError, OperatingSystem, parse_model_manifest,
    parse_runtime_manifest,
};

#[test]
fn parses_reviewed_model_and_runtime_manifests() {
    let model = parse_model_manifest(include_bytes!("fixtures/manifests/model-valid.json"))
        .expect("reviewed model fixture must parse");
    let runtime = parse_runtime_manifest(include_bytes!("fixtures/manifests/runtime-valid.json"))
        .expect("reviewed runtime fixture must parse");

    assert_eq!(model.model_id(), "qwen3-asr-0.6b");
    assert_eq!(model.runtime_ids(), ["mlx-qwen3-asr"]);
    assert_eq!(runtime.backend(), BackendKind::Mlx);
    assert!(runtime.supports(OperatingSystem::Macos, Architecture::Aarch64));
}

#[test]
fn rejects_invalid_hash_with_stable_code() {
    let mut value: serde_json::Value =
        serde_json::from_slice(include_bytes!("fixtures/manifests/model-valid.json"))
            .expect("fixture is JSON");
    value["artifacts"][0]["sha256"] = serde_json::json!("ABC");
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_model_manifest(&bytes).expect_err("bad hash must fail");

    assert_eq!(error.code(), "manifest.invalid_sha256");
    assert!(matches!(error, ManifestError::InvalidSha256 { .. }));
}

#[test]
fn rejects_invalid_model_manifest_values_with_stable_codes_and_messages() {
    struct Case {
        name: &'static str,
        mutate: fn(&mut serde_json::Value),
        code: &'static str,
        message: &'static str,
    }

    let cases = [
        Case {
            name: "unsupported schema",
            mutate: |value| value["schema_version"] = serde_json::json!(2),
            code: "manifest.unsupported_schema",
            message: "manifest schema version is unsupported",
        },
        Case {
            name: "unversioned revision",
            mutate: |value| value["revision"] = serde_json::json!("main"),
            code: "manifest.invalid_revision",
            message: "manifest revision is not an immutable identifier",
        },
        Case {
            name: "missing license",
            mutate: |value| {
                value
                    .as_object_mut()
                    .expect("fixture is an object")
                    .remove("license");
            },
            code: "manifest.missing_field",
            message: "required manifest field is missing",
        },
        Case {
            name: "reserved license",
            mutate: |value| value["license"] = serde_json::json!("unknown"),
            code: "manifest.invalid_license",
            message: "manifest license uses a reserved placeholder",
        },
        Case {
            name: "zero artifact size",
            mutate: |value| value["artifacts"][0]["size_bytes"] = serde_json::json!(0),
            code: "manifest.invalid_size",
            message: "artifact size must be greater than zero",
        },
        Case {
            name: "parent directory artifact path",
            mutate: |value| value["artifacts"][0]["path"] = serde_json::json!("../escape"),
            code: "manifest.unsafe_path",
            message: "artifact path is unsafe",
        },
        Case {
            name: "drive-qualified artifact path",
            mutate: |value| value["artifacts"][0]["path"] = serde_json::json!("C:/escape"),
            code: "manifest.unsafe_path",
            message: "artifact path is unsafe",
        },
        Case {
            name: "duplicate artifact path",
            mutate: |value| {
                let duplicate = value["artifacts"][0].clone();
                value["artifacts"]
                    .as_array_mut()
                    .expect("fixture artifacts are an array")
                    .push(duplicate);
            },
            code: "manifest.duplicate_path",
            message: "artifact path is duplicated",
        },
        Case {
            name: "uppercase artifact hash",
            mutate: |value| {
                value["artifacts"][0]["sha256"] = serde_json::json!(
                    "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
                );
            },
            code: "manifest.invalid_sha256",
            message: "artifact SHA-256 digest is invalid",
        },
    ];

    for case in cases {
        let mut value = reviewed_model_manifest();
        (case.mutate)(&mut value);
        let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
        let error = parse_model_manifest(&bytes).expect_err(case.name);

        assert_eq!(error.code(), case.code, "{}", case.name);
        assert_eq!(error.to_string(), case.message, "{}", case.name);
    }
}

#[test]
fn rejects_invalid_json_with_a_stable_code_and_message() {
    let error = parse_model_manifest(b"not JSON").expect_err("malformed JSON must fail");

    assert_eq!(error.code(), "manifest.invalid_json");
    assert_eq!(error.to_string(), "manifest JSON is invalid");
}

#[test]
fn rejects_a_runtime_without_platforms_with_a_stable_code_and_message() {
    let mut value = reviewed_runtime_manifest();
    value["platforms"] = serde_json::json!([]);
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_runtime_manifest(&bytes).expect_err("runtime needs a platform");

    assert_eq!(error.code(), "manifest.empty_platforms");
    assert_eq!(
        error.to_string(),
        "runtime manifest has no supported platforms"
    );
}

#[test]
fn rejects_a_runtime_without_backend_with_a_stable_code_variant_and_message() {
    let mut value = reviewed_runtime_manifest();
    value
        .as_object_mut()
        .expect("fixture is an object")
        .remove("backend");
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_runtime_manifest(&bytes).expect_err("runtime needs a backend");

    assert_eq!(error.code(), "manifest.missing_field");
    assert!(matches!(
        error,
        ManifestError::MissingField { field: "backend" }
    ));
    assert_eq!(error.to_string(), "required manifest field is missing");
}

#[test]
fn accepts_non_empty_opaque_license_values() {
    let mut value = reviewed_model_manifest();
    value["license"] = serde_json::json!("LicenseRef-Model-Community");
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");

    let model = parse_model_manifest(&bytes).expect("opaque licenses remain valid");

    assert_eq!(model.license(), "LicenseRef-Model-Community");
}

#[test]
fn rejects_artifact_path_segments_disallowed_by_portable_filename_rules() {
    struct Case {
        name: &'static str,
        path: &'static str,
    }

    let cases = [
        Case {
            name: "NUL",
            path: "models/\0weights.bin",
        },
        Case {
            name: "control character",
            path: "models/\u{0001}weights.bin",
        },
        Case {
            name: "less-than sign",
            path: "models/<weights.bin",
        },
        Case {
            name: "greater-than sign",
            path: "models/weights>.bin",
        },
        Case {
            name: "quotation mark",
            path: "models/weights\".bin",
        },
        Case {
            name: "vertical bar",
            path: "models/weights|.bin",
        },
        Case {
            name: "question mark",
            path: "models/weights?.bin",
        },
        Case {
            name: "asterisk",
            path: "models/weights*.bin",
        },
        Case {
            name: "segment ending in dot",
            path: "models/weights.",
        },
        Case {
            name: "segment ending in space",
            path: "models/weights ",
        },
        Case {
            name: "CON device name",
            path: "models/CON",
        },
        Case {
            name: "PRN device name with extension",
            path: "models/prN.bin",
        },
        Case {
            name: "AUX device name",
            path: "models/AuX",
        },
        Case {
            name: "NUL device name with extension",
            path: "models/nul.model",
        },
        Case {
            name: "COM1 device name",
            path: "models/COM1",
        },
        Case {
            name: "COM2 device name with extension",
            path: "models/com2.bin",
        },
        Case {
            name: "COM3 device name",
            path: "models/COM3",
        },
        Case {
            name: "COM4 device name",
            path: "models/com4.bin",
        },
        Case {
            name: "COM5 device name",
            path: "models/COM5",
        },
        Case {
            name: "COM6 device name",
            path: "models/com6.bin",
        },
        Case {
            name: "COM7 device name",
            path: "models/COM7",
        },
        Case {
            name: "COM8 device name",
            path: "models/com8.bin",
        },
        Case {
            name: "COM9 device name",
            path: "models/COM9",
        },
        Case {
            name: "LPT1 device name",
            path: "models/lpt1.bin",
        },
        Case {
            name: "LPT2 device name",
            path: "models/LPT2",
        },
        Case {
            name: "LPT3 device name with extension",
            path: "models/lpt3.bin",
        },
        Case {
            name: "LPT4 device name",
            path: "models/LPT4",
        },
        Case {
            name: "LPT5 device name with extension",
            path: "models/lpt5.bin",
        },
        Case {
            name: "LPT6 device name",
            path: "models/LPT6",
        },
        Case {
            name: "LPT7 device name with extension",
            path: "models/lpt7.bin",
        },
        Case {
            name: "LPT8 device name",
            path: "models/LPT8",
        },
        Case {
            name: "LPT9 device name with extension",
            path: "models/lpt9.bin",
        },
        Case {
            name: "COM superscript one device name",
            path: "models/COM¹.bin",
        },
        Case {
            name: "COM superscript two device name",
            path: "models/com²",
        },
        Case {
            name: "COM superscript three device name",
            path: "models/COM³",
        },
        Case {
            name: "LPT superscript one device name",
            path: "models/lpt¹",
        },
        Case {
            name: "LPT superscript two device name",
            path: "models/LPT².bin",
        },
        Case {
            name: "LPT superscript three device name",
            path: "models/lpt³",
        },
    ];

    for case in cases {
        let mut value = reviewed_model_manifest();
        value["artifacts"][0]["path"] = serde_json::json!(case.path);
        let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
        let error = parse_model_manifest(&bytes).expect_err(case.name);

        assert_eq!(error.code(), "manifest.unsafe_path", "{}", case.name);
        assert_eq!(
            error.to_string(),
            "artifact path is unsafe",
            "{}",
            case.name
        );
        assert!(
            matches!(error, ManifestError::UnsafePath { path } if path == case.path),
            "{}",
            case.name
        );
    }
}

#[test]
fn rejects_ascii_casefolded_duplicate_artifact_paths_with_the_second_raw_path() {
    let mut value = reviewed_model_manifest();
    value["artifacts"][0]["path"] = serde_json::json!("Weights/Model.safetensors");
    let mut duplicate = value["artifacts"][0].clone();
    duplicate["path"] = serde_json::json!("weights/model.SAFETENSORS");
    value["artifacts"]
        .as_array_mut()
        .expect("fixture artifacts are an array")
        .push(duplicate);
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_model_manifest(&bytes).expect_err("ASCII-case aliases must fail");

    assert_eq!(error.code(), "manifest.duplicate_path");
    assert_eq!(error.to_string(), "artifact path is duplicated");
    assert!(matches!(
        error,
        ManifestError::DuplicatePath { path } if path == "weights/model.SAFETENSORS"
    ));
}

#[test]
fn rejects_precomposed_unicode_artifact_path_segment() {
    assert_unsafe_artifact_path("weights/modél.safetensors", "precomposed Unicode");
}

#[test]
fn rejects_decomposed_unicode_artifact_path_segment() {
    assert_unsafe_artifact_path("weights/modél.safetensors", "decomposed Unicode");
}

#[test]
fn rejects_artifact_path_segments_with_leading_ascii_space() {
    let mut value = reviewed_model_manifest();
    value["artifacts"][0]["path"] = serde_json::json!("weights/ model.safetensors");
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_model_manifest(&bytes).expect_err("leading ASCII space must fail");

    assert_eq!(error.code(), "manifest.unsafe_path");
    assert_eq!(error.to_string(), "artifact path is unsafe");
    assert!(matches!(
        error,
        ManifestError::UnsafePath { path } if path == "weights/ model.safetensors"
    ));
}

fn assert_unsafe_artifact_path(path: &str, name: &str) {
    let mut value = reviewed_model_manifest();
    value["artifacts"][0]["path"] = serde_json::json!(path);
    let bytes = serde_json::to_vec(&value).expect("mutated fixture serializes");
    let error = parse_model_manifest(&bytes).expect_err(name);

    assert_eq!(error.code(), "manifest.unsafe_path", "{name}");
    assert_eq!(error.to_string(), "artifact path is unsafe", "{name}");
    assert!(
        matches!(error, ManifestError::UnsafePath { path: actual } if actual == path),
        "{name}"
    );
}

fn reviewed_model_manifest() -> serde_json::Value {
    serde_json::from_slice(include_bytes!("fixtures/manifests/model-valid.json"))
        .expect("fixture is JSON")
}

fn reviewed_runtime_manifest() -> serde_json::Value {
    serde_json::from_slice(include_bytes!("fixtures/manifests/runtime-valid.json"))
        .expect("fixture is JSON")
}
