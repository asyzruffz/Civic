---
name: civic-console-command
description: Implement or modify a server console command or registered tuning setting in the Civic Rust game.
---

# Civic console command

Keep the handler, registration and state with the owning feature in civic_server. In a multi-file feature let mod.rs declare modules, export the API and compose its plugin. Keep dispatch and console-wide commands in the console module. Keep per-feature unit tests in tests.rs and cross-crate tests under tests/.

- Put a feature-specific command's handler and registration in that feature's server module. Register it from the owning plugin with `ConsoleRegistry::command(name, usage, handler)`. Initialize the registry without replacing existing registrations. The shared console owns dispatch and console-wide commands, not scene or other feature logic.
- For tunable values, register feature-owned defaults and resource accessors with `ConsoleRegistry::setting`; use the existing shared `set`, `status`, and `reset` commands instead of adding feature-specific dispatch in the console.
- Validate arguments and domain constraints before mutation, return clear output, and preserve any applicable debug-mode gate. Use feature APIs for authoritative operations. Keep the client console limited to sending requests and displaying replies.
- Test that installing the owning feature registers the command, that dispatch reaches the feature, and that invalid or gated requests do not mutate state. Cover relevant plugin ordering and network integration when applicable. Update the console guide for user-facing syntax and run checks appropriate to the change.

## Registration and play checks

Use `app.init_resource::<ConsoleRegistry>()` before borrowing the registry. A command handler has signature `fn(&[&str], &mut World) -> String`. The command name and usage are static strings. Settings take a static name, f32 default, getter `fn(&World) -> f32` and setter `fn(&mut World, f32)`. Register each once. Duplicate names panic. Validate argument count, numeric finiteness and bounds before changing resources. The shared tuning range is 0.1 through 30.

During play, Backquote focuses the console and pauses local movement input. Enter submits a line. Escape returns to play. Check `help` and `status` first. `debug civic` toggles the session switch, enabled initially in debug builds. Changes last for the session. Gate debug-only operations on `world.resource::<ConsoleState>().debug`. The built-in `reset` restores walk and run speed to 3.5 and 6 and the reference speeds to 2 and 6. Test a valid setting with `set walk.reference 3.5`.

Scene changes use `scene add SLOT KEY X Y Z [SEED]`, `scene replace` with the same arguments, `scene remove SLOT`, `scene status TICKET` and `scene cancel TICKET`. Slots accept alphanumeric ASCII, dots, hyphens and underscores. Optional seeds are unsigned integers. Preserve the old placement until replacement succeeds. Validate status, cancellation and failed requests.

## Local verification

Use the existing CARGO_HOME or set it to C:\ExtLib\rust\.cargo when missing. From Codes, use `cargo fmt --all -- --check` and `cargo test --locked -p civic_server` for the relevant work. Include other affected crates. For independent endpoint checks build with `cargo build --locked -p civic_headless`, then run `cargo test --locked -p civic_client --test standalone_server -- --ignored`.
