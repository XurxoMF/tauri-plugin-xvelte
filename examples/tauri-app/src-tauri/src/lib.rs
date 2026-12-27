pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_xvelte::init())
        .run(tauri::generate_context!())
        .expect("error while running the Xvelte plugin example");
}
