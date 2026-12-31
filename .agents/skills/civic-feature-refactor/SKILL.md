---
name: civic-feature-refactor
description: Review and refactor Civic implementation changes by feature responsibility after implementation and before running tests.
---

# Civic feature refactor

After implementation and before tests, review the changed features using the boundaries and conventions below. When explicitly asked to refactor existing code, review the requested scope as well.

- When a Rust module has both `<feature>.rs` and a `<feature>/` directory, move the module entry point to `<feature>/mod.rs`. For a feature plugin with other implementation, use a directory module whose `mod.rs` declares submodules, exports the supported API, and composes the plugin. Move feature types, functions, and tests into files grouped and named by their responsibilities. A plugin-only feature can stay in one file.
- Place unit tests for each feature directly in its `tests.rs`, grouping multiple test subjects in ordinary modules within that file. Use `pub(super)` for implementation items when needed by sibling test modules, keeping visibility as narrow as practical. Keep integration tests in the crate's `tests/` directory.
- Do not collect unrelated code in generic `systems.rs`, `components.rs`, or similar type-based catchalls. Keep related types and behavior together where that clarifies ownership. Avoid unnecessary one-item files.
- Preserve public paths, feature ownership, plugin installation and ordering, ECS schedule and system ordering, assets, protocol contracts, and existing behavior. In particular, feature-owned server commands register in their own feature module and clients do not become authoritative.
- Refactor concrete violations in the requested or changed scope; do not churn unrelated code solely to change its layout. Then run formatting and tests appropriate to the affected features, including independently built client/server checks when networking or Cargo feature selection is affected.

## Workspace boundaries

Shared domain state, scene definitions and simulation belong to civic_game. Wire contracts belong to civic_protocol. Feature-owned server plugins validate session operations and register commands in civic_server. Input, presentation and snapshot consumption belong to civic_client. Keep independent UI in civic_ui and authoring tools in civic_editor. The civic and civic_headless binaries compose their respective plugins. Preserve fixed-step scheduling, client/server scene handling and plugin registration order. Leave one blank line between declarations, between methods and before implementations.

## Local verification

Use the existing CARGO_HOME or set it to C:\ExtLib\rust\.cargo when missing. From Codes, use `cargo fmt --all -- --check` and `cargo test --locked -p civic_server` for the relevant work. Include other affected crates. For independent endpoint checks build with `cargo build --locked -p civic_headless`, then run `cargo test --locked -p civic_client --test standalone_server -- --ignored`.
