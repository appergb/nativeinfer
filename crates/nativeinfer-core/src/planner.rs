use std::cmp::Ordering;

use crate::manifest::{Architecture, BackendKind, OperatingSystem};

/// Hardware class on which a candidate runtime would execute.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    /// General-purpose CPU execution.
    Cpu,
    /// GPU-accelerated execution.
    Gpu,
    /// NPU-accelerated execution.
    Npu,
}

/// Whether a request may fall back from its exact model ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSelection {
    /// Admit only resolver facts for the requested model ID.
    Exact,
    /// Also admit explicitly labeled smaller-model resolver facts.
    AllowSmaller,
}

/// Resolver-supplied relationship between a candidate model and the request.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelRelation {
    /// The candidate represents the requested model.
    Requested,
    /// The candidate represents a smaller substitute model.
    Smaller,
}

/// Why a non-primary execution entry is retained as a fallback.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason {
    /// The fallback uses another compatible backend or device class.
    AlternateBackend,
    /// The fallback moves from a non-CPU primary to CPU execution.
    CpuFallback,
    /// The fallback uses a smaller model explicitly permitted by the caller.
    SmallerModelAllowed,
}

/// Resolver-independent facts about the machine available for planning.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct HardwareInventory {
    /// Operating system that each candidate must target.
    pub os: OperatingSystem,
    /// CPU architecture that each candidate must target.
    pub arch: Architecture,
    /// Memory budget that a candidate's required memory must not exceed.
    pub usable_memory_bytes: u64,
}

/// The requested model ID and the caller's substitution policy.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PlanRequest {
    /// Exact model ID requested by the caller.
    pub model_id: String,
    /// Whether explicitly smaller models may be considered.
    pub selection: ModelSelection,
}

/// Resolver-supplied facts for one possible model/runtime execution path.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ExecutionCandidate {
    /// Candidate model ID.
    pub model_id: String,
    /// Stable identifier of the runtime package or adapter.
    pub runtime_id: String,
    /// Backend selected by the resolver for this candidate.
    pub backend: BackendKind,
    /// Device class used by this candidate.
    pub device: DeviceClass,
    /// Resolver assertion that this candidate is requested or smaller.
    pub model_relation: ModelRelation,
    /// Operating system required by this candidate.
    pub os: OperatingSystem,
    /// CPU architecture required by this candidate.
    pub arch: Architecture,
    /// Required memory budget for this candidate.
    pub required_memory_bytes: u64,
    /// Lower values sort before higher values among otherwise equivalent candidates.
    pub preference_rank: u16,
}

/// A selected execution path with its fallback explanation when applicable.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct PlannedExecution {
    /// Model ID to load for this path.
    pub model_id: String,
    /// Runtime identifier to use for this path.
    pub runtime_id: String,
    /// Backend selected for this path.
    pub backend: BackendKind,
    /// Device class selected for this path.
    pub device: DeviceClass,
    /// Memory budget required for this path.
    pub required_memory_bytes: u64,
    /// `None` for the primary path, otherwise the reason this fallback is retained.
    pub reason: Option<FallbackReason>,
}

/// Ordered execution paths with one primary and zero or more fallbacks.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ExecutionPlan {
    /// Highest-ranked compatible execution path.
    pub primary: PlannedExecution,
    /// Remaining compatible paths in deterministic fallback order.
    pub fallbacks: Vec<PlannedExecution>,
}

impl ExecutionPlan {
    /// Iterates over the primary entry followed by every fallback in plan order.
    pub fn entries(&self) -> impl Iterator<Item = &PlannedExecution> {
        std::iter::once(&self.primary).chain(self.fallbacks.iter())
    }
}

/// Returned when no candidate satisfies platform, memory, and model-selection rules.
#[derive(Debug, thiserror::Error, Eq, PartialEq)]
#[error("no compatible execution plan fits {available_memory_bytes} bytes")]
pub struct PlanError {
    /// Usable-memory budget supplied to the failed planning attempt.
    pub available_memory_bytes: u64,
}

