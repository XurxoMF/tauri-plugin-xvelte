use std::{fs::OpenOptions, io::ErrorKind, path::PathBuf};
use tauri::{AppHandle, Manager};

#[tauri::command]
fn prepare_permissions_example(app: AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = directory.join("permissions-example.txt");
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.to_string()),
    }
    Ok(path)
}

/// Supplies fresh cache paths so each demo can run without overwriting an earlier result.
#[tauri::command]
fn prepare_archive_example(app: AppHandle) -> Result<[PathBuf; 3], String> {
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&cache).map_err(|error| error.to_string())?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let directory = cache.join(format!("archive-example-{timestamp}"));
    std::fs::create_dir(&directory).map_err(|error| error.to_string())?;
    let source = directory.join("source.txt");
    std::fs::write(&source, "Tauri archive example\n").map_err(|error| error.to_string())?;
    Ok([
        source,
        directory.join("backup.custom"),
        directory.join("extracted"),
    ])
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_xvelte::init())
        .invoke_handler(tauri::generate_handler![
            prepare_permissions_example,
            prepare_archive_example
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Xvelte plugin example");
}
