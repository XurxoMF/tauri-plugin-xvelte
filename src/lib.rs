use tauri::{
    Manager, Runtime,
    plugin::{Builder, TauriPlugin},
};

pub use models::*;

mod api;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

pub use api::Xvelte;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the xvelte APIs.
pub trait XvelteExt<R: Runtime> {
    fn xvelte(&self) -> &Xvelte<R>;
}

impl<R: Runtime, T: Manager<R>> crate::XvelteExt<R> for T {
    fn xvelte(&self) -> &Xvelte<R> {
        self.state::<Xvelte<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("xvelte")
        .invoke_handler(tauri::generate_handler![commands::ping])
        .setup(|app, api| {
            let xvelte = api::init(app, api)?;
            app.manage(xvelte);
            Ok(())
        })
        .build()
}
