//! Tauri IPC boundary. Builds a filesystem scope for the calling window and
//! delegates the authorized request to the permissions module.

use glob::{MatchOptions, Pattern};
use std::path::Path;

use tauri::{
    AppHandle, Runtime, command, ipc::CommandScope, scope::fs::Scope, utils::config::FsScope,
};

use crate::{Error, Result, SetPermissionsRequest, models::PermissionPathScope, permissions};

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
