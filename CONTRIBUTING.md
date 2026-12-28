# Contributing to Tauri Plugin Xvelte

## Local setup

From the repository root, install the locked dependencies and build the TypeScript bindings.

```sh
bun install --frozen-lockfile
bun run build
```

Use a local Cargo path dependency and the local npm package when integrating unreleased changes. The [example app](examples/tauri-app/README.md) already uses both and shows how to refresh the bindings and exercise IPC.

See [AGENTS.md](AGENTS.md) for repository conventions and platform validation. The [development skill](.agents/skills/tauri-plugin-xvelte-dev/SKILL.md) traces changes across Rust, capabilities and TypeScript.

## Checks

```sh
cargo fmt --check
cargo test --locked
bun run --bun tsc --project tests/tsconfig.json
bun run test
```

Use the example app to validate native behavior through a Tauri webview on the relevant targets.

## Package validation

```sh
bun pm pack --dry-run
cargo package --locked --list
```

Check that the npm package contains the built bindings, CLI and consumer skill, and that the Cargo package contains the Rust sources and permissions. Keep the two package versions aligned for release.
