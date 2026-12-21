---
name: civic-console-command
description: Implement or modify a server console command or registered tuning setting in the Civic Rust game.
---

# Civic console command

Inspect `Docs/Implementations/Debug-console.md`, `Codes/civic_server/src/console/`, and the feature that owns the requested behavior. Follow the repository's feature-module convention and keep gameplay authority on the server.

- Put a feature-specific command's handler and registration in that feature's server module. Register it from the owning plugin with `ConsoleRegistry::command(name, usage, handler)`; initialize the registry without replacing existing registrations. The shared console owns dispatch and console-wide commands, not scene or other feature logic.
- For tunable values, register feature-owned defaults and resource accessors with `ConsoleRegistry::setting`; use the existing shared `set`, `status`, and `reset` commands instead of adding feature-specific dispatch in the console.
- Validate arguments and domain constraints before mutation, return clear output, and preserve any applicable debug-mode gate. Use feature APIs for authoritative operations. Keep the client console limited to sending requests and displaying replies.
- Test that installing the owning feature registers the command, that dispatch reaches the feature, and that invalid or gated requests do not mutate state. Cover relevant plugin ordering and network integration when applicable. Update the console guide for user-facing syntax and run checks appropriate to the change.
