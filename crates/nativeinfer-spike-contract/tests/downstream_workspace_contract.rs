use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, OnceLock};

static DOWNSTREAM_CHECK_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static DOWNSTREAM_TARGET: OnceLock<PathBuf> = OnceLock::new();

#[test]
fn every_configuration_reuses_one_target_nested_under_the_outer_cargo_target() {
    let executable = std::env::current_exe().expect("current test executable must resolve");
    let artifact_target = executable
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("test executable must be nested below the outer Cargo target")
        .to_path_buf();
    let outer_target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .filter(|target| target.is_absolute())
        .unwrap_or(artifact_target);
    let expected = outer_target.join("nativeinfer-phase2-task-02-downstream");
    let configurations = [
        ("downstream-public-surface", "default"),
        ("raw-scalar", "default"),
        ("raw-portable-path", "default"),
        ("raw-portable-path", "raw-portable-privacy"),
        ("portable-value-traits", "default"),
        ("portable-identity-serde", "default"),
        ("portable-error-detail", "default"),
    ];

    for (bin, configuration) in configurations {
        let actual = downstream_target(bin, configuration);
        assert_eq!(
            actual, expected,
            "unexpected target for {bin}/{configuration}"
        );
        assert!(actual.starts_with(&outer_target));
    }
}

#[test]
fn primitive_surface() {
    let _guard = downstream_lock();
    let output = cargo_check("downstream-public-surface", &[]);
    assert!(
        output.status.success(),
        "downstream public surface failed:\n{}",
        combined_output(&output)
    );
}

