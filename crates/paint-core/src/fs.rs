//! Files that also work in the browser.
//!
//! On desktop this is `std::fs`. In WebAssembly there is no file system, so this module keeps
//! files in memory: a file the user picks in the browser is put here under its name and opened
//! by path as usual, and a file written under [`DOWNLOADS`] is handed to the page (which offers
//! it as a download) as soon as it is complete. Everything else written here (settings,
//! temporary files) lives until the page is closed.
//!
//! Only the parts of `std::fs` this workspace uses are provided.

#[cfg(not(target_arch = "wasm32"))]
pub use std::fs::*;

/// Does the path name an existing file or folder (`Path::exists` on desktop).
#[cfg(not(target_arch = "wasm32"))]
pub fn exists(path: impl AsRef<std::path::Path>) -> bool {
    path.as_ref().exists()
}

/// `exists`, `is_dir` and `is_file` that also see the browser's in-memory files (the
/// `Path` methods of the same names look at the real disk, which the browser has not).
pub trait PathExt {
    fn fs_exists(&self) -> bool;
    fn fs_is_dir(&self) -> bool;
    fn fs_is_file(&self) -> bool;
}

impl PathExt for std::path::Path {
    fn fs_exists(&self) -> bool {
        exists(self)
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn fs_is_dir(&self) -> bool {
        self.is_dir()
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn fs_is_file(&self) -> bool {
        self.is_file()
    }
    #[cfg(target_arch = "wasm32")]
    fn fs_is_dir(&self) -> bool {
        web::is_dir_path(self)
    }
    #[cfg(target_arch = "wasm32")]
    fn fs_is_file(&self) -> bool {
        web::is_file_path(self)
    }
}

/// Folder for temporary files (`std::env::temp_dir`; in the browser, `/tmp` in memory).
pub fn temp_dir() -> std::path::PathBuf {
    #[cfg(target_arch = "wasm32")]
    return std::path::PathBuf::from("/tmp");
    #[cfg(not(target_arch = "wasm32"))]
    return std::env::temp_dir();
}

/// Working folder (`std::env::current_dir`; in the browser, `/`).
pub fn current_dir() -> std::io::Result<std::path::PathBuf> {
    #[cfg(target_arch = "wasm32")]
    return Ok(std::path::PathBuf::from("/"));
    #[cfg(not(target_arch = "wasm32"))]
    return std::env::current_dir();
}

/// The program file (`std::env::current_exe`; there is none in the browser).
pub fn current_exe() -> std::io::Result<std::path::PathBuf> {
    #[cfg(target_arch = "wasm32")]
    return Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "no program file in the browser"));
    #[cfg(not(target_arch = "wasm32"))]
    return std::env::current_exe();
}

/// Process id (`std::process::id`; the browser page is always 1).
pub fn process_id() -> u32 {
    #[cfg(target_arch = "wasm32")]
    return 1;
    #[cfg(not(target_arch = "wasm32"))]
    return std::process::id();
}

/// Folder whose finished files the page offers as downloads.
pub const DOWNLOADS: &str = "/download";

/// Folder where files the user opened in the browser are put.
pub const UPLOADS: &str = "/upload";

