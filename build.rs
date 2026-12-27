// Generates the Tauri permission definitions and schema for registered IPC commands.
// Keep this command list in sync with the invoke handler in src/lib.rs.

const COMMANDS: &[&str] = &["set_permissions"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
