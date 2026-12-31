---
name: civic-domain-feature
description: Implement or extend a data-driven gameplay feature in the Civic Rust and Bevy project, including authored definitions, validation, shared rules, and integration when needed.
---

# Civic domain feature

Use this skill for Civic gameplay feature work that involves authored definitions or shared domain rules. Use the architecture and verification notes below. Inspect the implementation and tests of the feature being changed to confirm its types and invariants.

## Workflow

- Put shared rules and domain state in `civic_game`, authoritative session operations, validation, and server adapters in `civic_server`, client input and presentation in `civic_client`, and reusable game-independent UI in `civic_ui`. Use `civic_protocol` for wire contracts, `civic_headless` for server composition, and `civic_editor` for scene authoring. Follow existing feature modules and plugin composition. Add crates only for a concrete dependency or reuse boundary.
- Treat the running session as server-authoritative. Clients send requests and present server state. Integrate a feature through the existing session protocol when it crosses that boundary. Preserve protocol compatibility and versioning when changing wire semantics. A gameplay menu blocks local input while the server continues running.
- For authored scenes or objects, reuse the existing `civic_game::scene` schema, catalog, linked-scene loader, and `civic_editor` workflow where applicable. Shared scene data drives server collision and interaction and client presentation. For live changes, use the server's `SceneEdits` and revisioned snapshots rather than mutating only the client scene. Preserve content agreement and generated-choice handling when extending those contracts.
- When a feature has authored content, separate definitions from mutable runtime state. Use stable identifiers appropriate to persistence. Validate duplicate IDs, references, and domain constraints at the loading boundary and report actionable errors. Do not introduce a general content framework solely to implement a small hard-coded feature.
- Validate an operation before mutating state and return structured reasons that callers can display. Distinguish a local all-or-nothing operation from a coordinated persistent transaction. For cross-record changes, use the project's established transaction mechanism. If one is needed but unavailable, do not claim atomicity.
- Treat durable outcomes as state. Use Bevy messages or observers for notification where appropriate, not as the only record of accepted work, reservations, or rewards. Keep authority and authentication at their owning boundary. Client presentation does not decide authoritative outcomes.
- Register ECS systems in feature plugins and order dependent stages explicitly. Keep pure calculations in ordinary Rust when ECS access is unnecessary. Preserve existing fixed-step input and simulation behavior.
- Test observable domain rules, invalid content or operations, and relevant integration boundaries. For client/server changes, exercise separately built endpoints when feature unification could hide incompatibilities. Run checks appropriate to the change and follow repository instructions for Cargo. Do not introduce speculative systems or implementation requirements outside the requested slice.

For illustrative Rust patterns and their limits, read [references/patterns.md](references/patterns.md) when designing definitions, inventory operations, or quest transitions. Adapt them to current Civic types and APIs rather than copying them mechanically.

## Owned state and asset loading

Keep each multi-file feature in a directory. Its mod.rs declares modules, exports the API and composes its plugin. Group behavior by responsibility. Keep unit tests in the feature's tests.rs, integration tests under the crate's tests/. Use one blank line between declarations, before impl blocks and between methods.

Resolve content through the selected project's manifest roles and catalog keys. A .scn.ron document has one SceneInfo metadata entity. Each local entity has a unique LocalId and a Placement with XYZ translation, degree rotation and finite nonzero scale axes. Links use SceneRef. Treat any scene as a possible root or child. Validate missing references, cycles and transforms during loading. Resolve generated choices consistently across clients and server using the agreed content and seed. On session startup select a clear player spawn in the composed world. Preserve the last good composition while validating replacements and release owned instances and asset handles on shutdown.

Use shared deterministic movement and collision rules in the fixed simulation step. Command handlers validate ownership, request IDs, location and resources on the server. Clients render accepted snapshots and reconcile pending interactions. Use the established project-specific data and rules for story, job and reward details.

## Local verification

Use the existing CARGO_HOME or set it to C:\ExtLib\rust\.cargo when missing. From Codes, use `cargo fmt --all -- --check` and `cargo test --locked -p civic_game` for the relevant work. Include other affected crates. For independent endpoint checks build with `cargo build --locked -p civic_headless`, then run `cargo test --locked -p civic_client --test standalone_server -- --ignored`.
