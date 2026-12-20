# Scene assets and runtime composition

[Design overview](Overview.md) · [Architecture](GameArchitecture.md) · [Scene editor](SceneEditor.md) · [Scene API and examples](../Implementations/Assets.md#shared-scene-assets) · [Runtime](../Implementations/Runtime.md)

## Design decision

Use **Bevy `.scn.ron`** for districts and reusable micro scenes. Author them in the standalone **`civic_editor`** executable. Load and instantiate them during play, including after the initial district starts. The unit of reuse is a scene asset. The unit of ownership is one live instance.

A designer can place four copies of a stall, a generator can fill a row of pitches, and the server can add a fifth stall for Market Day. All three operations use the same placement request. Editing the stall source updates future copies. Closing one stall changes only its live state.

## A scene is a Bevy asset

Use the [Bevy 0.20.1 world serialization API](https://docs.rs/bevy_world_serialization/0.20.1/bevy_world_serialization/). The built-in loader reads `.scn.ron` into `Handle<DynamicWorld>`. A Bevy resource can track active instances and their handles. Keep the file's own `resources` map empty because [writing a dynamic world](https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_world_serialization/src/dynamic_world.rs) can overwrite destination resources.

Each document contains one metadata entity with `SceneInfo` (stable key, format version, district or micro scene) and entities with local IDs. A district supplies area bounds and arrival markers. A micro scene describes a group relative to its own origin. The following single-placement example comes from a Bevy serialization experiment, with the district metadata outside the excerpt.

```ron
(
  resources: {},
  entities: {
    4294967294: (
      components: {
        "civic::scene::LocalId": ("west-01"),
        "civic::scene::Placement": (
          x: -6.4,
          z: -4.6,
          quarter_turns: 1,
        ),
        "civic::scene::SceneRef": (
          key: "market.stall",
        ),
      },
    ),
  },
)
```

Bevy serializes and instantiates the components. Civic gives `SceneRef` its meaning by resolving `market.stall` to `Assets/Scenes/Market/stall.scn.ron`. Maintain a small shared key-to-path catalog for the first district. A file move changes the catalog entry. Use the configured `Assets/` root and relative paths in each executable.

### Component contract

Register the same authored types in the game, editor and server using `Component`, `Reflect`, `#[reflect(Component)]` and explicit stable type paths such as `#[type_path = "civic::scene"]`. Keep the allowed set in one place. Registration enables serialization. The allowed set defines what Civic accepts from a file.

| Authored data | Meaning at runtime |
| --- | --- |
| `LocalId`, `Placement` | Identity and local XZ pose. Use world units, Y up, positive rotation around +Y. Quarter turns preserve the current axis-aligned collision model. |
| `SceneRef` | Linked child with its own identity and lifetime. Its placement specifies the child origin. |
| `SolidBox`, `Landing`, `Doorway` | Derive collision, heights, ramps, railings, paths and camera occlusion from shared dimensions. |
| `PlayerSpawn`, `InteractionPoint` | Arrival and interaction parameters. The server owns character creation, target selection and dialogue resolution. |
| `VisualKey` | Client and editor resolve a key to a model or procedural builder. Keep GLB paths, scale, pivot corrections and animation handles in presentation code. |
| `Socket`, `Populate` | Named attachment or placement sites and their generator settings. |

Allow only plain authored data with side-effect-free insertion. Keep raw Bevy entity links, rendering handles, networking, mutable state, hierarchy bookkeeping and global resources outside the file. Use stable ID references for links. Resolve links after creating entities. Cross-scene links target named sockets exposed by the child.

Keep numeric Bevy file keys local to serialization. A stable authoring path such as `alder-market/west-01/counter` identifies the counter in a particular placement. A live key adds a server-issued district instance and incarnation so a stale event cannot address a replacement. Local Bevy `Entity` values and session `NetworkEntityId` values have separate mappings.

## Composition and procedural generation

Start with a small library under `Assets/Scenes/`.

```text
Districts/alder-market.scn.ron
  ├─ Market/stall.scn.ron  × 4
  │    ├─ counter with a solid box and visual
  │    ├─ parasol visual
  │    └─ vendor socket
  ├─ Street/bench.scn.ron  × 2
  └─ Market/landing.scn.ron
```

**One placement operation** takes a parent instance, stable slot ID, scene key, local pose and optional typed parameters. It returns a ticket that can be tracked or cancelled before activation. Manual references, generated output and server event requests all produce these records. A slot can host one placement at a time. Replace explicitly. Keep generated output separate from authored references until the designer chooses to bake it.

For example, a Market Day rule requests `market.stall` in a free courtyard slot, then uses the returned instance ID to attach a vendor at its `vendor` socket. Closing the event releases the stall and its owned decorations. A resident who continues to exist after the event stays owned by the district and only references the socket while working there.

- Compose child world position as `parent position + rotate(parent yaw, child position)`. Add turns modulo four. Rotate collision offsets and swap box half-extents on odd turns. Compute world-space gameplay coordinates explicitly because Civic movement reads `Position` and `AreaObstacles`. Apply each transform once to visuals.
- Resolve the reference graph before activation. Track the active recursion path to detect cycles while allowing repeated siblings. Bound nesting and total expanded entities. Report the reference chain for missing keys, incompatible scene kinds, invalid socket types or limits.
- Keep variation explicit. A stall can expose an awning palette and a vendor socket. Validate parameter values and socket compatibility. Editing one placement changes its pose or supported parameters. Editing the source changes the template.

### Filling market pitches

Borrow the idea of [placement points with bounds and seeds](https://dev.epicgames.com/documentation/en-us/unreal-engine/procedural-content-generation-framework-node-reference-in-unreal-engine). Implement one pure Rust function in `civic_game::scene` that consumes a recipe and returns placement records plus diagnostics. It can run without graphics or a live ECS world.

1. Start with the [four existing stall centers](../../Codes/civic_game/src/scene/market/layout.rs) at X ±6.4 and Z −4.6 or 3.8. Give each pitch a persistent ID, orientation and usable bounds. Reserve hand-placed or locked pitches first.
2. Sort candidates and pitches by stable key. Use explicit integer weights and a versioned random algorithm. Derive a seed for each pitch from the district seed, generator ID and pitch ID. This isolates random choices from iteration order and unrelated edits.
3. Check rotated bounds, clearance for the player, reserved paths, doors, ramp access and occupied space. Try eligible alternatives in a reproducible order. Leave an optional pitch empty with a reason. Fail a required pitch with a diagnostic. Recheck occupancy at activation if the world changed while loading.
4. Preview the chosen placements in the editor. A designer can reroll the seed, pin individual choices or bake the results into ordinary linked `SceneRef` entities. Baking disables the corresponding recipe slots to prevent duplicate spawns.

Keep generators composable. A street generator can emit blocks, a block can emit shopfronts and a shopfront can expose vendor sockets. Pass each generator its parent path, seed, bounds and reserved space. Feed its output through the same placement checks. Include generated edges in cycle detection and expansion limits. Most generators can work entirely with references. For unique geometry, generate a typed description such as a walkway outline and let each side derive its own collision or mesh.

The server decides the actual layout. For join and reconnect, send the base district key plus generated placements, live additions, replacements and removals relative to that base. Follow with ordered spawn, replace and despawn changes carrying instance IDs and revisions. Use reliable delivery, ignore duplicates and request a fresh snapshot on a gap. The client expands static references from matching local assets and applies the server's choices once. Persist resolved placements for durable world layouts so generator upgrades preserve existing choices.

## Dynamic instantiation

Use the same lifecycle for district startup and additions to a running district. Loading a file, creating entities and activating gameplay are distinct steps.

| Stage | Work |
| --- | --- |
| Request | Record the ticket and parent generation. Deduplicate asset loads by key and keep each placement independent. |
| Load | Use `AssetServer` and `WorldSerializationPlugin`. Follow Civic's logical references explicitly. Track required model dependencies on the client and in preview. A string key by itself creates no Bevy dependency. |
| Validate | Check reflected types, empty resources, schema version, IDs, references, placement constraints and full expansion. Verify one clear arrival for the initial district. Prepare spatial changes before touching active gameplay. |
| Instantiate | In an exclusive system, call `DynamicWorld::write_to_world_with` with a **fresh entity map for each occurrence**. Attach the resulting authored entities to an instance root and index local IDs. Track every created entity immediately, including entries in the map on error. |
| Activate | Resolve links, derive runtime components, then publish the complete group. On the server commit before movement in `FixedUpdate`. On the client attach GLB `WorldAssetRoot` children and show the group when its required visuals are ready. |
| Release | Cancel pending descendants, remove owned spatial entries and links, despawn the owned hierarchy, clear maps and drop strong handles. Removing one stall leaves its siblings active. |

Use an explicit write for Civic scenes so the caller owns error handling and the entity map. Bevy also supports [queued roots and instance-ready events](https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_world_serialization/src/world_asset_spawner.rs). Those events describe a single Bevy spawn. Civic readiness covers the entire nested group, derived geometry and required dependencies. Disable automatic gameplay file reload during sessions. Rebuild a disposable preview when editor sources change.

A write can fail after creating entities. Restrict preparation to inert authored components, clean up every partial map and leave active state intact. Keep pending work out of movement and interaction queries. On cancellation, ignore late completions. For replacement, keep the old group until the new one passes validation. On failure return the ticket, source path, placement chain and cause to the caller.

### Simulation and session integration

Keep obstacle and terrain contributions scoped to their instance. The [movement step](../../Codes/civic_game/src/movement/step.rs) queries entity-owned `AreaObstacle` components alongside the static `AreaObstacles` resource. A released hierarchy takes its obstacles with it. Keep one active district per simulation world until spatial queries are scoped to district copies. Check late placements against character clearance before activation.

Configure the headless executable with asset loading and world serialization alongside its minimal plugins. Keep rendering, UI, glTF loading and window setup in graphical executables. The serialization crate itself depends on camera and transform types. Check the headless dependency tree separately and test startup with gameplay files alone.

Gate `ServerReady` on listener binding and initial world activation. Send the district ID and a fingerprint of the shared gameplay content, including referenced candidate definitions, alongside protocol compatibility. Compute it from canonical shared fields, ignoring file-local entity numbers, formatting and visual paths. Return a structured bootstrap error on failure. The client enters the sandbox after content agreement, initial placement snapshot, required assets and first character state.

Later changes use the session channel while play continues. For planned events prefetch the selected visuals ahead of activation. If a solid object activates before its model arrives, immediately show a proxy using its authoritative footprint. Replace the proxy when ready. A missing required scene definition is a content mismatch and triggers controlled recovery.

### Lifetime and code ownership

Each process owns its own [Bevy asset cache](https://docs.rs/bevy_asset/0.20.1/bevy_asset/). Retain strong handles for pending and live uses. Share definitions between copies, release unused handles after cleanup and let Bevy reclaim assets. Keep catalogs of keys and paths separate from residency. Client UI stays application-scoped, character assets session-scoped, and market models and generated materials scene-scoped. Server instances retain gameplay definitions and live state. Editor documents and their previews own separate lifetimes.

| Module | Planned responsibility |
| --- | --- |
| `civic_game::scene` | Authored types, registration, validation, composition, procedural placement and instance ownership. |
| `civic_server::scene` | Authoritative placement decisions, spatial updates and activation ordering. |
| `civic_client::scene` and `assets` | Reusable visual construction, asset dependencies and readiness for game and editor. |
| `civic_protocol` | Content agreement, placement snapshots and ordered instance changes. |
| `civic_editor` | Document editing, preview, validation feedback and filtered serialization. |

## Delivery and acceptance

1. **Round trip and repeat.** Use the [editor workflow](SceneEditor.md) to save a stall, load it twice under distinct parents, rotate one, remove it and verify the other still renders and collides. Test the real file through the headless package independently.
2. **Compose the market.** Verify nested rotation, offsets, stable IDs, links, missing references and cycles. Compare the market against current bounds, landing, streets, shops, vehicles, four targets and movement tests.
3. **Change a live district.** Add and remove a stall during movement. Exercise cancellation, replacement failure, blocked placement, stale messages, reconnect and missing visual dependencies. Check repeated Play → Back returns owned entities and asset counts to baseline after engine maintenance.
4. **Generate and bake.** Compare editor and server output over fixed seeds. Verify pinned choices, blocked slots, stable results under input reordering and identical placements after baking and reopening.
