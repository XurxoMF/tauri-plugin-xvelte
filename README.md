# Tauri Plugin Xvelte

Native commands for Tauri 2 desktop applications, with TypeScript bindings for use in any frontend.

## Install

Add `tauri-plugin-xvelte` to the app's `src-tauri/Cargo.toml` and install the frontend bindings with `bun add @xurxomf/tauri-plugin-xvelte`. Use a local Cargo path and a locally packed npm archive when developing the plugin before release.

Register the plugin in the app's Rust builder.

```rust
tauri::Builder::default().plugin(tauri_plugin_xvelte::init())
```

Add `xvelte:allow-ping` to the Tauri capability for the window that calls the plugin. The `xvelte:default` permission set currently enables the same command.

```ts
import { ping } from '@xurxomf/tauri-plugin-xvelte'

const value = await ping('Pong!')
```

See the [example app](https://github.com/XurxoMF/tauri-plugin-xvelte/tree/main/examples/tauri-app) for local development.

## Agent skill

The npm package includes the integration skill in `node_modules/@xurxomf/tauri-plugin-xvelte/skills/tauri-plugin-xvelte`. Copy that directory to `.agents/skills/tauri-plugin-xvelte` in the consuming project so its agents can discover it.
