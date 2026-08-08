use nativeinfer_core::manifest::{Architecture, BackendKind, OperatingSystem};
use nativeinfer_core::planner::{
    DeviceClass, ExecutionCandidate, FallbackReason, HardwareInventory, ModelRelation,
    ModelSelection, PlanRequest, rank_candidates,
};

fn candidate(
    model_id: &str,
    runtime_id: &str,
    backend: BackendKind,
    device: DeviceClass,
    model_relation: ModelRelation,
    required_memory_bytes: u64,
    preference_rank: u16,
) -> ExecutionCandidate {
    ExecutionCandidate {
        model_id: model_id.into(),
        runtime_id: runtime_id.into(),
        backend,
        device,
        model_relation,
        os: OperatingSystem::Macos,
        arch: Architecture::Aarch64,
        required_memory_bytes,
        preference_rank,
    }
}

#[test]
fn ranks_mlx_primary_and_keeps_cpu_fallback() {
    let inventory = HardwareInventory {
        os: OperatingSystem::Macos,
        arch: Architecture::Aarch64,
        usable_memory_bytes: 8_000,
    };
    let request = PlanRequest {
        model_id: "qwen3-asr-0.6b".into(),
        selection: ModelSelection::Exact,
    };
    let candidates = vec![
        candidate(
            "qwen3-asr-0.6b",
            "cpu",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Requested,
            4_000,
            100,
        ),
        candidate(
            "qwen3-asr-0.6b",
            "mlx",
            BackendKind::Mlx,
            DeviceClass::Gpu,
            ModelRelation::Requested,
            5_000,
            10,
        ),
        candidate(
            "qwen3-asr-0.6b",
            "mlx-too-large",
            BackendKind::Mlx,
            DeviceClass::Gpu,
            ModelRelation::Requested,
            9_000,
            0,
        ),
    ];

    let plan =
        rank_candidates(&request, &inventory, &candidates).expect("two exact candidates fit");

    assert_eq!(plan.primary.runtime_id, "mlx");
    assert_eq!(plan.fallbacks[0].runtime_id, "cpu");
    assert_eq!(plan.fallbacks[0].reason, Some(FallbackReason::CpuFallback));
}

#[test]
fn exact_selection_filters_substitutions_and_inconsistent_resolver_facts() {
    let inventory = inventory(8_000);
    let request = PlanRequest {
        model_id: "qwen3-asr-1.7b".into(),
        selection: ModelSelection::Exact,
    };
    let candidates = vec![
        candidate(
            "qwen3-asr-1.7b",
            "requested",
            BackendKind::Mlx,
            DeviceClass::Gpu,
            ModelRelation::Requested,
            5_000,
            0,
        ),
        candidate(
            "qwen3-asr-0.6b",
            "wrong-requested",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Requested,
            1_000,
            0,
        ),
        candidate(
            "qwen3-asr-1.7b",
            "wrong-smaller",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Smaller,
            1_000,
            0,
        ),
        candidate(
            "qwen3-asr-0.6b",
            "smaller",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Smaller,
            1_000,
            0,
        ),
    ];

    let exact_plan =
        rank_candidates(&request, &inventory, &candidates).expect("requested model fits");

    assert!(
        exact_plan
            .entries()
            .all(|entry| entry.model_id == "qwen3-asr-1.7b")
    );
    assert_eq!(exact_plan.primary.runtime_id, "requested");
}

#[test]
fn allow_smaller_filters_inconsistent_resolver_facts() {
    let plan = rank_candidates(
        &PlanRequest {
            model_id: "qwen3-asr-1.7b".into(),
            selection: ModelSelection::AllowSmaller,
        },
        &inventory(8_000),
        &[
            candidate(
                "qwen3-asr-1.7b",
                "requested",
                BackendKind::Mlx,
                DeviceClass::Gpu,
                ModelRelation::Requested,
                5_000,
                0,
            ),
            candidate(
                "qwen3-asr-0.6b",
                "wrong-requested",
                BackendKind::Cpu,
                DeviceClass::Cpu,
                ModelRelation::Requested,
                1_000,
                0,
            ),
            candidate(
                "qwen3-asr-1.7b",
                "wrong-smaller",
                BackendKind::Cpu,
                DeviceClass::Cpu,
                ModelRelation::Smaller,
                1_000,
                0,
            ),
            candidate(
                "qwen3-asr-0.6b",
                "valid-smaller",
                BackendKind::Cpu,
                DeviceClass::Cpu,
                ModelRelation::Smaller,
                1_000,
                0,
            ),
        ],
    )
    .expect("requested and valid smaller candidates fit");

    let runtime_ids = plan
        .entries()
        .map(|entry| entry.runtime_id.as_str())
        .collect::<Vec<_>>();

    assert_eq!(runtime_ids, ["requested", "valid-smaller"]);
}

#[test]
fn returns_stable_error_when_memory_is_insufficient() {
    let error = rank_candidates(
        &PlanRequest {
            model_id: "qwen3-asr-0.6b".into(),
            selection: ModelSelection::Exact,
        },
        &inventory(999),
        &[candidate(
            "qwen3-asr-0.6b",
            "too-large",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Requested,
            1_000,
            0,
        )],
    )
    .expect_err("candidate exceeds usable memory");

    assert_eq!(error.code(), "planner.no_compatible_plan");
}

#[test]
fn returns_stable_error_when_platform_is_incompatible() {
    let mut incompatible = candidate(
        "qwen3-asr-0.6b",
        "windows-runtime",
        BackendKind::Onnx,
        DeviceClass::Gpu,
        ModelRelation::Requested,
        1_000,
        0,
    );
    incompatible.os = OperatingSystem::Windows;

    let error = rank_candidates(
        &PlanRequest {
            model_id: "qwen3-asr-0.6b".into(),
            selection: ModelSelection::Exact,
        },
        &inventory(8_000),
        &[incompatible],
    )
    .expect_err("candidate targets another operating system");

    assert_eq!(error.code(), "planner.no_compatible_plan");
}

