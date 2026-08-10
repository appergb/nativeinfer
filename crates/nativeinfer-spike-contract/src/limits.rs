pub(crate) const JSON_SAFE_U64_MAX: u64 = 9_007_199_254_740_991;
pub(crate) const MAX_SAFE_TOKEN_BYTES: usize = 96;
pub(crate) const MAX_SAFE_REFERENCE_ID_BYTES: usize = 128;
pub(crate) const MAX_PORTABLE_PATH_SEGMENT_ID_BYTES: usize = 96;
pub(crate) const MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_BYTES: usize = 240;
pub(crate) const MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_SEGMENTS: usize = 16;
pub(crate) const MAX_LANGUAGE_TAG_BYTES: usize = 35;

#[allow(
    dead_code,
    reason = "shared by the Task 3 wire audit and Task 5 promotion"
)]
pub(crate) mod wire {
    pub(crate) const MAX_FIXTURE_DOCUMENT_RAW_BYTES: usize = 1_048_576;
    pub(crate) const MAX_POLICY_DOCUMENT_RAW_BYTES: usize = 1_048_576;
    pub(crate) const MAX_RUN_DOCUMENT_RAW_BYTES: usize = 8_388_608;
    pub(crate) const MAX_INDEX_DOCUMENT_RAW_BYTES: usize = 65_536;
    pub(crate) const MAX_WIRE_DEPTH: usize = 32;
    pub(crate) const MAX_WIRE_NODES: usize = 131_072;
    pub(crate) const MAX_WIRE_OBJECT_MEMBERS: usize = 256;
    pub(crate) const MAX_WIRE_ARRAY_ITEMS: usize = 4_096;
    pub(crate) const MAX_WIRE_ENCODED_STRING_BYTES: usize = 4_096;
    pub(crate) const MAX_WIRE_NUMBER_BYTES: usize = 32;

