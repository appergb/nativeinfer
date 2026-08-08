//! Backend-neutral manifest contract facts at the serialized, process-adjacent boundary.
//!
//! These values describe model and runtime packages exchanged with NativeInfer backends;
//! they are not a commitment to a stable, embeddable public SDK.

use serde::{Deserialize, de::DeserializeOwned};

/// Operating system named by a runtime platform selector.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingSystem {
    /// Apple macOS.
    Macos,
    /// Microsoft Windows.
    Windows,
    /// Linux.
    Linux,
}

/// CPU architecture named by a runtime platform selector.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture {
    /// 64-bit ARM architecture.
    Aarch64,
    /// 64-bit x86 architecture.
    X86_64,
}

/// Backend implementation named by a runtime manifest.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackendKind {
    /// Apple MLX backend.
    Mlx,
    /// ONNX Runtime backend.
    Onnx,
    /// Sherpa backend.
    Sherpa,
    /// llama.cpp backend.
    LlamaCpp,
    /// Generic CPU backend.
    Cpu,
}

/// Operating-system and architecture facts supported by a runtime package.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, serde::Serialize)]
pub struct PlatformSelector {
    /// Operating system supported by the runtime package.
    pub os: OperatingSystem,
    /// CPU architecture supported by the runtime package.
    pub arch: Architecture,
}

/// A downloadable artifact declared by a model or runtime manifest.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Artifact {
    path: String,
    size_bytes: u64,
    sha256: String,
}

impl Artifact {
    /// Returns the portable relative artifact path declared by the manifest.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the required artifact size in bytes.
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// Returns the lowercase SHA-256 digest declared for the artifact.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// Validated backend-neutral facts for a model package manifest.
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
    /// Returns the supported manifest schema version.
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Returns the model package identifier.
    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    /// Returns the immutable revision identifier.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// Returns the package's opaque license identifier.
    pub fn license(&self) -> &str {
        &self.license
    }

    /// Returns the model package artifacts in manifest order.
    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// Returns runtime package identifiers referenced by this model package.
    pub fn runtime_ids(&self) -> &[String] {
        &self.runtime_ids
    }
}

/// Validated backend-neutral facts for a runtime package manifest.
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
    /// Returns the supported manifest schema version.
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Returns the runtime package identifier.
    pub fn runtime_id(&self) -> &str {
        &self.runtime_id
    }

    /// Returns the immutable revision identifier.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// Returns the package's opaque license identifier.
    pub fn license(&self) -> &str {
        &self.license
    }

    /// Returns the backend implementation declared by the runtime package.
    pub const fn backend(&self) -> BackendKind {
        self.backend
    }

    /// Returns the runtime package artifacts in manifest order.
    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// Returns the platform selectors declared by the runtime package.
    pub fn platforms(&self) -> &[PlatformSelector] {
        &self.platforms
    }

    /// Returns whether this runtime package supports the supplied platform facts.
    pub fn supports(&self, os: OperatingSystem, arch: Architecture) -> bool {
        self.platforms
            .iter()
            .any(|item| item.os == os && item.arch == arch)
    }
}

/// A stable validation failure for the manifest process boundary.
#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    /// The serialized input could not be decoded as a manifest.
    #[error("manifest JSON is invalid")]
    InvalidJson { message: String },
    /// The serialized manifest declared an unsupported schema version.
    #[error("manifest schema version is unsupported")]
    UnsupportedSchema { actual: u32 },
    /// A required manifest field was absent or empty.
    #[error("required manifest field is missing")]
    MissingField { field: &'static str },
    /// The manifest used the reserved `unknown` license placeholder.
    #[error("manifest license uses a reserved placeholder")]
    InvalidLicense { license: String },
    /// The manifest revision was not a supported immutable lowercase digest.
    #[error("manifest revision is not an immutable identifier")]
    InvalidRevision { revision: String },
    /// An artifact SHA-256 digest was malformed.
    #[error("artifact SHA-256 digest is invalid")]
    InvalidSha256 { path: String },
    /// An artifact size was zero.
    #[error("artifact size must be greater than zero")]
    InvalidSize { path: String },
    /// An artifact path was unsafe or not portable across supported filesystems.
    #[error("artifact path is unsafe")]
    UnsafePath { path: String },
    /// More than one artifact declared the same path.
    #[error("artifact path is duplicated")]
    DuplicatePath { path: String },
    /// A runtime manifest declared no supported platforms.
    #[error("runtime manifest has no supported platforms")]
    EmptyPlatforms,
}

impl ManifestError {
    /// Returns the stable machine-readable validation code for this failure.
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

/// Parses and validates serialized facts for a model package manifest.
///
/// The returned value is a backend-neutral contract at the manifest boundary.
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

/// Parses and validates serialized facts for a runtime package manifest.
///
/// The returned value is a backend-neutral contract at the manifest boundary.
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
        if !paths.insert(artifact.path.to_ascii_lowercase()) {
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
        && path.split('/').all(is_portable_path_segment)
}

fn is_portable_path_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.is_ascii()
        && segment != "."
        && segment != ".."
        && !segment.starts_with(' ')
        && !segment.ends_with(['.', ' '])
        && !segment.chars().any(|character| {
            character.is_control() || matches!(character, '<' | '>' | '"' | '|' | '?' | '*')
        })
        && !is_windows_reserved_device_name(segment)
}

fn is_windows_reserved_device_name(segment: &str) -> bool {
    let basename = segment.split_once('.').map_or(segment, |(name, _)| name);
    matches!(
        basename.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "COM¹"
            | "COM²"
            | "COM³"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
            | "LPT¹"
            | "LPT²"
            | "LPT³"
    )
}

fn is_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
