# Xvelte Plugin Example

Run these commands from the example directory after installing Tauri's desktop prerequisites.

```sh
(cd ../.. && bun install --frozen-lockfile && bun run build)
bun install --frozen-lockfile
bun run tauri dev
```

Click **Ping** and expect **Pong!**. The app loads the npm bindings and registers the Rust crate through local dependencies.

After changing the TypeScript bindings, rebuild the plugin from the repository root and run `bun install --force` here to refresh the local dependency.
