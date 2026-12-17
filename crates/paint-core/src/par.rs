//! Scoped threads that also work in the browser.
//!
//! On desktop this is exactly `std::thread::scope`. In WebAssembly (`wasm32-unknown-unknown`)
//! threads cannot be spawned, so `spawn` runs the closure at once on the calling thread and
//! `join` hands back its result. Callers in this workspace only use scopes for data-parallel
//! work with no communication between the spawned closures, so running them one after another
//! gives the same result.

#[cfg(not(target_arch = "wasm32"))]
pub use std::thread::{scope, Scope, ScopedJoinHandle};

#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
pub use wasm::{scope, Scope, ScopedJoinHandle};

#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub use pool::{scope, Scope, ScopedJoinHandle};
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub use pool::{set_workers, worker_loop, workers};

/// Without a pool (the plain browser build): one worker, the calling thread.
#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
pub fn workers() -> usize {
    0
}

#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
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

/// The browser build with threads (shared memory): web workers, started by the app
/// (`web::start_workers`), each runs [`worker_loop`]. `spawn` puts the closure in a queue
/// the workers take from; the scope ends when all its closures have run, as in std.
///
/// The page's own thread may not block (a wait there is an error in the browser), so it only
/// spins on atomics while it waits, and holds no lock the workers use: the queue's lock is a
/// spin lock of its own. Workers sleep on `memory.atomic.wait32` when the queue is empty.
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
mod pool {
    use core::arch::wasm32::{memory_atomic_notify, memory_atomic_wait32};
    use std::cell::{Cell, UnsafeCell};
    use std::collections::VecDeque;
    use std::marker::PhantomData;
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};
    use std::sync::Arc;

    type Job = Box<dyn FnOnce() + Send + 'static>;

    struct Queue {
        lock: AtomicBool,
        jobs: UnsafeCell<VecDeque<Job>>,
    }

    // SAFETY: `jobs` is only touched with `lock` held
    unsafe impl Sync for Queue {}

    static QUEUE: Queue = Queue { lock: AtomicBool::new(false), jobs: UnsafeCell::new(VecDeque::new()) };
    /// Changes whenever a job is queued: the word sleeping workers wait on.
    static SEQ: AtomicI32 = AtomicI32::new(0);
    /// Workers ready to take jobs.
    static WORKERS: AtomicUsize = AtomicUsize::new(0);

    thread_local! {
        static IS_WORKER: Cell<bool> = const { Cell::new(false) };
    }

    fn with_queue<R>(f: impl FnOnce(&mut VecDeque<Job>) -> R) -> R {
        while QUEUE.lock.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            std::hint::spin_loop();
        }
        // SAFETY: the lock is held
        let r = f(unsafe { &mut *QUEUE.jobs.get() });
        QUEUE.lock.store(false, Ordering::Release);
        r
    }

    fn push(job: Job) {
        with_queue(|q| q.push_back(job));
        SEQ.fetch_add(1, Ordering::SeqCst);
        // SAFETY: SEQ is a live static i32
        unsafe {
            memory_atomic_notify(SEQ.as_ptr(), 1);
        }
    }

    fn pop() -> Option<Job> {
        with_queue(|q| q.pop_front())
    }

    /// How many workers are taking jobs (0: none started, `spawn` runs at once).
    pub fn workers() -> usize {
        WORKERS.load(Ordering::Acquire)
    }

    /// Called by the app when `n` workers have started.
    pub fn set_workers(n: usize) {
        WORKERS.store(n, Ordering::Release);
    }

    /// A worker's life: take jobs, sleep when there are none.
    pub fn worker_loop() -> ! {
        IS_WORKER.with(|w| w.set(true));
        loop {
            let seen = SEQ.load(Ordering::SeqCst);
            match pop() {
                Some(job) => job(),
                // SAFETY: SEQ is a live static i32; waiting is allowed in a worker
                None => unsafe {
                    memory_atomic_wait32(SEQ.as_ptr(), seen, -1);
                },
            }
        }
    }

    struct Slot<T> {
        done: AtomicBool,
        result: UnsafeCell<Option<T>>,
    }

    // SAFETY: `result` is written once by the job before `done` is set (Release) and read only
    // after `done` is seen (Acquire)
    unsafe impl<T: Send> Sync for Slot<T> {}

    /// Waits for `done`: a worker runs other jobs meanwhile (so nested scopes cannot starve),
    /// the page's thread spins.
    fn wait(done: impl Fn() -> bool) {
        let worker = IS_WORKER.with(|w| w.get());
        while !done() {
            if worker {
                if let Some(job) = pop() {
                    job();
                    continue;
                }
            }
            std::hint::spin_loop();
        }
    }

    pub struct Scope<'scope, 'env: 'scope> {
        pending: Arc<AtomicUsize>,
        _scope: PhantomData<&'scope mut &'scope ()>,
        _env: PhantomData<&'env mut &'env ()>,
    }

    pub struct ScopedJoinHandle<'scope, T> {
        slot: Option<Arc<Slot<T>>>,
        now: Option<T>,
        _scope: PhantomData<&'scope ()>,
    }

    impl<'scope, T> ScopedJoinHandle<'scope, T> {
        pub fn join(mut self) -> std::thread::Result<T> {
            if let Some(v) = self.now.take() {
                return Ok(v);
            }
            let slot = self.slot.take().expect("a handle has its result or its slot");
            wait(|| slot.done.load(Ordering::Acquire));
            // SAFETY: `done` was seen: the job wrote the result and never touches it again
            Ok(unsafe { (*slot.result.get()).take() }.expect("the job left its result"))
        }

        pub fn is_finished(&self) -> bool {
            self.slot.as_ref().is_none_or(|s| s.done.load(Ordering::Acquire))
        }
    }

    impl<'scope, 'env> Scope<'scope, 'env> {
        pub fn spawn<F, T>(&'scope self, f: F) -> ScopedJoinHandle<'scope, T>
        where
            F: FnOnce() -> T + Send + 'scope,
            T: Send + 'scope,
        {
            if workers() == 0 {
                return ScopedJoinHandle { slot: None, now: Some(f()), _scope: PhantomData };
            }
            let slot = Arc::new(Slot { done: AtomicBool::new(false), result: UnsafeCell::new(None) });
            let (s2, pending) = (slot.clone(), self.pending.clone());
            pending.fetch_add(1, Ordering::AcqRel);
            let job: Box<dyn FnOnce() + Send + 'scope> = Box::new(move || {
                let v = f();
                // SAFETY: only this job writes the result, before `done`
                unsafe {
                    *s2.result.get() = Some(v);
                }
                s2.done.store(true, Ordering::Release);
                pending.fetch_sub(1, Ordering::AcqRel);
            });
            // SAFETY: `scope` waits until every job it queued has run before it returns, so
            // nothing the job borrows ends before the job (panics abort in the browser build,
            // so no unwinding leaves the scope early)
            let job: Job = unsafe { std::mem::transmute::<Box<dyn FnOnce() + Send + 'scope>, Job>(job) };
            push(job);
            ScopedJoinHandle { slot: Some(slot), now: None, _scope: PhantomData }
        }
    }

    pub fn scope<'env, F, T>(f: F) -> T
    where
        F: for<'scope> FnOnce(&'scope Scope<'scope, 'env>) -> T,
    {
        let s = Scope { pending: Arc::new(AtomicUsize::new(0)), _scope: PhantomData, _env: PhantomData };
        let r = f(&s);
        wait(|| s.pending.load(Ordering::Acquire) == 0);
        r
    }
}