    pub(crate) const MIN_RUN_SUBJECTS: usize = 1;
    pub(crate) const MAX_RUN_SUBJECTS: usize = 64;
    pub(crate) const MIN_RUN_COMPONENT_ACQUISITIONS: usize = 1;
    pub(crate) const MAX_RUN_COMPONENT_ACQUISITIONS: usize = 256;
    pub(crate) const MIN_RUN_INVOCATIONS: usize = 1;
    pub(crate) const MAX_RUN_INVOCATIONS: usize = 4_096;
    pub(crate) const MIN_RUN_SCENARIOS: usize = 1;
    pub(crate) const MAX_RUN_SCENARIOS: usize = 4_096;
    pub(crate) const MIN_RUN_EVIDENCE_ARTIFACTS: usize = 0;
    pub(crate) const MAX_RUN_EVIDENCE_ARTIFACTS: usize = 4_096;
    pub(crate) const MIN_LANGUAGE_TAGS: usize = 1;
    pub(crate) const MAX_LANGUAGE_TAGS: usize = 64;
    pub(crate) const MIN_COMPONENT_ARTIFACTS: usize = 1;
    pub(crate) const MAX_COMPONENT_ARTIFACTS: usize = 256;
    pub(crate) const MIN_SOURCE_ARTIFACTS: usize = 1;
    pub(crate) const MAX_SOURCE_ARTIFACTS: usize = 256;
    pub(crate) const MIN_SELECTED_EXECUTION_ARTIFACTS: usize = 1;
    pub(crate) const MAX_SELECTED_EXECUTION_ARTIFACTS: usize = 256;
    pub(crate) const MIN_SUBJECT_SOURCES: usize = 1;
    pub(crate) const MAX_SUBJECT_SOURCES: usize = 64;
    pub(crate) const MIN_RECIPE_INPUT_DIGESTS: usize = 1;
    pub(crate) const MAX_RECIPE_INPUT_DIGESTS: usize = 256;
    pub(crate) const MIN_BUILD_RECIPE_OPTIONS: usize = 0;
    pub(crate) const MAX_BUILD_RECIPE_OPTIONS: usize = 128;
    pub(crate) const MIN_ACQUISITION_TOOLCHAINS: usize = 1;
    pub(crate) const MAX_ACQUISITION_TOOLCHAINS: usize = 64;
    pub(crate) const MIN_ENVIRONMENT_MEMORY_POOLS: usize = 1;
    pub(crate) const MAX_ENVIRONMENT_MEMORY_POOLS: usize = 64;
    pub(crate) const MIN_ACCELERATORS: usize = 0;
    pub(crate) const MAX_ACCELERATORS: usize = 32;
    pub(crate) const MIN_MEMORY_POOL_ACCELERATOR_IDS: usize = 0;
    pub(crate) const MAX_MEMORY_POOL_ACCELERATOR_IDS: usize = 32;
    pub(crate) const MIN_INVOCATION_OPTIONS: usize = 0;
    pub(crate) const MAX_INVOCATION_OPTIONS: usize = 64;
    pub(crate) const MIN_EXECUTION_LEGS: usize = 1;
    pub(crate) const MAX_EXECUTION_LEGS: usize = 2;
    pub(crate) const MIN_LIFECYCLE_ITERATION_SAMPLES: usize = 1;
    pub(crate) const MAX_LIFECYCLE_ITERATION_SAMPLES: usize = 4_096;
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum AllocationSite {
    Sha256Digest,
    ImmutableRevision,
    SafeToken,
    OpaqueId,
    SafeReferenceId,
    LanguageTag,
}

pub(crate) struct AllocationFailure;

pub(crate) fn copy_string(value: &str, site: AllocationSite) -> Result<String, AllocationFailure> {
    let exact_bytes = value.len();
    let mut output = String::new();
    if should_fail(site) {
        return Err(AllocationFailure);
    }
    output
        .try_reserve(exact_bytes)
        .map_err(|_| AllocationFailure)?;
    let capacity_after_reserve = output.capacity();
    output.push_str(value);
    record_write(
        site,
        exact_bytes,
        capacity_after_reserve,
        output.capacity(),
        output.len(),
    );
    Ok(output)
}

#[cfg(not(test))]
fn should_fail(_: AllocationSite) -> bool {
    false
}

#[cfg(test)]
fn should_fail(site: AllocationSite) -> bool {
    test_support::should_fail(site)
}

#[cfg(not(test))]
fn record_write(_: AllocationSite, _: usize, _: usize, _: usize, _: usize) {}

#[cfg(test)]
fn record_write(
    site: AllocationSite,
    requested: usize,
    capacity_after_reserve: usize,
    capacity_after_write: usize,
    written: usize,
) {
    test_support::record(ReservationObservation {
        site,
        requested,
        capacity_after_reserve,
        capacity_after_write,
        written,
    });
}

#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct ReservationObservation {
    pub(crate) site: AllocationSite,
    pub(crate) requested: usize,
    pub(crate) capacity_after_reserve: usize,
    pub(crate) capacity_after_write: usize,
    pub(crate) written: usize,
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::cell::RefCell;

    use super::{AllocationSite, ReservationObservation};

    #[derive(Default)]
    struct State {
        fail_next: Option<AllocationSite>,
        observations: Vec<ReservationObservation>,
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    pub(crate) struct FailureGuard {
        previous: Option<AllocationSite>,
    }

    impl Drop for FailureGuard {
        fn drop(&mut self) {
            STATE.with(|state| state.borrow_mut().fail_next = self.previous.take());
        }
    }

    pub(crate) fn fail_next(site: AllocationSite) -> FailureGuard {
        let previous = STATE.with(|state| state.borrow_mut().fail_next.replace(site));
        FailureGuard { previous }
    }

    pub(crate) fn should_fail(site: AllocationSite) -> bool {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.fail_next == Some(site) {
                state.fail_next = None;
                true
            } else {
                false
            }
        })
    }

    pub(crate) fn record(observation: ReservationObservation) {
        STATE.with(|state| state.borrow_mut().observations.push(observation));
    }

    pub(crate) fn clear_observations() {
        STATE.with(|state| state.borrow_mut().observations.clear());
    }

    pub(crate) fn take_observations() -> Vec<ReservationObservation> {
        STATE.with(|state| std::mem::take(&mut state.borrow_mut().observations))
    }
}
