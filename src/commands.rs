//! Tauri IPC boundary. Builds a filesystem scope for the calling window and
//! delegates the authorized request to the permissions module.

use glob::{MatchOptions, Pattern};
use std::path::Path;

use tauri::{
    AppHandle, Runtime, command, ipc::CommandScope, scope::fs::Scope, utils::config::FsScope,
};

use crate::{
    ArchiveEntry, CreateArchiveRequest, Error, ExtractArchiveRequest, ListArchiveRequest, Result,
    SetPermissionsRequest, archives,
    models::{ArchiveAccess, ArchivePathScope, PermissionPathScope},
    permissions,
};

/// Applies a permission change using the path scope granted to this invocation.
#[command]
pub(crate) async fn set_permissions<R: Runtime>(
    app: AppHandle<R>,
    scope: CommandScope<PermissionPathScope>,
    payload: SetPermissionsRequest,
) -> Result<()> {
    // Scope construction and permission changes can block on filesystem operations.
    tauri::async_runtime::spawn_blocking(move || {
        // Tauri expands path variables in the command’s allow and deny patterns.
        let scope = Scope::new(
            &app,
            &FsScope::Scope {
                allow: scope
                    .allows()
                    .iter()
                    .map(|entry| entry.path.clone())
                    .collect(),
                deny: scope
                    .denies()
                    .iter()
                    .map(|entry| entry.path.clone())
                    .collect(),
                require_literal_leading_dot: None,
            },
        )
        .map_err(Error::InvalidScope)?;
        // Check explicit denials before accepting a path from Tauri’s scope.
        let denied = scope.forbidden_patterns();
        permissions::apply(payload, |path| {
            !denied.iter().any(|pattern| denies_path(pattern, path)) && scope.is_allowed(path)
        })
    })
    .await
    .map_err(Error::Worker)?
}

/// Lists archive metadata within the caller's read scope.
#[command]
pub(crate) async fn list_archive<R: Runtime>(
    app: AppHandle<R>,
    scope: CommandScope<ArchivePathScope>,
    payload: ListArchiveRequest,
) -> Result<Vec<ArchiveEntry>> {
    tauri::async_runtime::spawn_blocking(move || {
        let read = archive_scope(&app, &scope, ArchiveAccess::Read)?;
        archives::list(payload, |path| allowed(&read, path))
    })
    .await
    .map_err(Error::ArchiveWorker)?
}

/// Creates an archive using distinct source and output scopes.
#[command]
pub(crate) async fn create_archive<R: Runtime>(
    app: AppHandle<R>,
    scope: CommandScope<ArchivePathScope>,
    payload: CreateArchiveRequest,
) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let read = archive_scope(&app, &scope, ArchiveAccess::Read)?;
        let write = archive_scope(&app, &scope, ArchiveAccess::Write)?;
        archives::create(
            payload,
            |path| allowed(&read, path),
            |path| allowed(&write, path),
        )
    })
    .await
    .map_err(Error::ArchiveWorker)?
}

/// Extracts archive entries using distinct archive and destination scopes.
#[command]
pub(crate) async fn extract_archive<R: Runtime>(
    app: AppHandle<R>,
    scope: CommandScope<ArchivePathScope>,
    payload: ExtractArchiveRequest,
) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let read = archive_scope(&app, &scope, ArchiveAccess::Read)?;
        let write = archive_scope(&app, &scope, ArchiveAccess::Write)?;
        archives::extract(
            payload,
            |path| allowed(&read, path),
            |path| allowed(&write, path),
        )
    })
    .await
    .map_err(Error::ArchiveWorker)?
}

fn archive_scope<R: Runtime>(
    app: &AppHandle<R>,
    scope: &CommandScope<ArchivePathScope>,
    access: ArchiveAccess,
) -> Result<Scope> {
    Scope::new(
        app,
        &FsScope::Scope {
            allow: scope
                .allows()
                .iter()
                .filter(|entry| entry.access == Some(access))
                .map(|entry| entry.path.clone())
                .collect(),
            deny: scope
                .denies()
                .iter()
                .filter(|entry| entry.access.is_none() || entry.access == Some(access))
                .map(|entry| entry.path.clone())
                .collect(),
            require_literal_leading_dot: Some(false),
        },
    )
    .map_err(Error::InvalidScope)
}

fn allowed(scope: &Scope, path: &Path) -> bool {
    !scope
        .forbidden_patterns()
        .iter()
        .any(|pattern| denies_path(pattern, path))
        && scope.is_allowed(path)
}

/// Matches deny patterns against hidden entries and handles case-insensitive paths.
fn denies_path(pattern: &Pattern, path: &Path) -> bool {
    pattern.matches_path_with(
        path,
        MatchOptions {
            // A deny rule also covers aliases of a dotfile or of a case-insensitive path.
            require_literal_leading_dot: false,
            require_literal_separator: true,
            case_sensitive: !cfg!(any(windows, target_vendor = "apple")),
        },
    )
}

// Unit tests exercise deny matching independently of Tauri startup and IPC.
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn deny_patterns_cover_hidden_children_without_matching_adjacent_directories() {
        let pattern = Pattern::new(&PathBuf::from("cache/private/**").to_string_lossy()).unwrap();
        assert!(denies_path(&pattern, Path::new("cache/private/.hidden")));
        assert!(!denies_path(&pattern, Path::new("cache/public/file")));
    }
}
