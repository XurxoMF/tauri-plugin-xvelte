//! Unix implementation for changing POSIX mode bits on an authorized object.
//! Opens the target through directory descriptors and keeps the handle until the change completes.

use std::{
    ffi::{CStr, CString},
    fs::{File, Permissions},
    os::{
        fd::{AsRawFd, FromRawFd, RawFd},
        unix::{
            ffi::OsStrExt,
            fs::{MetadataExt, PermissionsExt},
        },
    },
    path::{Component, Path},
};

use crate::{Error, Result};

// Use platform-specific open flags to obtain the descriptor used for permission changes.
#[cfg(any(target_os = "linux", target_os = "android"))]
const OPEN_ACCESS: libc::c_int = libc::O_PATH;
#[cfg(any(target_os = "macos", target_os = "ios"))]
const OPEN_ACCESS: libc::c_int = libc::O_EVTONLY;
#[cfg(not(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios"
)))]
const OPEN_ACCESS: libc::c_int = libc::O_RDONLY;

/// Replaces the mode of a regular file or directory through its open handle.
pub(super) fn set_mode(path: &Path, mode: u32) -> Result<()> {
    let file = open_target(path)?;
    let metadata = file.metadata()?;
    // Refuse special objects and files with another name that may fall outside the scope.
    if !(metadata.is_dir() || (metadata.is_file() && metadata.nlink() == 1)) {
        return Err(Error::InvalidPath);
    }

    let permissions = Permissions::from_mode(mode);
    #[cfg(any(target_os = "linux", target_os = "android"))]
    // O_PATH can open a file with mode 000. The procfs descriptor names the held object.
    std::fs::set_permissions(format!("/proc/self/fd/{}", file.as_raw_fd()), permissions)?;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    file.set_permissions(permissions)?;
    Ok(())
}

/// Opens the target under its canonical parent, rejecting symbolic links during the walk.
fn open_target(path: &Path) -> Result<File> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(Error::InvalidPath);
    };
    // Walk the canonical parent a component at a time without following replaced links.
    let mut directory = open_at(libc::AT_FDCWD, c"/", libc::O_DIRECTORY)?;
    for part in parent.components() {
        match part {
            Component::RootDir => {}
            Component::Normal(segment) => {
                let name = CString::new(segment.as_bytes()).map_err(|_| Error::InvalidPath)?;
                directory = open_at(directory.as_raw_fd(), &name, libc::O_DIRECTORY)?;
            }
            _ => return Err(Error::InvalidPath),
        }
    }
    let name = CString::new(name.as_bytes()).map_err(|_| Error::InvalidPath)?;
    open_at(directory.as_raw_fd(), &name, 0)
}

/// Opens one path component relative to a directory descriptor and owns the returned descriptor.
fn open_at(parent: RawFd, name: &CStr, flags: libc::c_int) -> Result<File> {
    // SAFETY: name is a NUL-terminated C string. No flags that create a file are set.
    let fd = unsafe {
        libc::openat(
            parent,
            name.as_ptr(),
            OPEN_ACCESS | libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK | flags,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    // SAFETY: openat returned a new descriptor and ownership transfers to File.
    Ok(unsafe { File::from_raw_fd(fd) })
}

// Unit tests use temporary filesystem objects to check mode changes and link rejection.
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn changes_modes_on_a_file_and_directory() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().canonicalize().unwrap().join("folder");
        fs::create_dir(&folder).unwrap();
        let target = folder.join("file");
        fs::write(&target, b"preserved").unwrap();

        set_mode(&target, 0o640).unwrap();
        set_mode(&folder, 0o750).unwrap();
        assert_eq!(fs::metadata(&target).unwrap().mode() & 0o777, 0o640);
        assert_eq!(fs::metadata(&folder).unwrap().mode() & 0o777, 0o750);
        assert_eq!(fs::read(&target).unwrap(), b"preserved");
    }

    #[test]
    fn refuses_symlinks_and_hard_links_without_changing_the_target() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().canonicalize().unwrap();
        let target = directory.join("target");
        let alias = directory.join("alias");
        fs::write(&target, b"").unwrap();
        set_mode(&target, 0o600).unwrap();

        symlink(&target, &alias).unwrap();
        assert!(set_mode(&alias, 0o644).is_err());
        fs::remove_file(&alias).unwrap();
        fs::hard_link(&target, &alias).unwrap();
        assert!(matches!(set_mode(&alias, 0o644), Err(Error::InvalidPath)));
        assert_eq!(fs::metadata(&target).unwrap().mode() & 0o777, 0o600);
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn can_restore_a_mode_zero_file() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().canonicalize().unwrap().join("file");
        fs::write(&path, b"").unwrap();
        set_mode(&path, 0).unwrap();
        set_mode(&path, 0o600).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600);
    }
}
