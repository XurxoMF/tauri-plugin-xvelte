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

## Set file and directory permissions

Grant `xvelte:allow-set-permissions` to the calling window with a command-specific path scope. Entries use `{ "path": "$APPDATA/work/**" }` in `allow` and `deny`. Denied paths take precedence. Add an exact directory entry when the command must change the directory itself. The default permission set grants no commands. Permissions from the official filesystem plugin are separate.

```ts
import { setPermissions } from '@xurxomf/tauri-plugin-xvelte'

await setPermissions({
  path: absolutePath,
  permissions: { kind: 'unixMode', mode: 0o640 },
})
```

Pass an absolute filesystem path. `unixMode` accepts ordinary POSIX mode bits through `0o777`. For Windows, pass `{ kind: 'windowsAcl', sid, rights }` to set the explicit allow rights for one SID. Rights are `read`, `write` and `execute`. An empty list removes the explicit allow rights and leaves inheritance applicable. Each call changes only the target.

Handle IPC failures as objects with `code` and `message`. `unsupported_platform` means the permission kind is unavailable on the current system. `scope_denied` means the path falls outside the command's capability. `permission_denied` is an OS access failure. Android content-provider URIs are outside this API. Check support for the target filesystem and use paths available inside the mobile app's sandbox.

## Work with archives

Use `listArchive({ format, path })`, `createArchive({ format, path, sources })`, and `extractArchive({ format, path, destination, entries? })`. Formats are `zip`, `tar`, and `gz`. Use absolute filesystem paths. The selected format determines the encoding and the output path determines the exact filename, including custom extensions. Each source has `path` and an optional relative `entryPath`. ZIP and TAR accept directories. GZIP takes one file and supports an optional basename. Compose TAR and GZIP in two calls for `.tar.gz`.

Use `xvelte:allow-list-archive` with an archive read scope, `xvelte:allow-create-archive` with source read and output write scopes, and `xvelte:allow-extract-archive` with archive read and destination write scopes. Grant entries as `{ "access": "read", "path": "$APPCACHE/backup.zip" }` or use `"write"` for output. Grant both the exact directory and the descendant glob for recursive access. A denial with no `access` covers both roles. Existing files and extraction directories produce `already_exists`.

List entries before offering selection. Metadata includes `path`, `kind`, `size` and `compressedSize`, with nullable sizes. Pass exact selected paths, including descendants you want to extract. Omit `entries` for full extraction. Pass a new destination directory with an existing parent. Skip entries marked `unsupported` when offering selective extraction. Handle `entry_not_found`, `invalid_archive`, `archive_limit` and `scope_denied` using the structured IPC error. Keep filesystem scopes narrow and use paths available within the app's sandbox.

Use the installed TypeScript declarations and the matching crate's permission reference to confirm the commands available in your version. If invocation fails before the plugin returns an error, check the Tauri runtime, plugin registration and capability for the calling window.
