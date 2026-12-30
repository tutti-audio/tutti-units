//! The atomics of a bank and of a param's cell, which loom's replace under
//! `--cfg tutti_param_loom`, a cfg of this crate's own: a dependent's `--cfg loom` changes nothing
//! here.

#[cfg(not(tutti_param_loom))]
pub(crate) use atomic_float::AtomicF64;
#[cfg(not(tutti_param_loom))]
pub(crate) use core::sync::atomic::{AtomicU8, AtomicU64};

#[cfg(tutti_param_loom)]
pub(crate) use loom::sync::atomic::{AtomicU8, AtomicU64};

#[cfg(all(feature = "notify", not(tutti_param_loom)))]
pub(crate) use core::sync::atomic::fence;
#[cfg(all(feature = "notify", tutti_param_loom))]
pub(crate) use loom::sync::atomic::fence;

/// `atomic_float`'s type over a loom atomic.
#[cfg(tutti_param_loom)]
#[derive(Debug)]
pub(crate) struct AtomicF64(AtomicU64);

#[cfg(tutti_param_loom)]
impl AtomicF64 {
    pub(crate) fn new(value: f64) -> Self {
        Self(AtomicU64::new(value.to_bits()))
    }

    pub(crate) fn load(&self, order: core::sync::atomic::Ordering) -> f64 {
        f64::from_bits(self.0.load(order))
    }

    pub(crate) fn store(&self, value: f64, order: core::sync::atomic::Ordering) {
        self.0.store(value.to_bits(), order);
    }

    pub(crate) fn compare_exchange(
        &self,
        current: f64,
        new: f64,
        success: core::sync::atomic::Ordering,
        failure: core::sync::atomic::Ordering,
    ) -> Result<f64, f64> {
        self.0
            .compare_exchange(current.to_bits(), new.to_bits(), success, failure)
            .map(f64::from_bits)
            .map_err(f64::from_bits)
    }
}
