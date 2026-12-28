use std::{
    fs::{self, File},
    path::Path,
};

use anyhow::Result;
use sqlx::SqlitePool;
use tempfile::{NamedTempFile, TempDir};

const PREFIX: &str = ".bluecrafting-import-";
const LENGTH: usize = 24;
const MARKER: &str = ".bluecrafting-import-v1";

pub(super) fn workspace(root: &Path) -> Result<TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(PREFIX).rand_bytes(LENGTH);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let dir = builder.tempdir_in(root)?;
    File::create_new(dir.path().join(MARKER))?.sync_all()?;
    Ok(dir)
}

// a second link in the workspace proves which file was published even after a crash
pub(super) fn remember(temp: &NamedTempFile, path: &Path) -> Result<()> {
    let dir = temp.path().parent().unwrap();
    fs::hard_link(temp.path(), dir.join(path.file_name().unwrap()))?;
    File::open(dir)?.sync_all()?;
    Ok(())
}

#[cfg(unix)]
fn matches_file(marker: &Path, target: &Path) -> Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let original = marker.symlink_metadata()?;
    let actual = match target.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    Ok(original.is_file()
        && actual.is_file()
        && original.dev() == actual.dev()
        && original.ino() == actual.ino())
}

// only called by the desktop server, after taking the exclusive library lock
pub(crate) async fn recover_imports(root: &Path, pool: &SqlitePool) -> Result<()> {
    for entry in root.read_dir()? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(suffix) = name.to_str().and_then(|s| s.strip_prefix(PREFIX)) else {
            continue;
        };
        if suffix.len() != LENGTH
            || !suffix.bytes().all(|b| b.is_ascii_alphanumeric())
            || !entry.file_type()?.is_dir()
        {
            continue;
        }
        let dir = entry.path();
        match dir.join(MARKER).symlink_metadata() {
            Ok(meta) if meta.is_file() && meta.len() == 0 => (),
            Ok(_) => continue,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        }
        #[cfg(unix)]
        for file in dir.read_dir()? {
            let file = file?;
            let name = file.file_name();
            let Some(revision) = name.to_str().and_then(|s| s.strip_suffix(".mcbp")) else {
                continue;
            };
            let target = super::format::path(&root.join("blueprints"), revision)?;
            if matches_file(&file.path(), &target)? {
                let in_use: bool =
                    sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM builds WHERE revision=?)")
                        .bind(revision)
                        .fetch_one(pool)
                        .await?;
                if !in_use {
                    fs::remove_file(target)?;
                }
            }
        }
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}
