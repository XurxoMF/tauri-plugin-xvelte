# Tauri Plugin Xvelte development

- Use the repository's [development skill](.agents/skills/tauri-plugin-xvelte-dev/SKILL.md) when working on this plugin. The [consumer skill](skills/tauri-plugin-xvelte/SKILL.md) ships with the npm package. Keep it aligned with the public commands, input and output types, capabilities and platform support.
- Keep native operations and security checks in Rust. Keep `guest-js` framework-independent and limited to the public TypeScript contract and IPC bindings. Preserve the Cargo name `tauri-plugin-xvelte`, npm name `@xurxomf/tauri-plugin-xvelte` and IPC namespace `xvelte`.
- For IPC changes, update the command registration in `src/lib.rs`, the command list in `build.rs`, the relevant permissions, the TypeScript binding, the tests and the example as applicable. Keep default permissions minimal. Enforce filesystem scopes in Rust, and keep read, write and permission-changing operations separately grantable.
- Use Bun with the existing lockfiles. Run `cargo fmt --check`, `cargo test --locked`, `bun run --bun tsc --project tests/tsconfig.json`, `bun run test` and `bun run build` for relevant changes. Use `examples/tauri-app` to validate actual IPC. Check the packed npm and Cargo contents when changing distribution files.

## Platform validation

Evaluate every native change on **Linux, Windows, macOS, Android and iOS**. For each of the five targets, record whether the operation is supported or unavailable by design, the checks run and their results. Validate supported behavior through the Rust implementation and the Tauri IPC path. For platform-dependent behavior, use the affected OS or a suitable device or simulator. A host build or JavaScript mock alone cannot establish behavior on another target.

For an operation that is intentionally platform-specific, maintain a compilable interface on every target. After the applicable capability check, a call on an unsupported platform should fail normally with a clear error indicating that the operation is unavailable on that platform. Prefer the stable error code `unsupported_platform` for new structured error types. Verify allowed behavior on supporting targets and the expected rejection on the others. Never panic, return false success or substitute a different operation on unsupported targets.

Report any unverified targets as pending and say which validation is missing. Complete platform validation before claiming support or releasing a native behavior change. For documentation-only changes, check the instructions and packaged contents without rerunning unrelated platform builds.

Keep release versions in Cargo and npm aligned. Publish or stage a release only with explicit authorization.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the local workflow.
