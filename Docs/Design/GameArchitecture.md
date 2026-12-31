# Game systems architecture

[Roadmap](../Roadmap/GeneralRoadmap.md) · [System inventory](../Roadmap/DevelopmentSystems.md) · [Design overview](Overview.md)

## Direction

Organize code around shared game simulation, client presentation, and application composition. Iterations select which features to deliver within these boundaries. The walking sandbox is the first use of the movement and world systems, not a separate game architecture.

The workspace contains `civic`, `civic_game`, `civic_client`, `civic_ui`, `civic_editor`, `civic_headless`, `civic_server`, and `civic_protocol`.

## Workspace and dependencies

| Crate | Responsibility | Delivery |
| --- | --- | --- |
| `civic` | Client executable: configuration, engine/plugin registration, and application composition. | Existing. |
| `civic_game` | Library of shared domain types, ECS components, rules, and simulation plugins. Depends on the required non-rendering Bevy facilities, never on client UI or server infrastructure. | Existing walking simulation; expand by feature. |
| `civic_client` | Client library: application screens and flow, input mapping, camera, rendering, animation, audio, and game-specific HUD. Depends on `civic_ui` and `civic_game`. | Existing title screen and walking sandbox; expand by feature. |
| `civic_ui` | Reusable UI components, theme, and assets. Contains no gameplay rules or application flow. | Existing; continue using its showcase as the visual reference. |
| `civic_editor` | Standalone [scene editor](../Implementations/Assets.md#scene-editor) using the `civic_game` scene schema and `civic_client` visual preview plugin. | Edits and validates linked scene documents. |
| `civic_headless` | Server executable: process configuration, headless engine setup, and server/plugin composition. | Runs the single-player session. |
| `civic_server` | Server library: authority checks, transport integration, and world operations. Depends on `civic_game`. | Owns the market simulation and session requests. |
| `civic_protocol` | Shared wire contracts and protocol versioning for commands, replies, and character state. | Used by the Lightyear client and server adapters. |

Dependency direction is from applications and adapters toward shared rules. `civic_game` does not depend on `civic_client`, `civic_server`, or `civic_protocol`. Adapters translate external requests into game operations. `civic_ui` remains independent of `civic_game`. The client and server executables compose the gameplay plugins. Introduce future crates when their functionality is implemented.

Title-screen behavior and client metadata live in `civic_client`, with the executable's displayed version passed through plugin configuration. Showcase composition lives alongside the UI library as a runnable example. Asset-root and window configuration remain in the client executable.

## Feature modules

Begin with the following modules; each owns its related types and systems and exposes a plugin where it registers ECS behavior. Split a growing module into focused files rather than creating workspace crates per feature or profession.

| Library | Initial modules | Owns |
| --- | --- | --- |
| `civic_game` | `world`, `character`, `physics`, `movement` | Area geometry, collision queries, Avian synchronization, character state, movement intent and movement resolution. |
| `civic_client` | `input`, `camera`, `character`, `animation`, `assets` | Reusable control mapping, targeted camera, character presentation, rig binding/playback, and typed asset loading. See [runtime](../Implementations/Runtime.md#simulation-and-presentation). |
| `civic_client` | `flow`, `title_screen`, `loading_screen`, `scene`, `pause_menu`, `settings`, `console` | Screen transitions, loading feedback, scene assembly, gameplay menu, settings dialog, and console. |
| `civic_client` | [`gameplay`](../../Codes/civic_client/src/gameplay.rs), [`session`](../../Codes/civic_client/src/session/mod.rs), [`interface`](../../Codes/civic_client/src/interface/mod.rs), [`panels`](../../Codes/civic_client/src/panels/mod.rs) | Gameplay composes the features. The session maintains the authoritative snapshot and processes replies. The interface routes shared navigation, confirmations and the HUD. Panels provide page history and view types. |
| `civic_client` | [`career`](../../Codes/civic_client/src/career/mod.rs) | Profession offers, browsing choices, visits, progression, skill loadouts and wardrobe. |
| `civic_client` | [`inventory`](../../Codes/civic_client/src/inventory/mod.rs) | Bag, locker and station views, location-bound storage access, item selection, drag and drop, and transfer previews. |
| `civic_client` | [`quests`](../../Codes/civic_client/src/quests/mod.rs) | Journal, briefings, settlement reports, tracked stories and waypoints. |
| `civic_client` | [`work`](../../Codes/civic_client/src/work/mod.rs) | Field input, work panels, utility actions, guidance and station props. |
| `civic_client` | [`atlas`](../../Codes/civic_client/src/atlas/mod.rs) | Map, contacts, place lookup and waypoint arrival. |

`CivicPhysicsPlugin` can be installed independently for spatial queries and area colliders. `MovementPlugin` installs it when needed; when composing both explicitly, install physics first.

Gameplay features use the common client runtime, including the screen state, game data and session services. Career, inventory, work, quest and atlas plugins can be installed without one another. Features that display panels install the shared panel plugin once. Work uses session state directly. `PanelNavigation` holds the current page and return history. Career owns profession selection and visit context, inventory owns storage access and its location check, and the interface owns confirmation state.

Each library has a small `lib.rs` exporting its supported configuration, plugins, and integration types. When a module has submodules in a directory, its entry point is that directory's `mod.rs`. A feature with a plugin and additional implementation uses a directory module, with `mod.rs` declaring and composing the plugin, declaring submodules, and exposing the feature's supported API. Put its types, functions, and tests in feature-local files grouped by their responsibility. Name files for that responsibility, such as `collision.rs`, `sampling.rs`, or `requests.rs`, rather than collecting unrelated code by Rust or Bevy item category in generic `components.rs` or `systems.rs` files. Related types and behavior may share a file. A feature with only a plugin may use a single file. Keep implementation details private or `pub(crate)`; expose only what another crate actually needs.

The domain modules in `civic_game` follow these design responsibilities.

| Modules | Design responsibilities |
| --- | --- |
| `career`, `skills` | [Progression](../Design/Progression.md) covers the profession graph, unlocks, practice, training and loadouts. The [Merebridge implementation](../Implementations/Runtime.md#careers-in-merebridge) uses `work` for the solo assignment rules. |
| `inventory`, `effects` | [Inventory](Inventory.md) covers item locations, custody and transfers. [Equipment and buffs](EquipmentAndBuffs.md) covers loadouts and temporary modifiers. |
| `work`, `quests` | [Work and skills](../Design/WorkAndSkills.md) and [district quests](../Design/DistrictsAndQuests.md): validated actions, ordered resolution, outcomes, handoffs, and quest progress. |
| `social`, `companies` | [Multiplayer](../Design/Multiplayer.md) and [companies](../Design/Companies.md): membership, accepted roles, permissions, and commitments. |
| `economy`, `city` | [Economy](../Design/Economy.md) and [city simulation](../Design/CitySimulation.md): reservations, settlement rules, service coverage, and reviews. |

Shared rules validate and calculate outcomes; server adapters authenticate callers and commit durable changes. Company, inventory, and ledger mutations requiring atomic settlement must pass through one coordinated operation, not independent UI handlers or loosely ordered messages. Authored definitions and runtime state remain distinct as described in the system inventory. Extract another library only when a concrete dependency or reuse boundary warrants it.

## ECS and scheduling

- Compose small data components on entities for character and world state. Use resources for session-wide configuration and services, and ordinary Rust types/functions for calculations that do not require ECS access. Avoid a single manager resource holding all game state.
- Give each feature a plugin that registers its components/resources and schedules its systems. Root game and client plugins compose feature plugins. Libraries do not install `DefaultPlugins`, open windows, or choose process runners.
- Separate movement intent from movement resolution. Client input converts WASD through the camera's horizontal basis into world-space intent; the simulation normalizes/clamps it, applies configured speed and elapsed fixed time, and resolves collisions against scene solids. Simulation never reads a keyboard, mouse, camera, or HUD.
- Run continuous movement in `FixedUpdate`. Capture and retain input before the fixed loop so zero or multiple ticks per rendered frame do not lose held input or replay one-shot actions. Use explicit system sets and ordering for dependent stages; let unrelated systems run in parallel. Account for deferred entity creation before systems query new entities.
- Run interface and visual updates per rendered frame, with camera follow after movement/presentation updates. Keep authoritative location separate from any smoothed visual pose. Changing the camera never changes world-space game rules.
- Use components/resources for durable runtime state, buffered messages for queued requests/results, and observers for immediate local reactions where appropriate. Do not use transient notifications as the only record of an accepted job, reservation, or reward.
- Keep client screen states distinct from simulation lifecycle. Use state transition setup/cleanup and run conditions for the title, loading, and in-game screens. Scope scene entities to a session, and remove associated resources and pending input on exit. The future server has no title-screen state.
- A movement tick, shared world clock, job work turn, and cooperative planning deadline are different concepts. Implement each under its owning feature. Fixed stepping alone does not guarantee deterministic replay, transactional settlement, or persistent time.

## Local and online execution

For the walking iteration, `civic` composes `civic_client` and `civic_ui`, and launches `civic_headless` for each session. Lightyear connects them over loopback UDP using a per-session key. The server owns the market character, movement, and interaction decisions. The client sends requests and displays the returned state; its gameplay menu blocks local input while the server continues running. The server loads authored bounds, collision, terrain and dialogue from the market root scene. The client loads the same root scene in client mode and renders its visual definitions.

`civic_headless` composes `civic_server` and `civic_game` with a headless runner. Client adapters submit requests and apply server state; they do not independently award money, progression, or city changes. The shared library makes rules reusable without requiring clients to run every authoritative plugin. Prediction, reconciliation, district-copy hosting, and persistence need separate plans against the [online acceptance checks](../Design/Prototype.md).

Keep Bevy defaults disabled in shared dependency configuration. Enable windowing, rendering, glTF, UI, and audio features in client consumers as needed, rather than in the workspace-wide Bevy baseline. Cargo features are additive: omitting rendering plugins at runtime does not remove rendering dependencies enabled by another crate. Verify headless dependency isolation with a separate package build when that executable is introduced.

## Convention references

The organization follows Bevy's [plugin composition](https://bevy.org/learn/quick-start/getting-started/plugins/), [fixed simulation schedule](https://docs.rs/bevy/0.20.1/bevy/app/struct.FixedUpdate.html), and [state lifecycle](https://docs.rs/bevy/0.20.1/bevy/state/index.html), together with Rust's [module privacy](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) and Cargo's [feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification). These support the project-specific boundaries above; they do not prescribe Civic's crate names.
