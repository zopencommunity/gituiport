use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn unique_name(prefix: &str, suffix: &str, rand_bytes: usize) -> String {
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut name = format!("{}{}_{}{}", prefix, std::process::id(), t, n);
    // mimic the real crate's random component length
    for i in 0..rand_bytes {
        name.push((b'a' + (i % 26) as u8) as char);
    }
    name.push_str(suffix);
    name
}

pub struct NamedTempFile {
    path: PathBuf,
    file: Option<std::fs::File>,
}

impl NamedTempFile {
    pub fn new() -> std::io::Result<Self> {
        Self::new_in(&std::env::temp_dir())
    }

    pub fn new_in(dir: &Path) -> std::io::Result<Self> {
        let p = dir.join(unique_name(".tmp", "", 0));
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&p)?;
        Ok(NamedTempFile { path: p, file: Some(f) })
    }

    pub fn path(&self) -> &Path { &self.path }
    pub fn as_file(&self) -> &std::fs::File { self.file.as_ref().expect("file taken") }
    pub fn as_file_mut(&mut self) -> &mut std::fs::File { self.file.as_mut().expect("file taken") }

    fn take_parts(&mut self) -> (Option<std::fs::File>, PathBuf) {
        (self.file.take(), std::mem::replace(&mut self.path, PathBuf::new()))
    }

    pub fn into_file(mut self) -> std::fs::File {
        let (file, _path) = self.take_parts();
        file.expect("file taken")
    }

    pub fn into_temp_path(mut self) -> TempPath {
        let (file, path) = self.take_parts();
        drop(file); // close the file, keep the path for later deletion
        TempPath { path }
    }

    pub fn into_parts(mut self) -> (std::fs::File, TempPath) {
        let (file, path) = self.take_parts();
        (file.expect("file taken"), TempPath { path })
    }

    pub fn from_parts(file: std::fs::File, mut path: TempPath) -> Self {
        NamedTempFile { path: std::mem::replace(&mut path.path, PathBuf::new()), file: Some(file) }
    }

    pub fn persist(mut self, path: impl AsRef<Path>) -> Result<std::fs::File, PersistError> {
        let (file, tmp) = self.take_parts();
        match std::fs::rename(&tmp, path.as_ref()) {
            Ok(()) => Ok(file.expect("file taken")),
            Err(error) => {
                let mut ntf = NamedTempFile { path: tmp, file: None };
                ntf.file = None;
                Err(PersistError { error, file: ntf })
            }
        }
    }

    pub fn persist_noclobber(mut self, path: impl AsRef<Path>) -> Result<std::fs::File, PersistError> {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(path.as_ref()) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let tmp = std::mem::replace(&mut self.path, PathBuf::new());
                return Err(PersistError { error: e, file: NamedTempFile { path: tmp, file: None } })
            }
            Err(_) => {}
        }
        self.persist(path)
    }

    pub fn keep(mut self) -> Result<(std::fs::File, PathBuf), PersistError> {
        let (file, tmp) = self.take_parts();
        let file = file.expect("file taken");
        Ok((file, tmp))
    }
}

impl std::io::Read for NamedTempFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> { self.as_file_mut().read(buf) }
}

impl std::io::Seek for NamedTempFile {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> { self.as_file_mut().seek(pos) }
}

impl Write for NamedTempFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { self.as_file_mut().write(buf) }
    fn flush(&mut self) -> std::io::Result<()> { self.as_file_mut().flush() }
}

impl Drop for NamedTempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

pub struct TempPath {
    path: PathBuf,
}

// TempPath deliberately keeps its single PathBuf field; move-heavy
// methods use std::mem::replace to satisfy the Drop check.

impl TempPath {
    pub fn close(self) -> std::io::Result<()> {
        let _ = std::fs::remove_file(&self.path);
        Ok(())
    }

    pub fn persist(mut self, path: impl AsRef<Path>) -> Result<PathBuf, PathPersistError> {
        let tmp = std::mem::replace(&mut self.path, PathBuf::new());
        match std::fs::rename(&tmp, path.as_ref()) {
            Ok(()) => Ok(path.as_ref().to_path_buf()),
            Err(error) => Err(PathPersistError { error, path: TempPath { path: tmp } }),
        }
    }

    pub fn keep(mut self) -> Result<PathBuf, PathPersistError> {
        Ok(std::mem::replace(&mut self.path, PathBuf::new()))
    }

    pub fn to_path_buf(&self) -> PathBuf { self.path.clone() }
    pub fn as_os_str(&self) -> &OsStr { self.path.as_os_str() }
    pub fn from_path(path: impl Into<PathBuf>) -> Self { TempPath { path: path.into() } }
}