#[test]
fn allow_smaller_keeps_smaller_model_as_last_fallback() {
    let plan = rank_candidates(
        &PlanRequest {
            model_id: "qwen3-asr-1.7b".into(),
            selection: ModelSelection::AllowSmaller,
        },
        &inventory(8_000),
        &[
            candidate(
                "qwen3-asr-1.7b",
                "requested",
                BackendKind::Mlx,
                DeviceClass::Gpu,
                ModelRelation::Requested,
                5_000,
                100,
            ),
            candidate(
                "qwen3-asr-0.6b",
                "smaller",
                BackendKind::Cpu,
                DeviceClass::Cpu,
                ModelRelation::Smaller,
                1_000,
                0,
            ),
        ],
    )
    .expect("requested and smaller candidates fit");

    assert_eq!(
        plan.fallbacks.last().and_then(|entry| entry.reason),
        Some(FallbackReason::SmallerModelAllowed)
    );
}

#[test]
fn breaks_equal_preference_ranks_by_runtime_id() {
    let plan = rank_candidates(
        &PlanRequest {
            model_id: "qwen3-asr-0.6b".into(),
            selection: ModelSelection::Exact,
        },
        &inventory(8_000),
        &[
            candidate(
                "qwen3-asr-0.6b",
                "z-runtime",
                BackendKind::Mlx,
                DeviceClass::Gpu,
                ModelRelation::Requested,
                1_000,
                10,
            ),
            candidate(
                "qwen3-asr-0.6b",
                "a-runtime",
                BackendKind::Mlx,
                DeviceClass::Gpu,
                ModelRelation::Requested,
                1_000,
                10,
            ),
        ],
    )
    .expect("equal rank candidates fit");

    assert_eq!(plan.primary.runtime_id, "a-runtime");
}

#[test]
fn orders_equal_primary_keys_deterministically_across_input_permutations() {
    let request = PlanRequest {
        model_id: "qwen3-asr-1.7b".into(),
        selection: ModelSelection::AllowSmaller,
    };
    let candidates = vec![
        candidate(
            "alpha",
            "shared-runtime",
            BackendKind::Sherpa,
            DeviceClass::Npu,
            ModelRelation::Smaller,
            900,
            7,
        ),
        candidate(
            "bravo",
            "shared-runtime",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Smaller,
            100,
            7,
        ),
        candidate(
            "same-backend-tier",
            "shared-runtime",
            BackendKind::Mlx,
            DeviceClass::Gpu,
            ModelRelation::Smaller,
            800,
            7,
        ),
        candidate(
            "same-backend-tier",
            "shared-runtime",
            BackendKind::Cpu,
            DeviceClass::Npu,
            ModelRelation::Smaller,
            700,
            7,
        ),
        candidate(
            "same-device-tier",
            "shared-runtime",
            BackendKind::Cpu,
            DeviceClass::Gpu,
            ModelRelation::Smaller,
            600,
            7,
        ),
        candidate(
            "same-device-tier",
            "shared-runtime",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Smaller,
            500,
            7,
        ),
        candidate(
            "same-memory-tier",
            "shared-runtime",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Smaller,
            400,
            7,
        ),
        candidate(
            "same-memory-tier",
            "shared-runtime",
            BackendKind::Cpu,
            DeviceClass::Cpu,
            ModelRelation::Smaller,
            300,
            7,
        ),
    ];

    let forward = rank_candidates(&request, &inventory(8_000), &candidates)
        .expect("all smaller candidates fit");
    let reversed = rank_candidates(
        &request,
        &inventory(8_000),
        &candidates.iter().cloned().rev().collect::<Vec<_>>(),
    )
    .expect("all reversed smaller candidates fit");
    let permuted = rank_candidates(
        &request,
        &inventory(8_000),
        &[
            candidates[5].clone(),
            candidates[2].clone(),
            candidates[7].clone(),
            candidates[0].clone(),
            candidates[6].clone(),
            candidates[3].clone(),
            candidates[1].clone(),
            candidates[4].clone(),
        ],
    )
    .expect("all permuted smaller candidates fit");

    assert_eq!(forward, reversed);
    assert_eq!(forward, permuted);
    assert_eq!(
        forward
            .entries()
            .map(|entry| {
                (
                    entry.model_id.as_str(),
                    entry.backend,
                    entry.device,
                    entry.required_memory_bytes,
                )
            })
            .collect::<Vec<_>>(),
        [
            ("alpha", BackendKind::Sherpa, DeviceClass::Npu, 900),
            ("bravo", BackendKind::Cpu, DeviceClass::Cpu, 100),
            ("same-backend-tier", BackendKind::Cpu, DeviceClass::Npu, 700,),
            ("same-backend-tier", BackendKind::Mlx, DeviceClass::Gpu, 800,),
            ("same-device-tier", BackendKind::Cpu, DeviceClass::Cpu, 500,),
            ("same-device-tier", BackendKind::Cpu, DeviceClass::Gpu, 600,),
            ("same-memory-tier", BackendKind::Cpu, DeviceClass::Cpu, 300,),
            ("same-memory-tier", BackendKind::Cpu, DeviceClass::Cpu, 400,),
        ]
    );
}

fn inventory(usable_memory_bytes: u64) -> HardwareInventory {
    HardwareInventory {
        os: OperatingSystem::Macos,
        arch: Architecture::Aarch64,
        usable_memory_bytes,
    }
}
