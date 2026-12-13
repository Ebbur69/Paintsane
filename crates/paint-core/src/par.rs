//! Scoped threads that also work in the browser.
//!
//! On desktop this is exactly `std::thread::scope`. In WebAssembly (`wasm32-unknown-unknown`)
//! threads cannot be spawned, so `spawn` runs the closure at once on the calling thread and
//! `join` hands back its result. Callers in this workspace only use scopes for data-parallel
//! work with no communication between the spawned closures, so running them one after another
//! gives the same result.

#[cfg(not(target_arch = "wasm32"))]
pub use std::thread::{scope, Scope, ScopedJoinHandle};

#[cfg(target_arch = "wasm32")]
pub use wasm::{scope, Scope, ScopedJoinHandle};

#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::marker::PhantomData;

    /// Same shape as `std::thread::Scope`.
    pub struct Scope<'scope, 'env: 'scope> {
        _scope: PhantomData<&'scope mut &'scope ()>,
        _env: PhantomData<&'env mut &'env ()>,
    }

    /// Same shape as `std::thread::ScopedJoinHandle`; the result is already computed.
    pub struct ScopedJoinHandle<'scope, T> {
        result: T,
        _scope: PhantomData<&'scope ()>,
    }

    impl<'scope, T> ScopedJoinHandle<'scope, T> {
        pub fn join(self) -> std::thread::Result<T> {
            Ok(self.result)
        }

        pub fn is_finished(&self) -> bool {
            true
        }
    }

    impl<'scope, 'env> Scope<'scope, 'env> {
        pub fn spawn<F, T>(&'scope self, f: F) -> ScopedJoinHandle<'scope, T>
        where
            F: FnOnce() -> T + Send + 'scope,
            T: Send + 'scope,
        {
            ScopedJoinHandle { result: f(), _scope: PhantomData }
        }
    }

    pub fn scope<'env, F, T>(f: F) -> T
    where
        F: for<'scope> FnOnce(&'scope Scope<'scope, 'env>) -> T,
    {
        let s = Scope { _scope: PhantomData, _env: PhantomData };
        f(&s)
    }
}
