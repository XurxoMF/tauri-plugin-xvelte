use tauri::{
    Runtime,
    plugin::{Builder, TauriPlugin},
};

mod commands;
mod error;
mod models;
mod permissions;

pub use error::{Error, Result};
pub use models::{PermissionChange, SetPermissionsRequest, WindowsAccess};

/// Registers the Xvelte native commands with Tauri.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("xvelte")
        .invoke_handler(tauri::generate_handler![commands::set_permissions])
        .build()
}
