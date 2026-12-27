# Tauri Plugin Xvelte

Native commands for Tauri 2 applications, with TypeScript bindings for use in any frontend.

## Install

Add `tauri-plugin-xvelte` to the app's `src-tauri/Cargo.toml` and install the frontend bindings with `bun add @xurxomf/tauri-plugin-xvelte`. Use a local Cargo path and a locally packed npm archive when developing the plugin before release.

Register the plugin in the app's Rust builder.

```rust
tauri::Builder::default().plugin(tauri_plugin_xvelte::init())
```

## Set file and directory permissions

Give the calling window the command permission and its own path scope in the app's Tauri capability. The plugin's default set grants no commands. `deny` takes precedence over `allow`.

```json
{
  "identifier": "xvelte:allow-set-permissions",
  "allow": [{ "path": "$APPDATA/work" }, { "path": "$APPDATA/work/**" }],
  "deny": [{ "path": "$APPDATA/work/private" }, { "path": "$APPDATA/work/private/**" }]
}
```

The example permits the work directory itself and its contents, except for the private subtree. Tauri path variables and glob patterns apply to capability entries. The following Unix example changes the permissions of an existing file at `$APPDATA/work/report.txt`. Tauri's `appDataDir()` and `join()` resolve its absolute path for the API call.

```ts
import { appDataDir, join } from '@tauri-apps/api/path'
import { setPermissions } from '@xurxomf/tauri-plugin-xvelte'

await setPermissions({
  path: await join(await appDataDir(), 'work', 'report.txt'),
  permissions: { kind: 'unixMode', mode: 0o640 },
})
```

- `unixMode` accepts ordinary POSIX permission bits from `0` to `0o777`. It applies to Unix paths the app can access. On Android and iOS, use paths within the app's accessible filesystem. Android content-provider URIs are outside this API.
- `windowsAcl` sets explicit allow rights for one SID on Windows. Use `{ kind: 'windowsAcl', sid: 'S-1-5-32-545', rights: ['read'] }`. Other rights are `write` and `execute`. An empty list removes explicit allow rights for that SID. Inherited rights may still apply.
- The command changes one file or directory. It rejects symlink targets, special filesystem objects and files with multiple hard links. On Windows it opens the target exclusively to avoid propagating ACL changes to child objects.
- IPC failures contain a `code` and a `message`. `unsupported_platform` identifies a permission kind unavailable on that OS. `scope_denied` identifies a capability path restriction, and `permission_denied` identifies an OS access failure.

See the [example app](https://github.com/XurxoMF/tauri-plugin-xvelte/tree/main/examples/tauri-app) for local development.

## Create, list and extract archives

Pass an explicit format (`zip`, `tar` or `gz`) with an absolute path. The path sets the exact filename, so a ZIP can use an extension such as `.mcpack`.

Put an existing `manifest.json` in your app's cache directory before running this example. The example creates `backup.mcpack` alongside it, lists the archive contents, and extracts `manifest.json` to a new `restore` directory. Both `backup.mcpack` and `restore` must be absent before you run it.

```ts
import { appCacheDir, join } from '@tauri-apps/api/path'
import { createArchive, extractArchive, listArchive } from '@xurxomf/tauri-plugin-xvelte'

const cacheDir = await appCacheDir()
const archive = { format: 'zip', path: await join(cacheDir, 'backup.mcpack') } as const

await createArchive({
  ...archive,
  sources: [{ path: await join(cacheDir, 'manifest.json'), entryPath: 'manifest.json' }],
})

const entries = await listArchive(archive)
console.table(entries)

await extractArchive({
  ...archive,
  destination: await join(cacheDir, 'restore'),
  entries: ['manifest.json'],
})
```

ZIP and TAR accept individual files and recursive directories. GZIP accepts one file and an optional basename. An unnamed GZIP stream is listed and extracted as `data`. To create `.tar.gz`, create a TAR and feed it to a second call in GZIP mode. To extract it, extract the GZIP stream and then extract the resulting TAR. Listing returns metadata with nullable sizes and does not verify payload contents.

Extraction creates a new directory under an existing parent. Omit `entries` to extract everything, or pass exact paths from the listing. Directory selections create those directories. To extract their contents selectively, include the descendant paths as well. Existing outputs, duplicate entry paths, unsafe internal paths and special filesystem objects are rejected. Links and unsupported ZIP methods appear as `unsupported` in listings. ZIP decodes Store and Deflate. The archive commands enforce limits on entry counts, path metadata and uncompressed bytes.

Add these entries to the calling window's Tauri capability `permissions` array. The paths match the example because `$APPCACHE` refers to the directory returned by `appCacheDir()`.

```json
[
  {
    "identifier": "xvelte:allow-create-archive",
    "allow": [
      { "access": "read", "path": "$APPCACHE/manifest.json" },
      { "access": "write", "path": "$APPCACHE/backup.mcpack" }
    ]
  },
  {
    "identifier": "xvelte:allow-list-archive",
    "allow": [{ "access": "read", "path": "$APPCACHE/backup.mcpack" }]
  },
  {
    "identifier": "xvelte:allow-extract-archive",
    "allow": [
      { "access": "read", "path": "$APPCACHE/backup.mcpack" },
      { "access": "write", "path": "$APPCACHE/restore" },
      { "access": "write", "path": "$APPCACHE/restore/**" }
    ]
  }
]
```

When granting a source directory, include both its exact path and the descendant glob. Denials take precedence. A `deny` entry without `access` applies to both roles. Use filesystem paths accessible to the app on its platform.

## Agent skill

From the consuming project, activate the skill after installing the npm package.

```sh
bun run tauri-plugin-xvelte skill install both
```

Choose `codex` for `.agents/skills`, `claude` for `.claude/skills`, or `both` for both. The command creates a reference to the skill shipped with the installed package, so it follows dependency updates. It preserves any existing custom skill.