#[test]
fn forbidden_nominal_contract_is_rejected_with_specific_diagnostics() {
    let _guard = downstream_lock();
    let cases = [
        CompileFailCase {
            bin: "raw-scalar",
            cargo_args: &[],
            anchors: &[
                "expected `JsonSafeU64`, found integer",
                "expected `UnixMillis`, found integer",
                "expected `Sha256Digest`, found `&str`",
                "expected `ImmutableRevision`, found `&str`",
                "expected `SafeToken`, found `&str`",
                "expected `OpaqueId`, found `&str`",
                "expected `SafeReferenceId`, found `&str`",
                "expected `PortablePathSegmentId`, found `&str`",
                "expected `PortableRelativeRef`, found `&str`",
                "expected `EvidenceArtifactStorageKey`, found `&str`",
                "expected `LanguageTag`, found `&str`",
                "expected `AttemptNumber`, found integer",
                "expected `ExitCode`, found integer",
                "expected `SignalNumber`, found integer",
                "cannot initialize a tuple struct which contains private fields",
                "let _ = JsonSafeU64(1);",
                "let _ = UnixMillis(1);",
                "let _ = Sha256Digest(String::new());",
                "let _ = ImmutableRevision(String::new());",
                "let _ = SafeToken(String::new());",
                "let _ = OpaqueId(String::new());",
                "let _ = SafeReferenceId(String::new());",
                "let _ = PortablePathSegmentId(String::new());",
                "let _ = PortableRelativeRef(String::new());",
                "let _ = EvidenceArtifactStorageKey(String::new());",
                "let _ = LanguageTag(String::new());",
                "let _ = AttemptNumber(1);",
                "let _ = ExitCode(0);",
                "let _ = SignalNumber(1);",
            ],
            repeated_anchors: &[(
                "cannot initialize a tuple struct which contains private fields",
                14,
            )],
        },
        CompileFailCase {
            bin: "raw-portable-path",
            cargo_args: &[],
            anchors: &[
                "expected `ValidatedPortablePath`, found `String`",
                "expected `ValidatedPortablePathSegment`, found `&str`",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "raw-portable-path",
            cargo_args: &[
                "--no-default-features",
                "--features",
                "raw-portable-privacy",
            ],
            anchors: &[
                "fields `spelling` and `identity_key` of struct `ValidatedPortablePath` are private",
                "field `spelling` of struct `ValidatedPortablePathSegment` is private",
                "field `folded_spelling` of struct `PortablePathIdentityKey` is private",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "portable-value-traits",
            cargo_args: &[],
            anchors: &[
                "ValidatedPortablePath: Clone",
                "ValidatedPortablePath: Copy",
                "ValidatedPortablePath` doesn't implement `Debug",
                "ValidatedPortablePath` doesn't implement `std::fmt::Display",
                "ValidatedPortablePath: serde::Serialize",
                "ValidatedPortablePath: serde::Deserialize",
                "ValidatedPortablePath: AsRef<str>",
                "ValidatedPortablePath: Deref",
                "ValidatedPortablePath: From<String>",
                "ValidatedPortablePath: TryFrom<String>",
                "ValidatedPortablePath: Eq",
                "ValidatedPortablePath: Ord",
                "ValidatedPortablePath: Hash",
                "ValidatedPortablePathSegment: Clone",
                "ValidatedPortablePathSegment: Copy",
                "ValidatedPortablePathSegment` doesn't implement `Debug",
                "ValidatedPortablePathSegment` doesn't implement `std::fmt::Display",
                "ValidatedPortablePathSegment: serde::Serialize",
                "ValidatedPortablePathSegment: serde::Deserialize",
                "ValidatedPortablePathSegment: AsRef<str>",
                "ValidatedPortablePathSegment: Deref",
                "ValidatedPortablePathSegment: From<String>",
                "ValidatedPortablePathSegment: TryFrom<String>",
                "ValidatedPortablePathSegment: Eq",
                "ValidatedPortablePathSegment: Ord",
                "ValidatedPortablePathSegment: Hash",
            ],
            repeated_anchors: &[],
        },
        CompileFailCase {
            bin: "portable-identity-serde",
            cargo_args: &[],
            anchors: &[
                "PortablePathIdentityKey: Clone",
                "PortablePathIdentityKey: Copy",
                "PortablePathIdentityKey` doesn't implement `Debug",
                "PortablePathIdentityKey` doesn't implement `std::fmt::Display",
                "PortablePathIdentityKey: serde::Serialize",
                "PortablePathIdentityKey: serde::Deserialize",
                "PortablePathIdentityKey: AsRef<str>",
                "PortablePathIdentityKey: Deref",
                "PortablePathIdentityKey: From<String>",
                "PortablePathIdentityKey: TryFrom<String>",
                "no method named `as_str` found for reference `&PortablePathIdentityKey`",
                "no method named `to_path` found for reference `&PortablePathIdentityKey`",
                "expected `PortablePathIdentityKey`, found `&PortablePathIdentityKey`",
            ],
            repeated_anchors: &[(
                "expected `PortablePathIdentityKey`, found `&PortablePathIdentityKey`",
                2,
            )],
        },
        CompileFailCase {
            bin: "portable-error-detail",
            cargo_args: &[],
            anchors: &[
                "field `kind` of struct `PortablePathError` is private",
                "no method named `input` found for struct `PortablePathError`",
                "no method named `path` found for struct `PortablePathError`",
                "no method named `segment` found for struct `PortablePathError`",
                "no method named `native_source` found for struct `PortablePathError`",
                "no method named `detail` found for struct `PortablePathError`",
                "no method named `input` found for enum `PrimitiveBuildError`",
                "no method named `path` found for enum `PrimitiveBuildError`",
                "no method named `value` found for enum `PrimitiveBuildError`",
                "no method named `native_source` found for enum `PrimitiveBuildError`",
                "no method named `detail` found for enum `PrimitiveBuildError`",
                "field `code` of struct `EvidenceError` is private",
                "field `summary` of struct `EvidenceError` is private",
                "field `pointer` of struct `EvidenceError` is private",
                "no method named `input` found for reference `&EvidenceError`",
                "no method named `path` found for reference `&EvidenceError`",
                "no method named `value` found for reference `&EvidenceError`",
                "no method named `native_source` found for reference `&EvidenceError`",
                "no method named `detail` found for reference `&EvidenceError`",
                "no method named `diagnostic` found for reference `&EvidenceError`",
            ],
            repeated_anchors: &[],
        },
    ];

    for case in cases {
        let output = cargo_check(case.bin, case.cargo_args);
        assert!(
            !output.status.success(),
            "{} unexpectedly compiled",
            case.bin
        );
        let diagnostics = combined_output(&output);
        for anchor in case.anchors {
            assert!(
                diagnostics.contains(anchor),
                "{} lacked diagnostic anchor {anchor:?}:\n{diagnostics}",
                case.bin
            );
        }
        for (anchor, minimum_count) in case.repeated_anchors {
            let actual_count = diagnostics.matches(anchor).count();
            assert!(
                actual_count >= *minimum_count,
                "{} contained {actual_count} occurrences of diagnostic anchor {anchor:?}; expected at least {minimum_count}:\n{diagnostics}",
                case.bin
            );
        }
        if case.bin == "raw-scalar" {
            assert_evidence_nominal_trait_matrix(&diagnostics);
        }
    }
}

struct CompileFailCase {
    bin: &'static str,
    cargo_args: &'static [&'static str],
    anchors: &'static [&'static str],
    repeated_anchors: &'static [(&'static str, usize)],
}

