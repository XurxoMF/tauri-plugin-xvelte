//! Dispatches permission requests to the native backend and authorizes paths
//! before either platform implementation can touch the filesystem object.

use std::path::{Component, Path};

use crate::{Error, PermissionChange, Result, SetPermissionsRequest};

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

/// Validates the requested permission model and dispatches to the current platform.
/// The caller supplies the path policy, which is checked before invoking the backend.
pub(crate) fn apply(
    request: SetPermissionsRequest,
    is_allowed: impl Fn(&Path) -> bool,
) -> Result<()> {
    let path = &request.path;
    match request.permissions {
        #[cfg(unix)]
        PermissionChange::UnixMode { mode } => {
            if mode > 0o777 {
                return Err(Error::InvalidInput("Unix mode must be between 0 and 0o777"));
            }
            unix::set_mode(&authorize(path, is_allowed)?, mode)
        }
        #[cfg(windows)]
        PermissionChange::WindowsAcl { sid, rights } => {
            windows::set_acl(&authorize(path, is_allowed)?, &sid, &rights)
        }
        // Fail before resolving the path when this platform cannot apply that model.
        _ => Err(Error::UnsupportedPlatform),
    }
}

/// Returns the target with a canonical parent after checking both the requested
/// path and the resolved path against the caller’s scope.
fn authorize(path: &Path, is_allowed: impl Fn(&Path) -> bool) -> Result<std::path::PathBuf> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(Error::InvalidPath);
    };
    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(Error::InvalidPath);
    }
    // A colon in a Windows path component can select an alternate data stream.
    #[cfg(windows)]
    if path
        .components()
        .any(|part| matches!(part, Component::Normal(name) if name.to_string_lossy().contains(':')))
    {
        return Err(Error::InvalidPath);
    }
    if !is_allowed(path) {
        return Err(Error::ScopeDenied);
    }
    // Resolve parent aliases, but keep the final component so the handle open can reject links.
    let target = std::fs::canonicalize(parent)?.join(name);
    if !is_allowed(&target) {
        return Err(Error::ScopeDenied);
    }
    Ok(target)
}

// Unit tests cover path validation, scope checks and rejection of unsupported permission models.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_relative_and_parent_paths() {
        assert!(matches!(
            authorize(Path::new("relative"), |_| true),
            Err(Error::InvalidPath)
        ));
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("../outside");
        assert!(matches!(
            authorize(&path, |_| true),
            Err(Error::InvalidPath)
        ));
    }

    #[test]
    fn requires_both_path_checks_to_pass() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        assert!(matches!(
            authorize(&path, |_| false),
            Err(Error::ScopeDenied)
        ));
        let first = std::cell::Cell::new(true);
        assert!(matches!(
            authorize(&path, |_| first.replace(false)),
            Err(Error::ScopeDenied)
        ));
    }

    #[test]
    fn returns_a_structured_error_for_an_unavailable_permission_kind() {
        #[cfg(unix)]
        let permissions = PermissionChange::WindowsAcl {
            sid: "S-1-5-32-545".into(),
            rights: vec![],
        };
        #[cfg(windows)]
        let permissions = PermissionChange::UnixMode { mode: 0o600 };
        let request = SetPermissionsRequest {
            path: "not-used".into(),
            permissions,
        };
        let error = apply(request, |_| {
            panic!("unavailable operation must not access the path")
        })
        .unwrap_err();
        assert_eq!(
            serde_json::to_value(error).unwrap()["code"],
            "unsupported_platform"
        );
    }
}
