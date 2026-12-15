# Game systems architecture

[Roadmap](../Roadmap/GeneralRoadmap.md) · [System inventory](../Roadmap/DevelopmentSystems.md) · [Walking sandbox](../Roadmap/WalkingSandbox.md) · [Design overview](Overview.md)

## Direction

Organize code around shared game simulation, client presentation, and application composition. Iterations select which features to deliver within these boundaries. The walking sandbox is the first use of the movement and world systems, not a separate game architecture.

The current workspace contains `civic`, `civic_game`, `civic_client`, and `civic_ui`.

## Workspace and dependencies

| Crate | Responsibility | Delivery |
| --- | --- | --- |
| `civic` | Client executable: configuration, engine/plugin registration, and application composition. | Existing. |
| `civic_game` | Library of shared domain types, ECS components, rules, and simulation plugins. Depends on the required non-rendering Bevy facilities, never on client UI or server infrastructure. | Existing walking simulation; expand by feature. |
| `civic_client` | Client library: application screens and flow, input mapping, camera, rendering, animation, audio, and game-specific HUD. Depends on `civic_ui` and `civic_game`. | Existing title screen and walking sandbox; expand by feature. |
| `civic_ui` | Reusable UI components, theme, and assets. Contains no gameplay rules or application flow. | Existing; continue using its showcase as the visual reference. |
| `civic_headless` | Dedicated-server executable: configuration, headless engine setup, and server/plugin composition. | Later online iteration. |
| `civic_server` | Server library: session lifecycle, authority checks, persistence, transport integration, and world operations. Depends on `civic_game`. | Introduce with dedicated-server implementation. |
| `civic_protocol` | Shared wire contracts and protocol versioning for commands, replies, and replicated state. Contains no client rendering or database implementation. | Introduce when networking is designed; client and server adapters will depend on it. |

Dependency direction is from applications and adapters toward shared rules. `civic_game` does not depend on `civic_client`, `civic_server`, or `civic_protocol`; adapters translate external requests into game operations. `civic_ui` remains independent of `civic_game`. Neither executable owns feature systems. Do not create empty future crates during the walking iteration.

Title-screen behavior and client metadata live in `civic_client`, with the executable's displayed version passed through plugin configuration. Showcase composition lives alongside the UI library as a runnable example. Asset-root and window configuration remain in the client executable.

## Feature modules

Begin with the following modules; each owns its related types and systems and exposes a plugin where it registers ECS behavior. Split a growing module into focused files rather than creating workspace crates per feature or profession.

| Library | Initial modules | Owns |
| --- | --- | --- |
| `civic_game` | `world`, `character`, `movement`; later `session` | Area bounds, character state, movement intent, resolved velocity, and movement rules; later shared session lifecycle. |
| `civic_client` | `input`, `camera`, `character`, `animation`, `assets` | Reusable control mapping, targeted camera, character presentation, rig binding/playback, and typed asset loading. See [client systems](../Implementations/Client-systems.md). |
| `civic_client` | `flow`, `title_screen`, `loading_screen`, `sandbox` with `scene`, `hud` | Screen transitions, loading feedback, scene assembly, and screen-specific UI. |

Each library has a small `lib.rs` exporting its supported configuration, plugins, and integration types. Use feature-local files such as `movement.rs`, expanding to `movement/components.rs` and `movement/systems.rs` when useful. Keep implementation details private or `pub(crate)`; expose only what another crate actually needs. Avoid a global collection of unrelated components, systems, or miscellaneous utilities.

Add later domain modules to `civic_game` according to the existing design:

| Modules | Design responsibilities |
| --- | --- |
| `career`, `skills` | [Progression](../Design/Progression.md): profession graph, unlocks, practice, and loadouts. |
| `inventory`, `effects` | [Equipment and buffs](../Design/EquipmentAndBuffs.md): ownership, supplies, eligibility, and temporary modifiers. |
| `work`, `quests` | [Work and skills](../Design/WorkAndSkills.md) and [district quests](../Design/DistrictsAndQuests.md): validated actions, ordered resolution, outcomes, handoffs, and quest progress. |
| `social`, `companies` | [Multiplayer](../Design/Multiplayer.md) and [companies](../Design/Companies.md): membership, accepted roles, permissions, and commitments. |
| `economy`, `city` | [Economy](../Design/Economy.md) and [city simulation](../Design/CitySimulation.md): reservations, settlement rules, service coverage, and reviews. |