#[cfg(target_arch = "wasm32")]
pub use web::*;

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
    use std::path::{Component, Path, PathBuf};

    thread_local! {
        static FILES: RefCell<BTreeMap<PathBuf, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        static ON_DOWNLOAD: RefCell<Option<Box<dyn Fn(&Path, &[u8])>>> = const { RefCell::new(None) };
        static PERSIST: RefCell<Option<(PathBuf, Box<dyn Fn(&Path, Option<&[u8]>)>)>> = const { RefCell::new(None) };
    }

    /// Files under `dir` are also handed to `hook` when written (`Some(bytes)`) or removed
    /// (`None`), so the page can keep them between visits (browser storage).
    pub fn set_persist_hook(dir: impl AsRef<Path>, hook: impl Fn(&Path, Option<&[u8]>) + 'static) {
        PERSIST.with(|h| *h.borrow_mut() = Some((norm(dir.as_ref()), Box::new(hook))));
    }

    fn persist(path: &Path, bytes: Option<&[u8]>) {
        PERSIST.with(|h| {
            if let Some((dir, hook)) = h.borrow().as_ref() {
                if path.starts_with(dir) {
                    hook(path, bytes);
                }
            }
        });
    }

    /// Persist the current content of `path` (after it was kept in the store).
    fn persist_current(path: &Path) {
        let bytes = FILES.with(|f| f.borrow().get(path).cloned());
        persist(path, bytes.as_deref());
    }

    /// Called with each finished file under [`super::DOWNLOADS`] (the page offers it as a download).
    pub fn set_download_hook(hook: impl Fn(&Path, &[u8]) + 'static) {
        ON_DOWNLOAD.with(|h| *h.borrow_mut() = Some(Box::new(hook)));
    }

    /// Put a file (one the user picked in the browser) at `path`.
    pub fn insert(path: impl AsRef<Path>, bytes: Vec<u8>) {
        FILES.with(|f| f.borrow_mut().insert(norm(path.as_ref()), bytes));
    }

    /// `/a/./b/../c` → `/a/c`; relative paths are taken from `/`.
    fn norm(p: &Path) -> PathBuf {
        let mut out = PathBuf::from("/");
        for c in p.components() {
            match c {
                Component::ParentDir => {
                    out.pop();
                }
                Component::Normal(s) => out.push(s),
                _ => {}
            }
        }
        out
    }

    fn not_found(p: &Path) -> io::Error {
        io::Error::new(io::ErrorKind::NotFound, format!("{}: no such file", p.display()))
    }

    /// Keep `bytes` at `path` and, if it is a finished download, hand it to the page.
    fn store(path: &Path, bytes: Vec<u8>) {
        let path = norm(path);
        FILES.with(|f| f.borrow_mut().insert(path.clone(), bytes));
        persist_current(&path);
        notify(&path);
    }

    fn notify(path: &Path) {
        let finished = path.starts_with(super::DOWNLOADS)
            && !path.extension().is_some_and(|e| matches!(e.to_str(), Some("tmp" | "part" | "partial")));
        if !finished {
            return;
        }
        FILES.with(|f| {
            let files = f.borrow();
            let Some(bytes) = files.get(path) else { return };
            ON_DOWNLOAD.with(|h| {
                if let Some(h) = h.borrow().as_ref() {
                    h(path, bytes);
                }
            });
        });
    }

    pub(super) fn is_dir_path(p: &Path) -> bool {
        let p = norm(p);
        p == Path::new("/") || FILES.with(|f| f.borrow().keys().any(|k| k != &p && k.starts_with(&p)))
    }

    pub(super) fn is_file_path(p: &Path) -> bool {
        FILES.with(|f| f.borrow().contains_key(&norm(p)))
    }

    pub fn exists(path: impl AsRef<Path>) -> bool {
        is_file_path(path.as_ref()) || is_dir_path(path.as_ref())
    }

    pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
        let p = path.as_ref();
        FILES.with(|f| f.borrow().get(&norm(p)).cloned()).ok_or_else(|| not_found(p))
    }

    pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
        String::from_utf8(read(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> io::Result<()> {
        store(path.as_ref(), bytes.as_ref().to_vec());
        Ok(())
    }

    pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<u64> {
        let b = read(from)?;
        let n = b.len() as u64;
        store(to.as_ref(), b);
        Ok(n)
    }

    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
        let from = norm(from.as_ref());
        let b = FILES.with(|f| f.borrow_mut().remove(&from)).ok_or_else(|| not_found(&from))?;
        persist(&from, None);
        store(to.as_ref(), b);
        Ok(())
    }

    pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
        let p = norm(path.as_ref());
        FILES.with(|f| f.borrow_mut().remove(&p)).ok_or_else(|| not_found(&p))?;
        persist(&p, None);
        Ok(())
    }

    pub fn remove_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
        let p = norm(path.as_ref());
        let gone: Vec<PathBuf> = FILES.with(|f| f.borrow().keys().filter(|k| k.starts_with(&p)).cloned().collect());
        FILES.with(|f| f.borrow_mut().retain(|k, _| !k.starts_with(&p)));
        for g in gone {
            persist(&g, None);
        }
        Ok(())
    }

    pub fn create_dir_all(_path: impl AsRef<Path>) -> io::Result<()> {
        Ok(())
    }

    pub fn create_dir(_path: impl AsRef<Path>) -> io::Result<()> {
        Ok(())
    }

    pub fn canonicalize(path: impl AsRef<Path>) -> io::Result<PathBuf> {
        let p = path.as_ref();
        if exists(p) { Ok(norm(p)) } else { Err(not_found(p)) }
    }

    pub fn set_permissions(_path: impl AsRef<Path>, _perm: Permissions) -> io::Result<()> {
        Ok(())
    }

    /// Permissions do not exist here.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Permissions;

    impl Permissions {
        pub fn readonly(&self) -> bool {
            false
        }
        pub fn set_readonly(&mut self, _readonly: bool) {}
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct FileType {
        dir: bool,
    }

    impl FileType {
        pub fn is_dir(&self) -> bool {
            self.dir
        }
        pub fn is_file(&self) -> bool {
            !self.dir
        }
        pub fn is_symlink(&self) -> bool {
            false
        }
    }

    #[derive(Clone, Debug)]
    pub struct Metadata {
        len: u64,
        dir: bool,
    }

    impl Metadata {
        pub fn len(&self) -> u64 {
            self.len
        }
        pub fn is_empty(&self) -> bool {
            self.len == 0
        }
        pub fn is_dir(&self) -> bool {
            self.dir
        }
        pub fn is_file(&self) -> bool {
            !self.dir
        }
        pub fn file_type(&self) -> FileType {
            FileType { dir: self.dir }
        }
        pub fn permissions(&self) -> Permissions {
            Permissions
        }
        /// Times are not kept in memory.
        pub fn modified(&self) -> io::Result<web_time::SystemTime> {
            Err(io::Error::new(io::ErrorKind::Unsupported, "no file times in the browser"))
        }
        pub fn created(&self) -> io::Result<web_time::SystemTime> {
            self.modified()
        }
        pub fn accessed(&self) -> io::Result<web_time::SystemTime> {
            self.modified()
        }
    }

    pub fn metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
        let p = path.as_ref();
        if let Some(len) = FILES.with(|f| f.borrow().get(&norm(p)).map(|b| b.len() as u64)) {
            Ok(Metadata { len, dir: false })
        } else if is_dir_path(p) {
            Ok(Metadata { len: 0, dir: true })
        } else {
            Err(not_found(p))
        }
    }

    pub fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
        metadata(path)
    }

    pub struct DirEntry {
        path: PathBuf,
        dir: bool,
    }

    impl DirEntry {
        pub fn path(&self) -> PathBuf {
            self.path.clone()
        }
        pub fn file_name(&self) -> std::ffi::OsString {
            self.path.file_name().map(|s| s.to_os_string()).unwrap_or_default()
        }
        pub fn metadata(&self) -> io::Result<Metadata> {
            metadata(&self.path)
        }
        pub fn file_type(&self) -> io::Result<FileType> {
            Ok(FileType { dir: self.dir })
        }
    }

    pub struct ReadDir(std::vec::IntoIter<DirEntry>);

    impl Iterator for ReadDir {
        type Item = io::Result<DirEntry>;
        fn next(&mut self) -> Option<Self::Item> {
            self.0.next().map(Ok)
        }
    }

    /// Direct children of `path` (files, and folders implied by deeper files).
    pub fn read_dir(path: impl AsRef<Path>) -> io::Result<ReadDir> {
        let base = norm(path.as_ref());
        if !is_dir_path(&base) {
            return Err(not_found(&base));
        }
        let mut seen = std::collections::BTreeMap::<PathBuf, bool>::new();
        FILES.with(|f| {
            for k in f.borrow().keys() {
                if let Ok(rest) = k.strip_prefix(&base) {
                    let mut parts = rest.components();
                    if let Some(first) = parts.next() {
                        let dir = parts.next().is_some();
                        let e = seen.entry(base.join(first)).or_insert(dir);
                        *e |= dir;
                    }
                }
            }
        });
        Ok(ReadDir(seen.into_iter().map(|(path, dir)| DirEntry { path, dir }).collect::<Vec<_>>().into_iter()))
    }

    /// A file held in memory; what is written is stored when it is flushed or dropped, and a
    /// download is offered once, when the file is dropped (closed).
    pub struct File {
        path: PathBuf,
        data: Cursor<Vec<u8>>,
        write: bool,
        /// written since last kept in the store
        dirty: bool,
        /// written at all (offer the download on close)
        changed: bool,
    }

    impl File {
        pub fn open(path: impl AsRef<Path>) -> io::Result<File> {
            OpenOptions::new().read(true).open(path)
        }
        pub fn create(path: impl AsRef<Path>) -> io::Result<File> {
            OpenOptions::new().write(true).create(true).truncate(true).open(path)
        }
        pub fn options() -> OpenOptions {
            OpenOptions::new()
        }
        pub fn metadata(&self) -> io::Result<Metadata> {
            Ok(Metadata { len: self.data.get_ref().len() as u64, dir: false })
        }
        pub fn set_len(&mut self, size: u64) -> io::Result<()> {
            self.data.get_mut().resize(size as usize, 0);
            self.dirty = true;
            self.changed = true;
            Ok(())
        }
        pub fn sync_all(&mut self) -> io::Result<()> {
            self.flush()
        }
        pub fn sync_data(&mut self) -> io::Result<()> {
            self.flush()
        }
    }

    impl Read for File {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.data.read(buf)
        }
    }

    impl Seek for File {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.data.seek(pos)
        }
    }

    impl Write for File {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if !self.write {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "file opened for reading"));
            }
            self.dirty = true;
            self.changed = true;
            self.data.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            if self.write && self.dirty {
                self.dirty = false;
                let bytes = self.data.get_ref().clone();
                FILES.with(|f| f.borrow_mut().insert(self.path.clone(), bytes));
                persist_current(&self.path);
            }
            Ok(())
        }
    }

    impl Drop for File {
        fn drop(&mut self) {
            if self.write && self.dirty {
                let bytes = std::mem::take(self.data.get_mut());
                FILES.with(|f| f.borrow_mut().insert(self.path.clone(), bytes));
                persist_current(&self.path);
            }
            if self.write && self.changed {
                notify(&self.path);
            }
        }
    }

    #[derive(Clone, Debug, Default)]
    pub struct OpenOptions {
        read: bool,
        write: bool,
        append: bool,
        truncate: bool,
        create: bool,
        create_new: bool,
    }

    impl OpenOptions {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn read(&mut self, v: bool) -> &mut Self {
            self.read = v;
            self
        }
        pub fn write(&mut self, v: bool) -> &mut Self {
            self.write = v;
            self
        }
        pub fn append(&mut self, v: bool) -> &mut Self {
            self.append = v;
            self
        }
        pub fn truncate(&mut self, v: bool) -> &mut Self {
            self.truncate = v;
            self
        }
        pub fn create(&mut self, v: bool) -> &mut Self {
            self.create = v;
            self
        }
        pub fn create_new(&mut self, v: bool) -> &mut Self {
            self.create_new = v;
            self
        }
        pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
            let p = norm(path.as_ref());
            let existing = FILES.with(|f| f.borrow().get(&p).cloned());
            let write = self.write || self.append;
            let bytes = match existing {
                Some(_) if self.create_new => return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{}: exists", p.display()))),
                Some(_) if self.truncate => Vec::new(),
                Some(b) => b,
                None if write && (self.create || self.create_new) => Vec::new(),
                None => return Err(not_found(&p)),
            };
            let mut data = Cursor::new(bytes);
            if self.append {
                data.seek(SeekFrom::End(0))?;
            }
            // a newly created (empty) file exists at once, as on disk
            let dirty = write && (self.truncate || !FILES.with(|f| f.borrow().contains_key(&p)));
            Ok(File { path: p, data, write, dirty, changed: false })
        }
    }
}
