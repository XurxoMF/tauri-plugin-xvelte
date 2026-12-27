---
name: tauri-plugin-xvelte-dev
description: Maintain the Rust implementation, TypeScript IPC bindings, capabilities, tests, and Tauri example in the tauri-plugin-xvelte repository. Use for changes to native plugin behavior or its public contract.
---

# Develop Tauri Plugin Xvelte

Follow the repository's [AGENTS.md](../../../AGENTS.md), including the five-platform validation requirements.

## Trace a command end to end

1. Read `src/models.rs`, `src/commands.rs` and `src/permissions/` to identify the native contract and where the operation belongs.
2. Keep the command name aligned across `src/lib.rs`, `build.rs`, the permission definitions and the `plugin:xvelte|<command>` binding under `guest-js/`. Check that Rust serialization and TypeScript agree on property names, nullability and error shape.
3. Put platform-specific implementation behind Rust target checks. Keep registration and error behavior coherent on all five targets. If a capability grants a command on a platform where the operation is unavailable, the command should return the documented unsupported-platform error.
4. Keep path validation and scope decisions at the Rust boundary. For archive reading and extraction, enforce the destination boundary, an explicit link and overwrite policy, and bounded output. Test accepted input and safe rejection of invalid input before exposing an operation through IPC.

## Verify the change

- Put Rust behavior tests near the implementation and IPC contract tests under `tests/`. Use the example app to exercise an actual WebView. A mocked invocation checks the JavaScript payload and result mapping.
- Build the guest package before running the example. If the guest bindings changed, refresh the example's local npm install as described in the [example README](../../../examples/tauri-app/README.md).
- Update the [consumer skill](../../../skills/tauri-plugin-xvelte/SKILL.md) when an exported operation, capability, error contract or platform status changes. Describe only APIs available in that package version.