Shared rules validate and calculate outcomes; server adapters authenticate callers and commit durable changes. Company, inventory, and ledger mutations requiring atomic settlement must pass through one coordinated operation, not independent UI handlers or loosely ordered messages. Authored definitions and runtime state remain distinct as described in the system inventory. Extract another library only when a concrete dependency or reuse boundary warrants it.

## ECS and scheduling

- Compose small data components on entities for character and world state. Use resources for session-wide configuration and services, and ordinary Rust types/functions for calculations that do not require ECS access. Avoid a single manager resource holding all game state.
- Give each feature a plugin that registers its components/resources and schedules its systems. Root game and client plugins compose feature plugins. Libraries do not install `DefaultPlugins`, open windows, or choose process runners.
- Separate movement intent from movement resolution. Client input converts WASD through the camera's horizontal basis into world-space intent; the simulation normalizes/clamps it, applies configured speed and elapsed fixed time, and enforces area bounds. Simulation never reads a keyboard, mouse, camera, or HUD.
- Run continuous movement in `FixedUpdate`. Capture and retain input before the fixed loop so zero or multiple ticks per rendered frame do not lose held input or replay one-shot actions. Use explicit system sets and ordering for dependent stages; let unrelated systems run in parallel. Account for deferred entity creation before systems query new entities.
- Run interface and visual updates per rendered frame, with camera follow after movement/presentation updates. Keep authoritative location separate from any smoothed visual pose. Changing the camera never changes world-space game rules.
- Use components/resources for durable runtime state, buffered messages for queued requests/results, and observers for immediate local reactions where appropriate. Do not use transient notifications as the only record of an accepted job, reservation, or reward.
- Keep client screen states distinct from simulation lifecycle. Use state transition setup/cleanup and run conditions for the title, loading, and in-game screens. Scope scene entities to a session, and remove associated resources and pending input on exit. The future server has no title-screen state.
- A movement tick, shared world clock, job work turn, and cooperative planning deadline are different concepts. Implement each under its owning feature. Fixed stepping alone does not guarantee deterministic replay, transactional settlement, or persistent time.

## Local and online execution

For the walking iteration, `civic` composes `civic_client`, `civic_ui`, and the required `civic_game` plugins in one Bevy app. A local-session setup supplies the small area's bounds and character spawn. Presentation supplies the ground mesh, character model, lights, and camera. Both use the same area definition so visible edges match movement limits.

Later, `civic_headless` composes `civic_server` and `civic_game` with a headless runner. It owns authoritative shared-world simulation and durable outcomes. Client adapters submit requests and apply replicated state; they do not independently award money, progression, or city changes. The shared library makes rules reusable without requiring clients to run every authoritative plugin. Prediction, reconciliation, district-copy hosting, transport, and persistence technology need separate plans against the [online acceptance checks](../Design/Prototype.md).

Keep Bevy defaults disabled in shared dependency configuration. Enable windowing, rendering, glTF, UI, and audio features in client consumers as needed, rather than in the workspace-wide Bevy baseline. Cargo features are additive: omitting rendering plugins at runtime does not remove rendering dependencies enabled by another crate. Verify headless dependency isolation with a separate package build when that executable is introduced.

## First iteration delivery and validation

1. Introduce `civic_game` and its plugin/configuration interfaces; extend `civic_client` for gameplay presentation.
2. Implement only session, area, character, and movement simulation plus the client flow, controls, camera, visuals, and HUD required by the [sandbox plan](../Roadmap/WalkingSandbox.md).
3. Check that movement and bounds can run in a small Bevy test app without window/render/UI plugins. Verify diagonal speed, bounds, and movement over equivalent simulated durations.
4. Check formatting, compilation, and applicable linting for the changed packages. Run the title-to-sandbox acceptance checks, including rotation, UI input handling, and repeated session entry. Verify the relocated UI showcase still runs.

## Convention references

The organization follows Bevy's [plugin composition](https://bevy.org/learn/quick-start/getting-started/plugins/), [fixed simulation schedule](https://docs.rs/bevy/0.20.1/bevy/app/struct.FixedUpdate.html), and [state lifecycle](https://docs.rs/bevy/0.20.1/bevy/state/index.html), together with Rust's [module privacy](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) and Cargo's [feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification). These support the project-specific boundaries above; they do not prescribe Civic's crate names.
