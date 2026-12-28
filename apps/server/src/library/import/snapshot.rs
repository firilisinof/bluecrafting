use std::{
    fs::{File, Metadata},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use anyhow::{Context, Result, ensure};
use tempfile::{NamedTempFile, TempDir};

use super::{IN_USE, check};

fn regular(path: &Path) -> Result<Option<Metadata>> {
    match path.symlink_metadata() {
        Ok(meta) => {
            ensure!(meta.is_file(), "Expected an ordinary file");
            Ok(Some(meta))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub(super) fn folder(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(meta) => {
            ensure!(meta.is_dir(), "Expected a folder");
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn open(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    options.open(path)
}

pub(super) fn transfer(
    mut file: impl Read,
    mut target: impl Write,
    len: u64,
    cancel: &AtomicBool,
) -> Result<()> {
    let mut buffer = vec![0; 128 * 1024];
    let mut left = len;
    loop {
        check(cancel)?;
        let n = file.read(&mut buffer)?;
        if n == 0 {
            ensure!(left == 0, IN_USE);
            return Ok(());
        }
        left = left.checked_sub(n as u64).context(IN_USE)?;
        target.write_all(&buffer[..n])?;
    }
}

pub(super) fn stage(
    source: &Path,
    temp: &Path,
    limit: u64,
    cancel: &AtomicBool,
) -> Result<Option<NamedTempFile>> {
    let Some(meta) = regular(source)? else {
        return Ok(None);
    };
    ensure!(meta.len() <= limit, "File exceeds the format limit");
    let mut output = NamedTempFile::new_in(temp)?;
    transfer(open(source)?, &mut output, meta.len(), cancel)?;
    output.as_file().sync_all()?;
    Ok(Some(output))
}

// the 1.0 server holds SQLite byte range locks, but predates the app lock
#[cfg(unix)]
fn idle(database: &File) -> Result<()> {
    use std::os::fd::AsRawFd;
    // a zero length asks about the whole file, including the SQLite lock bytes past eof
    // safety: flock has only integer fields. F_GETLK fills the record without taking a lock
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_type = libc::F_WRLCK as _;
    lock.l_whence = libc::SEEK_SET as _;
    // safety: the file and writable record live for the duration of this synchronous call
    if unsafe { libc::fcntl(database.as_raw_fd(), libc::F_GETLK, &mut lock) } == -1 {
        return Err(io::Error::last_os_error().into());
    }
    let unlocked: libc::c_short = libc::F_UNLCK as _;
    ensure!(lock.l_type == unlocked, IN_USE);
    Ok(())
}

pub(super) struct Snapshot {
    pub temp: TempDir,
    root: PathBuf,
    database: File,
    stamps: Vec<Option<(u64, std::time::SystemTime)>>,
    _guard: Option<File>,
}

impl Snapshot {
    fn stamps(root: &Path) -> Result<Vec<Option<(u64, std::time::SystemTime)>>> {
        [
            "library.sqlite",
            "library.sqlite-wal",
            "library.sqlite-journal",
        ]
        .map(|name| {
            regular(&root.join(name))?
                .map(|meta| Ok((meta.len(), meta.modified()?)))
                .transpose()
        })
        .into_iter()
        .collect()
    }

    pub fn copy(root: &Path, destination: &Path, cancel: &AtomicBool) -> Result<Self> {
        ensure!(
            folder(root)? && root.canonicalize()? != destination.canonicalize()?,
            "Choose another library"
        );
        let lock = root.join(crate::LOCK);
        let guard = if regular(&lock)?.is_some() {
            let file = open(&lock)?;
            file.try_lock_shared().context(IN_USE)?;
            Some(file)
        } else {
            None
        };
        let db = root.join("library.sqlite");
        let stamps = Self::stamps(root)?;
        ensure!(
            stamps[0].is_some_and(|(len, _)| len > 0),
            "Missing library.sqlite"
        );
        ensure!(stamps[2].is_none_or(|(len, _)| len == 0), IN_USE);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let source = db.metadata()?;
            let active = destination.join("library.sqlite").metadata()?;
            ensure!(
                (source.dev(), source.ino()) != (active.dev(), active.ino()),
                "Choose another library"
            );
        }
        let database = open(&db)?;
        #[cfg(unix)]
        idle(&database)?;
        let temp = super::recovery::workspace(destination)?;
        // SQLite can recover committed frames and create shared memory in our private copy
        for name in ["library.sqlite", "library.sqlite-wal"] {
            if let Some(copy) = stage(&root.join(name), temp.path(), u64::MAX, cancel)? {
                copy.persist_noclobber(temp.path().join(name))?;
            }
        }
        let snapshot = Self {
            temp,
            database,
            root: root.to_path_buf(),
            stamps,
            _guard: guard,
        };
        snapshot.verify()?;
        Ok(snapshot)
    }

    pub fn verify(&self) -> Result<()> {
        #[cfg(unix)]
        idle(&self.database)?;
        ensure!(self.stamps == Self::stamps(&self.root)?, IN_USE);
        Ok(())
    }
}
