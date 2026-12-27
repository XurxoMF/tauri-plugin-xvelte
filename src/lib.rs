//! Crate entry point for registering the plugin and its public request and error types.

use tauri::{
    Runtime,
    plugin::{Builder, TauriPlugin},
};

mod archives;
mod commands;
mod error;
mod models;
mod permissions;

// Expose the IPC contract to Rust consumers through the crate root.
pub use error::{Error, Result};
pub use models::{
    ArchiveEntry, ArchiveEntryKind, ArchiveFormat, ArchiveSource, CreateArchiveRequest,
    ExtractArchiveRequest, ListArchiveRequest, PermissionChange, SetPermissionsRequest,
    WindowsAccess,
};

/// Registers the Xvelte native commands with Tauri.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    // The builder name is the namespace used in plugin:xvelte|set_permissions.
    Builder::new("xvelte")
        .invoke_handler(tauri::generate_handler![
            commands::set_permissions,
            commands::list_archive,
            commands::create_archive,
            commands::extract_archive
        ])
        .build()
}
