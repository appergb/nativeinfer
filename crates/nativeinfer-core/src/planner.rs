use crate::manifest::{Architecture, BackendKind, OperatingSystem};

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    Cpu,
    Gpu,
    Npu,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSelection {
    Exact,
    AllowSmaller,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelRelation {
    Requested,
    Smaller,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason {
    AlternateBackend,
    CpuFallback,
    SmallerModelAllowed,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct HardwareInventory {
    pub os: OperatingSystem,
    pub arch: Architecture,
    pub usable_memory_bytes: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PlanRequest {
    pub model_id: String,
    pub selection: ModelSelection,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ExecutionCandidate {
    pub model_id: String,
    pub runtime_id: String,
    pub backend: BackendKind,
    pub device: DeviceClass,
    pub model_relation: ModelRelation,
    pub os: OperatingSystem,
    pub arch: Architecture,
    pub required_memory_bytes: u64,
    pub preference_rank: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct PlannedExecution {
    pub model_id: String,
    pub runtime_id: String,
    pub backend: BackendKind,
    pub device: DeviceClass,
    pub required_memory_bytes: u64,
    pub reason: Option<FallbackReason>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ExecutionPlan {
    pub primary: PlannedExecution,
    pub fallbacks: Vec<PlannedExecution>,
}

impl ExecutionPlan {
    pub fn entries(&self) -> impl Iterator<Item = &PlannedExecution> {
        std::iter::once(&self.primary).chain(self.fallbacks.iter())
    }
}

#[derive(Debug, thiserror::Error, Eq, PartialEq)]
#[error("no compatible execution plan fits {available_memory_bytes} bytes")]
pub struct PlanError {
    pub available_memory_bytes: u64,
}

impl PlanError {
    pub const fn code(&self) -> &'static str {
        "planner.no_compatible_plan"
    }
}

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

    compatible.sort_by(|left, right| {
        let left_substitution = left.model_relation == ModelRelation::Smaller;
        let right_substitution = right.model_relation == ModelRelation::Smaller;
        left_substitution
            .cmp(&right_substitution)
            .then(left.preference_rank.cmp(&right.preference_rank))
            .then(left.runtime_id.cmp(&right.runtime_id))
    });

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