impl std::ops::Deref for TempPath {
    type Target = Path;
    fn deref(&self) -> &Path { &self.path }
}

impl AsRef<Path> for TempPath {
    fn as_ref(&self) -> &Path { &self.path }
}

impl AsRef<OsStr> for TempPath {
    fn as_ref(&self) -> &OsStr { self.path.as_os_str() }
}

impl std::fmt::Debug for TempPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TempPath").field("path", &self.path).finish()
    }
}

impl Drop for TempPath {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

pub struct PersistError {
    pub error: std::io::Error,
    pub file: NamedTempFile,
}

impl From<PersistError> for std::io::Error {
    fn from(e: PersistError) -> std::io::Error { e.error }
}

impl std::fmt::Display for PersistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to persist temporary file: {}", self.error)
    }
}

impl std::error::Error for PersistError {}

pub struct PathPersistError {
    pub error: std::io::Error,
    pub path: TempPath,
}

impl From<PathPersistError> for std::io::Error {
    fn from(e: PathPersistError) -> std::io::Error { e.error }
}

impl std::fmt::Display for PathPersistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to persist temporary file path: {}", self.error)
    }
}

impl std::error::Error for PathPersistError {}

impl std::fmt::Debug for PathPersistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PathPersistError").field("error", &self.error).finish()
    }
}

impl std::fmt::Debug for PersistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersistError").field("error", &self.error).finish()
    }
}

#[derive(Debug, Default, Clone)]
pub struct Builder<'a> {
    prefix: Option<&'a OsStr>,
    suffix: Option<&'a OsStr>,
    rand_bytes: usize,
    permissions: Option<std::fs::Permissions>,
}

impl<'a> Builder<'a> {
    pub fn new() -> Self {
        Builder { prefix: None, suffix: None, rand_bytes: 6, permissions: None }
    }

    pub fn prefix<P: AsRef<OsStr> + ?Sized>(&mut self, prefix: &'a P) -> &mut Self {
        self.prefix = Some(prefix.as_ref());
        self
    }

    pub fn suffix<P: AsRef<OsStr> + ?Sized>(&mut self, suffix: &'a P) -> &mut Self {
        self.suffix = Some(suffix.as_ref());
        self
    }

    pub fn rand_bytes(&mut self, rand: usize) -> &mut Self {
        self.rand_bytes = rand;
        self
    }

    pub fn permissions(&mut self, permissions: std::fs::Permissions) -> &mut Self {
        self.permissions = Some(permissions);
        self
    }

    pub fn tempfile(&self) -> std::io::Result<NamedTempFile> {
        self.tempfile_in(&std::env::temp_dir())
    }

    pub fn tempfile_in(&self, dir: &Path) -> std::io::Result<NamedTempFile> {
        let prefix = self.prefix.map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| ".tmp".into());
        let suffix = self.suffix.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let p = dir.join(unique_name(&prefix, &suffix, self.rand_bytes));
        let mut opts = std::fs::OpenOptions::new();
        opts.read(true).write(true).create_new(true);
        let f = opts.open(&p)?;
        if let Some(perm) = &self.permissions {
            let _ = std::fs::set_permissions(&p, perm.clone());
        }
        Ok(NamedTempFile { path: p, file: Some(f) })
    }

    pub fn tempdir(&self) -> std::io::Result<TempDir> {
        self.tempdir_in(&std::env::temp_dir())
    }

    pub fn tempdir_in(&self, dir: &Path) -> std::io::Result<TempDir> {
        let prefix = self.prefix.map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| ".tmp".into());
        let suffix = self.suffix.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let p = dir.join(unique_name(&prefix, &suffix, self.rand_bytes));
        std::fs::create_dir_all(&p)?;
        Ok(TempDir { path: p })
    }
}

#[derive(Debug)]
pub struct TempDir { path: PathBuf }

#[derive(Debug)]
pub struct TempDir2;

impl TempDir {
    pub fn path(&self) -> &Path { &self.path }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub fn tempdir() -> std::io::Result<TempDir> {
    let p = std::env::temp_dir().join(unique_name("tmpdir_", "", 0));
    std::fs::create_dir_all(&p)?;
    Ok(TempDir { path: p })
}

pub fn tempfile() -> std::io::Result<NamedTempFile> { NamedTempFile::new() }

pub fn tempfile_in(dir: &Path) -> std::io::Result<NamedTempFile> { NamedTempFile::new_in(dir) }

