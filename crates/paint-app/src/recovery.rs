//! Слот восстановления принадлежит холсту, включая время, когда его вкладка в фоне.
//! Первая копия по-прежнему recovery.sai2. Остальные лежат в recovery/N.sai2.
//! Блокировка не даёт двум запускам предложить или перезаписать один и тот же слот.

use paint_core::fs::{self, PathExt as _};
#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

pub struct Canvas {
    pub id: u64,
    pub slot: Option<Arc<Slot>>,
}

impl Default for Canvas {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            slot: None,
        }
    }
}

impl Canvas {
    // Только после сохранения, явного закрытия или штатного выхода.
    pub fn clear(&mut self) {
        if let Some(slot) = self.slot.take() {
            slot.discard();
        }
    }
}

pub struct Slot {
    pub file: PathBuf,
    pub original: String,
    /// Two programs open at once never take the same copy. The browser has no file locks
    /// (and one page owns its storage), so there is none there.
    #[cfg(not(target_arch = "wasm32"))]
    _lock: File,
    discarded: AtomicBool,
}

impl Slot {
    #[cfg(not(target_arch = "wasm32"))]
    fn claim(file: PathBuf) -> io::Result<Option<Self>> {
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(file.with_extension("lock"))?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(Self {
                file,
                original: String::new(),
                _lock: lock,
                discarded: AtomicBool::new(false),
            })),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(e),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn claim(file: PathBuf) -> io::Result<Option<Self>> {
        Ok(Some(Self { file, original: String::new(), discarded: AtomicBool::new(false) }))
    }

    fn reserve(dir: &Path, original: Option<&Path>) -> io::Result<Arc<Self>> {
        fs::create_dir_all(dir)?;
        for n in 0u64.. {
            let file = if n == 0 {
                dir.join("recovery.sai2")
            } else {
                let sub = dir.join("recovery");
                if n == 1 {
                    fs::create_dir_all(&sub)?;
                }
                sub.join(format!("{n}.sai2"))
            };
            if file.fs_exists() {
                continue;
            }
            let Some(mut slot) = Self::claim(file)? else {
                continue;
            };
            if slot.file.fs_exists() {
                continue;
            }
            slot.original = original
                .and_then(Path::to_str)
                .unwrap_or_default()
                .to_owned();
            paint_core::io::write_atomic(
                &slot.file.with_extension("txt"),
                slot.original.as_bytes(),
            )?;
            return Ok(Arc::new(slot));
        }
        unreachable!()
    }

    pub fn discard(self: Arc<Self>) {
        self.discarded.store(true, Ordering::Release);
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // Рабочий поток держит Arc до конца записи. Файл не появится заново
        // после закрытия вкладки, даже если запись ещё шла.
        if self.discarded.load(Ordering::Acquire) {
            let _ = fs::remove_file(&self.file);
            let _ = fs::remove_file(self.file.with_extension("txt"));
        }
    }
}

pub fn pending(dir: &Path) -> std::collections::VecDeque<Arc<Slot>> {
    let mut files = vec![dir.join("recovery.sai2")];
    if let Ok(entries) = fs::read_dir(dir.join("recovery")) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "sai2")
                && p.file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.parse::<u64>().is_ok())
            {
                files.push(p);
            }
        }
    }
    files.sort();
    files
        .into_iter()
        .filter(|path| path.fs_is_file())
        .filter_map(|path| {
            let mut slot = Slot::claim(path).ok()??;
            if !slot.file.fs_is_file() {
                return None;
            }
            slot.original = fs::read_to_string(slot.file.with_extension("txt")).unwrap_or_default();
            Some(Arc::new(slot))
        })
        .collect()
}

pub fn snapshot(
    dir: &Path,
    state: &mut Canvas,
    original: Option<&Path>,
    doc: &paint_core::Document,
) -> io::Result<(Arc<Slot>, paint_core::Document)> {
    if state.slot.is_none() {
        state.slot = Some(Slot::reserve(dir, original)?);
    }
    Ok((Arc::clone(state.slot.as_ref().unwrap()), doc.snapshot()))
}
