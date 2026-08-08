use serde::{Deserialize, de::DeserializeOwned};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingSystem {
    Macos,
    Windows,
    Linux,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture {
    Aarch64,
    X86_64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackendKind {
    Mlx,
    Onnx,
    Sherpa,
    LlamaCpp,
    Cpu,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
pub struct PlatformSelector {
    pub os: OperatingSystem,
    pub arch: Architecture,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Artifact {
    path: String,
    size_bytes: u64,
    sha256: String,
}

impl Artifact {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ModelManifest {
    schema_version: u32,
    model_id: String,
    revision: String,
    license: String,
    artifacts: Vec<Artifact>,
    runtime_ids: Vec<String>,
}

impl ModelManifest {
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    pub fn revision(&self) -> &str {
        &self.revision
    }

    pub fn license(&self) -> &str {
        &self.license
    }

    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    pub fn runtime_ids(&self) -> &[String] {
        &self.runtime_ids
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct RuntimeManifest {
    schema_version: u32,
    runtime_id: String,
    revision: String,
    license: String,
    backend: BackendKind,
    artifacts: Vec<Artifact>,
    platforms: Vec<PlatformSelector>,
}

impl RuntimeManifest {
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn runtime_id(&self) -> &str {
        &self.runtime_id
    }

    pub fn revision(&self) -> &str {
        &self.revision
    }

    pub fn license(&self) -> &str {
        &self.license
    }

    pub const fn backend(&self) -> BackendKind {
        self.backend
    }

    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    pub fn platforms(&self) -> &[PlatformSelector] {
        &self.platforms
    }

    pub fn supports(&self, os: OperatingSystem, arch: Architecture) -> bool {
        self.platforms
            .iter()
            .any(|item| item.os == os && item.arch == arch)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("manifest JSON is invalid")]
    InvalidJson { message: String },
    #[error("manifest schema version is unsupported")]
    UnsupportedSchema { actual: u32 },
    #[error("required manifest field is missing")]
    MissingField { field: &'static str },
    #[error("manifest license uses a reserved placeholder")]
    InvalidLicense { license: String },
    #[error("manifest revision is not an immutable identifier")]
    InvalidRevision { revision: String },
    #[error("artifact SHA-256 digest is invalid")]
    InvalidSha256 { path: String },
    #[error("artifact size must be greater than zero")]
    InvalidSize { path: String },
    #[error("artifact path is unsafe")]
    UnsafePath { path: String },
    #[error("artifact path is duplicated")]
    DuplicatePath { path: String },
    #[error("runtime manifest has no supported platforms")]
    EmptyPlatforms,
}

impl ManifestError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidJson { .. } => "manifest.invalid_json",
            Self::UnsupportedSchema { .. } => "manifest.unsupported_schema",
            Self::MissingField { .. } => "manifest.missing_field",
            Self::InvalidLicense { .. } => "manifest.invalid_license",
            Self::InvalidRevision { .. } => "manifest.invalid_revision",
            Self::InvalidSha256 { .. } => "manifest.invalid_sha256",
            Self::InvalidSize { .. } => "manifest.invalid_size",
            Self::UnsafePath { .. } => "manifest.unsafe_path",
            Self::DuplicatePath { .. } => "manifest.duplicate_path",
            Self::EmptyPlatforms => "manifest.empty_platforms",
        }
    }
}

#[derive(Deserialize)]
struct RawArtifact {
    #[serde(default)]
    path: String,
    #[serde(default)]
    size_bytes: u64,
    #[serde(default)]
    sha256: String,
}

#[derive(Deserialize)]
struct RawModelManifest {
    #[serde(default)]
    schema_version: u32,
    #[serde(default)]
    model_id: String,
    #[serde(default)]
    revision: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    artifacts: Vec<RawArtifact>,
    #[serde(default)]
    runtime_ids: Vec<String>,
}

#[derive(Deserialize)]
struct RawRuntimeManifest {
    #[serde(default)]
    schema_version: u32,
    #[serde(default)]
    runtime_id: String,
    #[serde(default)]
    revision: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    backend: Option<BackendKind>,
    #[serde(default)]
    artifacts: Vec<RawArtifact>,
    #[serde(default)]
    platforms: Vec<PlatformSelector>,
}

pub fn parse_model_manifest(input: &[u8]) -> Result<ModelManifest, ManifestError> {
    let raw: RawModelManifest = deserialize(input)?;
    validate_schema(raw.schema_version)?;
    validate_required(&raw.model_id, "model_id")?;
    validate_required(&raw.revision, "revision")?;
    validate_required(&raw.license, "license")?;
    validate_referenced_ids(&raw.runtime_ids, "runtime_ids")?;
    validate_license(&raw.license)?;
    validate_revision(&raw.revision)?;
    let artifacts = validate_artifacts(raw.artifacts)?;

    Ok(ModelManifest {
        schema_version: raw.schema_version,
        model_id: raw.model_id,
        revision: raw.revision,
        license: raw.license,
        artifacts,
        runtime_ids: raw.runtime_ids,
    })
}

pub fn parse_runtime_manifest(input: &[u8]) -> Result<RuntimeManifest, ManifestError> {
    let raw: RawRuntimeManifest = deserialize(input)?;
    validate_schema(raw.schema_version)?;
    validate_required(&raw.runtime_id, "runtime_id")?;
    validate_required(&raw.revision, "revision")?;
    validate_required(&raw.license, "license")?;
    validate_license(&raw.license)?;
    validate_revision(&raw.revision)?;
    let artifacts = validate_artifacts(raw.artifacts)?;
    if raw.platforms.is_empty() {
        return Err(ManifestError::EmptyPlatforms);
    }

    Ok(RuntimeManifest {
        schema_version: raw.schema_version,
        runtime_id: raw.runtime_id,
        revision: raw.revision,
        license: raw.license,
        backend: raw
            .backend
            .ok_or(ManifestError::MissingField { field: "backend" })?,
        artifacts,
        platforms: raw.platforms,
    })
}

fn deserialize<T: DeserializeOwned>(input: &[u8]) -> Result<T, ManifestError> {
    serde_json::from_slice(input).map_err(|error| ManifestError::InvalidJson {
        message: error.to_string(),
    })
}

fn validate_schema(actual: u32) -> Result<(), ManifestError> {
    if actual == 1 {
        Ok(())
    } else {
        Err(ManifestError::UnsupportedSchema { actual })
    }
}

fn validate_required(value: &str, field: &'static str) -> Result<(), ManifestError> {
    if value.is_empty() {
        Err(ManifestError::MissingField { field })
    } else {
        Ok(())
    }
}

fn validate_referenced_ids(values: &[String], field: &'static str) -> Result<(), ManifestError> {
    if values.is_empty() || values.iter().any(|value| value.is_empty()) {
        Err(ManifestError::MissingField { field })
    } else {
        Ok(())
    }
}

fn validate_license(license: &str) -> Result<(), ManifestError> {
    if license.eq_ignore_ascii_case("unknown") {
        Err(ManifestError::InvalidLicense {
            license: license.to_owned(),
        })
    } else {
        Ok(())
    }
}

fn validate_revision(revision: &str) -> Result<(), ManifestError> {
    if is_lower_hex(revision, 40) || is_lower_hex(revision, 64) {
        Ok(())
    } else {
        Err(ManifestError::InvalidRevision {
            revision: revision.to_owned(),
        })
    }
}

fn validate_artifacts(raw_artifacts: Vec<RawArtifact>) -> Result<Vec<Artifact>, ManifestError> {
    if raw_artifacts.is_empty() {
        return Err(ManifestError::MissingField { field: "artifacts" });
    }

    let artifacts: Vec<Artifact> = raw_artifacts
        .into_iter()
        .map(|artifact| {
            if !is_portable_path(&artifact.path) {
                return Err(ManifestError::UnsafePath {
                    path: artifact.path,
                });
            }
            if artifact.size_bytes == 0 {
                return Err(ManifestError::InvalidSize {
                    path: artifact.path,
                });
            }
            if !is_lower_hex(&artifact.sha256, 64) {
                return Err(ManifestError::InvalidSha256 {
                    path: artifact.path,
                });
            }

            Ok(Artifact {
                path: artifact.path,
                size_bytes: artifact.size_bytes,
                sha256: artifact.sha256,
            })
        })
        .collect::<Result<_, _>>()?;

    let mut paths = std::collections::BTreeSet::new();
    for artifact in &artifacts {
        if !paths.insert(&artifact.path) {
            return Err(ManifestError::DuplicatePath {
                path: artifact.path.clone(),
            });
        }
    }

    Ok(artifacts)
}

fn is_portable_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.starts_with('\\')
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn is_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
