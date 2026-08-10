pub(crate) const JSON_SAFE_U64_MAX: u64 = 9_007_199_254_740_991;
pub(crate) const MAX_SAFE_TOKEN_BYTES: usize = 96;
pub(crate) const MAX_SAFE_REFERENCE_ID_BYTES: usize = 128;
pub(crate) const MAX_PORTABLE_PATH_SEGMENT_ID_BYTES: usize = 96;
pub(crate) const MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_BYTES: usize = 240;
pub(crate) const MAX_EVIDENCE_ARTIFACT_STORAGE_KEY_SEGMENTS: usize = 16;
pub(crate) const MAX_LANGUAGE_TAG_BYTES: usize = 35;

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