impl PlanError {
    /// Returns the stable machine-readable code `planner.no_compatible_plan`.
    pub const fn code(&self) -> &'static str {
        "planner.no_compatible_plan"
    }
}

/// Ranks resolver-supplied candidates without probing hardware or performing I/O.
///
/// A `Requested` candidate is admitted only when its model ID equals
/// [`PlanRequest::model_id`]. A `Smaller` candidate is admitted only when its model
/// ID differs and the caller selected [`ModelSelection::AllowSmaller`]. Compatible
/// entries sort by requested before smaller, then ascending `preference_rank`, then
/// lexical `runtime_id`. Ties sort by `model_id`, backend, device class, and required
/// memory so all distinct candidate facts have a deterministic order. Fallback reasons take precedence as
/// `SmallerModelAllowed`, then `CpuFallback`, then `AlternateBackend`. An empty
/// result returns the stable [`PlanError::code`] value
/// `planner.no_compatible_plan`.
pub fn rank_candidates(
    request: &PlanRequest,
    inventory: &HardwareInventory,
    candidates: &[ExecutionCandidate],
) -> Result<ExecutionPlan, PlanError> {
    let mut compatible = candidates
        .iter()
        .filter(|item| item.os == inventory.os && item.arch == inventory.arch)
        .filter(|item| item.required_memory_bytes <= inventory.usable_memory_bytes)
        .filter(|item| match item.model_relation {
            ModelRelation::Requested => item.model_id == request.model_id,
            ModelRelation::Smaller => {
                item.model_id != request.model_id
                    && request.selection == ModelSelection::AllowSmaller
            }
        })
        .cloned()
        .collect::<Vec<_>>();

    compatible.sort_by(compare_candidates);

    let Some(first) = compatible.first() else {
        return Err(PlanError {
            available_memory_bytes: inventory.usable_memory_bytes,
        });
    };
    let primary_device = first.device;
    let mut planned = compatible.into_iter().enumerate().map(|(index, item)| {
        let reason = if index == 0 {
            None
        } else if item.model_relation == ModelRelation::Smaller {
            Some(FallbackReason::SmallerModelAllowed)
        } else if item.device == DeviceClass::Cpu && primary_device != DeviceClass::Cpu {
            Some(FallbackReason::CpuFallback)
        } else {
            Some(FallbackReason::AlternateBackend)
        };
        PlannedExecution {
            model_id: item.model_id,
            runtime_id: item.runtime_id,
            backend: item.backend,
            device: item.device,
            required_memory_bytes: item.required_memory_bytes,
            reason,
        }
    });
    let primary = planned.next().ok_or(PlanError {
        available_memory_bytes: inventory.usable_memory_bytes,
    })?;
    Ok(ExecutionPlan {
        primary,
        fallbacks: planned.collect(),
    })
}

fn compare_candidates(left: &ExecutionCandidate, right: &ExecutionCandidate) -> Ordering {
    model_relation_key(left.model_relation)
        .cmp(&model_relation_key(right.model_relation))
        .then(left.preference_rank.cmp(&right.preference_rank))
        .then(left.runtime_id.cmp(&right.runtime_id))
        .then(left.model_id.cmp(&right.model_id))
        .then(backend_key(left.backend).cmp(backend_key(right.backend)))
        .then(device_key(left.device).cmp(device_key(right.device)))
        .then(left.required_memory_bytes.cmp(&right.required_memory_bytes))
}

fn model_relation_key(relation: ModelRelation) -> u8 {
    match relation {
        ModelRelation::Requested => 0,
        ModelRelation::Smaller => 1,
    }
}

fn backend_key(backend: BackendKind) -> &'static str {
    match backend {
        BackendKind::Cpu => "cpu",
        BackendKind::LlamaCpp => "llama_cpp",
        BackendKind::Mlx => "mlx",
        BackendKind::Onnx => "onnx",
        BackendKind::Sherpa => "sherpa",
    }
}

fn device_key(device: DeviceClass) -> &'static str {
    match device {
        DeviceClass::Cpu => "cpu",
        DeviceClass::Gpu => "gpu",
        DeviceClass::Npu => "npu",
    }
}
