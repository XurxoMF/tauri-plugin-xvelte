const COMMANDS: &[&str] = &["set_permissions"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
