//! Path validation and filesystem operations rooted at open directory handles.

use std::{
    ffi::{OsStr, OsString},
    io,
    path::{Component, Path, PathBuf},
};

use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
#[cfg(unix)]
use cap_std::fs::{DirBuilder, DirBuilderExt, OpenOptionsExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, File, OpenOptions},
};

use crate::{Error, Result};

/// Normalizes archive names using the same rules on every host.
pub(super) fn entry_path(path: &str) -> Result<String> {
    if path.len() > 4096 || path.starts_with('/') || path.contains('\\') {
        return Err(Error::InvalidPath);
    }
    let parts: Vec<_> = path
        .split('/')
        .filter(|part| !matches!(*part, "" | "."))
        .collect();
    if parts.len() > 128 || parts.iter().any(|part| !portable_component(part)) {
        return Err(Error::InvalidPath);
    }
    Ok(parts.join("/"))
}

fn portable_component(part: &str) -> bool {
    let stem = part
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
    !reserved
        && !part.ends_with(['.', ' '])
        && !part
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
}

/// Checks the literal and resolved names before anchoring operations at the parent.
pub(super) struct Location {
    pub(super) path: PathBuf,
    pub(super) parent: Dir,
    pub(super) name: OsString,
}

impl Location {
    pub(super) fn authorize(path: &Path, allowed: &dyn Fn(&Path) -> bool) -> Result<Self> {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(Error::InvalidPath);
        };
        if !path.is_absolute()
            || path.components().any(|part| matches!(part, Component::ParentDir))
            || cfg!(windows) && path.components().any(|part| {
                matches!(part, Component::Normal(name) if name.to_string_lossy().contains(':'))
            })
        {
            return Err(Error::InvalidPath);
        }
        check_scope(path, allowed)?;
        let canonical_parent = std::fs::canonicalize(parent)?;
        let target = canonical_parent.join(name);
        check_scope(&target, allowed)?;

        // Reopen the resolved parent without following links introduced since canonicalization.
        let root = canonical_parent
            .ancestors()
            .last()
            .ok_or(Error::InvalidPath)?;
        let mut dir = Dir::open_ambient_dir(root, ambient_authority())?;
        for component in canonical_parent
            .strip_prefix(root)
            .map_err(|_| Error::InvalidPath)?
            .components()
        {
            dir = dir.open_dir_nofollow(component.as_os_str())?;
        }
        Ok(Self {
            path: target,
            parent: dir,
            name: name.to_owned(),
        })
    }

    pub(super) fn read_file(&self) -> Result<File> {
        read_file(&self.parent, &self.name)
    }
}

pub(super) fn check_scope(path: &Path, allowed: &dyn Fn(&Path) -> bool) -> Result<()> {
    if allowed(path) {
        Ok(())
    } else {
        Err(Error::ScopeDenied)
    }
}

pub(super) fn read_file(dir: &Dir, name: &OsStr) -> Result<File> {
    if !dir.symlink_metadata(name)?.is_file() {
        return Err(Error::InvalidPath);
    }
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    // Opening a FIFO swapped in for a file must never block the worker.
    #[cfg(unix)]
    options.custom_flags(libc::O_NONBLOCK);
    let file = dir.open_with(name, &options)?;
    if !file.metadata()?.is_file() {
        return Err(Error::InvalidPath);
    }
    Ok(file)
}

pub(super) fn create_file(dir: &Dir, name: &OsStr) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create_new(true)
        .follow(FollowSymlinks::No);
    #[cfg(unix)]
    options.mode(0o600);
    dir.open_with(name, &options)
}

pub(super) fn create_dir(dir: &Dir, name: &OsStr) -> io::Result<()> {
    #[cfg(unix)]
    {
        let mut options = DirBuilder::new();
        options.mode(0o700);
        dir.create_dir_with(name, &options)
    }
    #[cfg(not(unix))]
    dir.create_dir(name)
}
