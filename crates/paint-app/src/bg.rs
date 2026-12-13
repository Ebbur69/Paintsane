//! Background jobs. On desktop each runs on its own thread; in the browser (no threads) the job
//! runs at once, before `spawn` returns. Jobs here hand their result back over a channel or a
//! flag, so the program sees the same result, only without the frames drawn meanwhile.

#[cfg(not(target_arch = "wasm32"))]
pub use std::thread::{spawn, JoinHandle as Handle};

#[cfg(target_arch = "wasm32")]
pub struct Handle<T>(T);

#[cfg(target_arch = "wasm32")]
impl<T> Handle<T> {
    pub fn join(self) -> std::thread::Result<T> {
        Ok(self.0)
    }

    pub fn is_finished(&self) -> bool {
        true
    }
}

#[cfg(target_arch = "wasm32")]
pub fn spawn<F, T>(f: F) -> Handle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    Handle(f())
}