fn downstream_lock() -> std::sync::MutexGuard<'static, ()> {
    DOWNSTREAM_CHECK_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .expect("downstream check lock must not be poisoned")
}

fn cargo_check(bin: &str, extra_args: &[&str]) -> Output {
    let manifest = downstream_manifest();
    let configuration = extra_args.last().copied().unwrap_or("default");
    let target = downstream_target(bin, configuration);
    let mut command = Command::new(env!("CARGO"));
    command.args([
        "check",
        "--manifest-path",
        manifest
            .to_str()
            .expect("downstream manifest path must be UTF-8"),
        "--bin",
        bin,
        "--locked",
        "--offline",
    ]);
    command
        .args(extra_args)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("nested Cargo check must start")
}

fn downstream_manifest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/downstream-workspace/Cargo.toml")
}

fn downstream_target(bin: &str, configuration: &str) -> PathBuf {
    let _ = (bin, configuration);
    DOWNSTREAM_TARGET
        .get_or_init(|| {
            let outer_target = std::env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .filter(|target| target.is_absolute())
                .unwrap_or_else(|| {
                    let executable =
                        std::env::current_exe().expect("current test executable must resolve");
                    executable
                        .parent()
                        .and_then(Path::parent)
                        .and_then(Path::parent)
                        .expect("test executable must be nested below the outer Cargo target")
                        .to_path_buf()
                });
            outer_target.join("nativeinfer-phase2-task-02-downstream")
        })
        .clone()
}

fn combined_output(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn assert_evidence_nominal_trait_matrix(diagnostics: &str) {
    let nominals = [
        "JsonSafeU64",
        "UnixMillis",
        "Sha256Digest",
        "ImmutableRevision",
        "SafeToken",
        "OpaqueId",
        "SafeReferenceId",
        "PortablePathSegmentId",
        "PortableRelativeRef",
        "EvidenceArtifactStorageKey",
        "LanguageTag",
        "AttemptNumber",
        "ExitCode",
        "SignalNumber",
    ];

    for nominal in nominals {
        let anchors = [
            format!("{nominal}: Clone"),
            format!("{nominal}: Copy"),
            format!("{nominal}` doesn't implement `Debug"),
            format!("{nominal}` doesn't implement `std::fmt::Display"),
            format!("{nominal}: serde::Serialize"),
            format!("{nominal}: serde::Deserialize"),
            format!("{nominal}: AsRef<str>"),
            format!("{nominal}: Deref"),
            format!("{nominal}: From<String>"),
            format!("{nominal}: TryFrom<String>"),
            format!("{nominal}: Eq"),
            format!("{nominal}: Ord"),
            format!("{nominal}: Hash"),
        ];
        for anchor in anchors {
            assert!(
                diagnostics.contains(&anchor),
                "raw-scalar lacked {nominal} diagnostic anchor {anchor:?}:\n{diagnostics}"
            );
        }
    }
}
