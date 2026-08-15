use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

fn workspace_metadata() -> Value {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("the contract crate must be nested under crates/");
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--locked", "--format-version", "1", "--no-deps"])
        .current_dir(workspace_root)
        .output()
        .expect("Cargo metadata must start");

    assert!(
        output.status.success(),
        "Cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).expect("Cargo metadata must be valid JSON")
}

fn package<'a>(metadata: &'a Value, name: &str) -> &'a Value {
    metadata["packages"]
        .as_array()
        .expect("metadata packages must be an array")
        .iter()
        .find(|package| package["name"].as_str() == Some(name))
        .expect("the expected workspace package must exist")
}

fn dependency_names(package: &Value) -> BTreeSet<&str> {
    package["dependencies"]
        .as_array()
        .expect("package dependencies must be an array")
        .iter()
        .map(|dependency| {
            dependency["name"]
                .as_str()
                .expect("dependency names must be strings")
        })
        .collect()
}

#[test]
fn private_contract_crate_has_one_way_dependency_boundary() {
    let metadata = workspace_metadata();
    let packages = metadata["packages"]
        .as_array()
        .expect("metadata packages must be an array");
    let workspace_members = metadata["workspace_members"]
        .as_array()
        .expect("workspace members must be an array");

    assert_eq!(packages.len(), 3);
    assert_eq!(workspace_members.len(), 3);

    let contract = package(&metadata, "nativeinfer-spike-contract");
    assert_eq!(contract["publish"], serde_json::json!([]));
    assert_eq!(
        dependency_names(contract),
        BTreeSet::from([
            "nativeinfer-core",
            "serde",
            "serde_json",
            "sha2",
            "thiserror",
        ])
    );

    let core = package(&metadata, "nativeinfer-core");
    assert!(!dependency_names(core).contains("nativeinfer-spike-contract"));

    let service = package(&metadata, "nativeinfer-service");
    assert!(!dependency_names(service).contains("nativeinfer-spike-contract"));
}
