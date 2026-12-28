---
name: tauri-plugin-xvelte
description: Integrate tauri-plugin-xvelte and its TypeScript bindings in a SvelteKit app running in Tauri. Covers plugin registration, scoped native commands and IPC errors.
---

# Tauri Plugin Xvelte

## Install

Add the `tauri-plugin-xvelte` crate to the app's `src-tauri` project and install the matching `@xurxomf/tauri-plugin-xvelte` package in the app root. Register `.plugin(tauri_plugin_xvelte::init())` on the existing Tauri builder.

## Usage

- Grant per-command capabilities to the calling window or webview. The default permission set grants no commands. Use absolute paths within the granted scopes, with an exact directory entry and a descendant glob when both are needed. Denied paths take precedence.
- Call the TypeScript bindings from client code in the Tauri webview, such as a SvelteKit event handler. If invocation fails before the plugin returns an error, check the runtime, registration and calling window's capability.
- Use the [permissions reference](references/permissions.md) for `setPermissions`, platform-specific permission kinds and structured errors.
- Use the [archives reference](references/archives.md) for `createArchive`, `listArchive` and `extractArchive`, including formats, read and write scopes, and selective extraction.

## Documentation

Find the full guides at [xvelte.xurxomf.com](https://xvelte.xurxomf.com). Use the installed TypeScript declarations and the matching crate's permission reference for version-specific API details.
