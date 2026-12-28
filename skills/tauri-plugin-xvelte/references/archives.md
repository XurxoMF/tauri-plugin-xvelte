# Create, list and extract archives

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

ZIP and TAR accept individual files and recursive directories. GZIP accepts one file and an optional basename. An unnamed GZIP stream is listed and extracted as `data`. To create `.tar.gz`, create a TAR and feed it to a second call in GZIP mode. To extract it, extract the GZIP stream and then extract the resulting TAR. Listing returns entry metadata with `path`, `kind` and nullable `size` and `compressedSize` fields. It does not verify payload contents.

Extraction creates a new directory under an existing parent. Omit `entries` to extract everything, or pass exact paths from the listing. Directory selections create those directories. To extract their contents selectively, include the descendant paths as well. Existing outputs, duplicate entry paths, unsafe internal paths and special filesystem objects are rejected. Links and unsupported ZIP methods appear as `unsupported` in listings. Exclude these entries from selective extraction. ZIP decodes Store and Deflate. The archive commands enforce limits on entry counts, path metadata and uncompressed bytes.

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

Handle `already_exists`, `entry_not_found`, `invalid_archive`, `archive_limit` and `scope_denied` using the structured IPC error.
