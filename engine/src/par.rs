//! Parallelism shim.
//!
//! On native targets this re-exports rayon. On `wasm32` (browser) there is no
//! thread pool, so the same call sites fall back to plain sequential
//! iterators. Results are identical; only the speed differs.

#[cfg(not(target_arch = "wasm32"))]
pub use rayon::{current_num_threads, prelude};

#[cfg(target_arch = "wasm32")]
pub fn current_num_threads() -> usize {
    1
}

#[cfg(target_arch = "wasm32")]
pub mod prelude {
    /// `into_par_iter()` -> ordinary `into_iter()`.
    pub trait IntoParallelIterator: IntoIterator + Sized {
        fn into_par_iter(self) -> Self::IntoIter {
            self.into_iter()
        }
    }
    impl<I: IntoIterator> IntoParallelIterator for I {}

    /// `par_iter()` -> `iter()`.
    pub trait ParallelSlice<T> {
        fn par_iter(&self) -> std::slice::Iter<'_, T>;
    }
    impl<T> ParallelSlice<T> for [T] {
        fn par_iter(&self) -> std::slice::Iter<'_, T> {
            self.iter()
        }
    }

    /// `par_chunks_mut(n)` -> `chunks_mut(n)`.
    pub trait ParallelSliceMut<T> {
        fn par_chunks_mut(&mut self, chunk_size: usize) -> std::slice::ChunksMut<'_, T>;
    }
    impl<T> ParallelSliceMut<T> for [T] {
        fn par_chunks_mut(&mut self, chunk_size: usize) -> std::slice::ChunksMut<'_, T> {
            self.chunks_mut(chunk_size)
        }
    }
}

/// Monotonic clock that does not panic on `wasm32-unknown-unknown`
/// (where `std::time::Instant::now()` is unsupported). On wasm the elapsed
/// time is always zero; the browser wrapper measures wall time itself.
#[cfg(not(target_arch = "wasm32"))]
pub use std::time::Instant;

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
pub struct Instant;

#[cfg(target_arch = "wasm32")]
impl Instant {
    pub fn now() -> Self {
        Instant
    }
    pub fn elapsed(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }
}
