# Tauri Plugin Xvelte

Native file permission and archive commands for Tauri, with TypeScript bindings for use in SvelteKit apps.

## Install

Add the Rust crate from the app's `src-tauri` directory.

```sh
cargo add tauri-plugin-xvelte
```

From the app root, install the matching TypeScript package using your package manager. The example below also uses `@tauri-apps/api` to resolve the app cache path.

```sh
bun add @xurxomf/tauri-plugin-xvelte @tauri-apps/api
npm install @xurxomf/tauri-plugin-xvelte @tauri-apps/api
pnpm add @xurxomf/tauri-plugin-xvelte @tauri-apps/api
```

Register the plugin on the app's existing Tauri builder.

```rust
tauri::Builder::default().plugin(tauri_plugin_xvelte::init())
```

## Usage

To list an existing `backup.zip` in the app cache, add this entry to the calling window's Tauri capability `permissions` array. The plugin's default permission set grants no commands.

```json
{
  "identifier": "xvelte:allow-list-archive",
  "allow": [{ "access": "read", "path": "$APPCACHE/backup.zip" }]
}
```

Call the binding from a SvelteKit event handler or other client code running in the Tauri webview.

```ts
import { appCacheDir, join } from "@tauri-apps/api/path";
import { listArchive } from "@xurxomf/tauri-plugin-xvelte";

const path = await join(await appCacheDir(), "backup.zip");
const entries = await listArchive({ format: "zip", path });
```

## Agent skill

From the app directory, activate the bundled skill using your package manager.

```sh
bunx --no-install tauri-plugin-xvelte skill install both
npx --no-install tauri-plugin-xvelte skill install both
pnpm exec tauri-plugin-xvelte skill install both
```

Use `codex` or `claude` to install for one agent. The reference follows the version installed in the app.

## Documentation

Find the full guides for permissions, archives and command scopes at [xvelte.xurxomf.com](https://xvelte.xurxomf.com).

## Contributing

See the [contribution guide](https://github.com/XurxoMF/tauri-plugin-xvelte/blob/main/CONTRIBUTING.md) for local setup, tests and packaging.
