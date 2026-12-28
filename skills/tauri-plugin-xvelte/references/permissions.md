# Set file and directory permissions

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
