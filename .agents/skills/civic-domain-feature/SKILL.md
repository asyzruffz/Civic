---
name: civic-domain-feature
description: Implement or extend a data-driven gameplay feature in the Civic Rust and Bevy project, including authored definitions, validation, shared rules, and integration when needed.
---

# Civic domain feature

Use this skill for Civic gameplay feature work that involves authored definitions or shared domain rules. Follow the user's scope and the repository's `AGENTS.md` instructions. Read `Docs/Design/GameArchitecture.md` and the design document that owns the feature; inspect the relevant code and tests before choosing an implementation.

## Workflow

- Put shared rules and domain state in `civic_game`, presentation and device input in `civic_client`, and reusable game-independent UI in `civic_ui`. Follow existing feature modules and plugin composition; add crates only for a concrete dependency or reuse boundary.
- When the feature has authored content, separate definitions from mutable runtime state. Use stable identifiers appropriate to persistence; validate duplicate IDs, references, and domain constraints at the loading boundary and report actionable errors. Do not introduce a general content framework solely to implement a small hard-coded feature.
- Validate an operation before mutating state and return structured reasons that callers can display. Distinguish a local all-or-nothing operation from a coordinated persistent transaction. For cross-record changes, use the project's established transaction mechanism; if one is needed but unavailable, do not claim atomicity.
- Treat durable outcomes as state. Use Bevy messages or observers for notification where appropriate, not as the only record of accepted work, reservations, or rewards. Keep authority and authentication at their owning boundary; client presentation does not decide authoritative outcomes.
- Register ECS systems in feature plugins and order dependent stages explicitly. Keep pure calculations in ordinary Rust when ECS access is unnecessary. Preserve existing fixed-step input and simulation behavior.
- Test observable domain rules, invalid content or operations, and relevant integration boundaries. Run the checks appropriate to the change; follow current repository instructions for commands. Do not introduce speculative systems or implementation requirements outside the requested slice.

For illustrative Rust patterns and their limits, read [references/patterns.md](references/patterns.md) when designing definitions, inventory operations, or quest transitions. Adapt them to current Civic types and APIs rather than copying them mechanically.
