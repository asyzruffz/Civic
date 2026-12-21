---
name: civic-domain-feature
description: Implement or extend a data-driven gameplay feature in the Civic Rust and Bevy project, including authored definitions, validation, shared rules, and integration when needed.
---

# Civic domain feature

Use this skill for Civic gameplay feature work that involves authored definitions or shared domain rules. Follow the user's scope and the repository's `AGENTS.md` instructions. Read `Docs/Design/GameArchitecture.md` and the design document that owns the feature; inspect the relevant code and tests before choosing an implementation.

## Workflow

- Put shared rules and domain state in `civic_game`; authoritative session operations, validation, and server adapters in `civic_server`; client input and presentation in `civic_client`; and reusable game-independent UI in `civic_ui`. Use `civic_protocol` for wire contracts, `civic_headless` for server composition, and `civic_editor` for scene authoring. Follow existing feature modules and plugin composition; add crates only for a concrete dependency or reuse boundary.
- Treat the running session as server-authoritative. Clients send requests and present server state; integrate a feature through the existing session protocol when it crosses that boundary. Preserve protocol compatibility and versioning when changing wire semantics. A gameplay menu blocks local input while the server continues running.
- For authored scenes or objects, inspect `Docs/Implementations/Assets.md` and reuse the existing `civic_game::scene` schema, catalog, linked-scene loader, and `civic_editor` workflow where applicable. Shared scene data drives server collision and interaction and client presentation. For live changes, use the server's `SceneEdits` and revisioned snapshots rather than mutating only the client scene. Preserve content agreement and generated-choice handling when extending those contracts.
- When a feature has authored content, separate definitions from mutable runtime state. Use stable identifiers appropriate to persistence; validate duplicate IDs, references, and domain constraints at the loading boundary and report actionable errors. Do not introduce a general content framework solely to implement a small hard-coded feature.
- Validate an operation before mutating state and return structured reasons that callers can display. Distinguish a local all-or-nothing operation from a coordinated persistent transaction. For cross-record changes, use the project's established transaction mechanism; if one is needed but unavailable, do not claim atomicity.
- Treat durable outcomes as state. Use Bevy messages or observers for notification where appropriate, not as the only record of accepted work, reservations, or rewards. Keep authority and authentication at their owning boundary; client presentation does not decide authoritative outcomes.
- Register ECS systems in feature plugins and order dependent stages explicitly. Keep pure calculations in ordinary Rust when ECS access is unnecessary. Preserve existing fixed-step input and simulation behavior.
- Test observable domain rules, invalid content or operations, and relevant integration boundaries. For client/server changes, exercise separately built endpoints when feature unification could hide incompatibilities; see `Docs/Implementations/Runtime.md`. Run checks appropriate to the change and follow repository instructions for Cargo. Do not introduce speculative systems or implementation requirements outside the requested slice.

For illustrative Rust patterns and their limits, read [references/patterns.md](references/patterns.md) when designing definitions, inventory operations, or quest transitions. Adapt them to current Civic types and APIs rather than copying them mechanically.
