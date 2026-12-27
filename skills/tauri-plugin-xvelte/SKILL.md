---
name: tauri-plugin-xvelte
description: Integrate @xurxomf/tauri-plugin-xvelte and the matching Rust crate into a Tauri 2 app. Use for plugin initialization, xvelte capabilities, typed IPC calls, and integration troubleshooting.
---

# Use Tauri Plugin Xvelte

Install the `tauri-plugin-xvelte` crate in the app's `src-tauri` project and `@xurxomf/tauri-plugin-xvelte` in its frontend. Use matching release versions. For local builds, use a Cargo path dependency and the packaged frontend bindings.

Register the crate on the app's existing Tauri builder.

```rust
tauri::Builder::default().plugin(tauri_plugin_xvelte::init())
```

Add the relevant permission to the capability for the calling window or webview. Prefer per-command permissions and narrow scopes. Call the frontend bindings from client code running in the Tauri WebView. For SvelteKit, use an event handler or other client-side initialization for IPC.

## Available command

| Binding | Return type | Tauri permission |
| --- | --- | --- |
| `ping(value: string)` | `Promise<string \| null>` | `xvelte:allow-ping` |

`ping` echoes the supplied string, including an empty string. `xvelte:default` currently grants `xvelte:allow-ping`.

```ts
import { ping } from '@xurxomf/tauri-plugin-xvelte'

const value = await ping('Pong!')
```

Use the installed TypeScript declarations and the matching crate's permission reference to confirm the commands available in your version. Treat platform availability as a property of each command, and handle an unsupported-platform rejection in the app. A successful build alone does not establish mobile support.

If the command fails, check that the app is running in Tauri, the crate is registered, the calling window has the permission, and the two package versions match.
