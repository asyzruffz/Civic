# Scene loading and live edits

[Implementation guides](README.md) · [Scene format](Assets.md#shared-scene-assets) · [Rust architecture](RustRationale.md) · [Console commands](Debug-console.md#live-scene-edits)

A scene key identifies a document. A request creates one instance of it at a particular transform. The request entity becomes the root of the live hierarchy, so the caller can keep the same entity ID from loading through cleanup.

## Load a scene

Install [`CivicScenePlugin`](../../Codes/civic_game/src/scene/mod.rs) after Bevy's asset plugin. The game client and server plugins do this for their hosts. Tools that need registration, serialization and validation can install `SceneSchemaPlugin` on its own. Tests with in-memory asset sources can insert a populated `SceneCatalog` before installing the scene plugin.

The following system requests the bus shelter in Merebridge. Use a key from the active project's catalog.

```rust
use bevy::prelude::*;
use civic_game::{Placement, SceneRequest};

fn add_shelter(mut commands: Commands) {
    let pose = Placement {
        translation: Vec3::new(0.0, 0.0, -4.6),
        ..default()
    };
    commands.spawn(SceneRequest::new("models.street.bus-stop", pose));
}
```

During `PreUpdate`, the [loader](../../Codes/civic_game/src/scene/loading.rs) follows references, expands generators and checks the complete placement. Inspect the component on the request entity to determine its state.

| Component | Meaning | Caller action |
| --- | --- | --- |
| `SceneRequest` | The request holds pending handles. | Wait or despawn the entity to cancel. |
| `SceneInstance` | The hierarchy is active. Each linked instance holds a strong handle to its source. | Query its members, attach a child scene or despawn the root to release the hierarchy. |
| `SceneError` | A load, resolution or activation check failed. | Report `path` and `reason` and correct the source or placement. |

`SceneRequest::new` selects server mode. Use `SceneRequest::for_client` for presentation, or `SceneRequest::with_mode` with an explicit `SceneInstanceMode`.

### Transforms and ownership

[Activation](../../Codes/civic_game/src/scene/instance.rs) composes each local `Placement` with its parent. `Transform` and `GlobalTransform` supply the rendering hierarchy. `ScenePose` records the full affine world transform at activation, and `Position` holds the world XYZ translation.

The server derives an `AreaCollider` from each `SolidBox`, `SolidCapsule` or `SolidSphere`, `WorldLanding` from `SceneLanding` and an interaction from `SceneDialogue`. The gameplay catalog binds board, site and contact keys after scene loading. Client entities carry `ClientSceneEntity` so presentation systems can build visuals and markers from the same authored hierarchy.

To attach a scene, resolve the socket with `SceneInstance::find(world, root, "west/vendor")`. Each path segment is a local ID. Spawn a fresh request with `ChildOf(socket)` on it. A socket holds one live attachment.

### Serialize a document

Use `SceneDocument::serialize` for a document in memory. To extract a document from a world, call [`SceneSchema::serialize`](../../Codes/civic_game/src/scene/serialization.rs) with the world and the IDs of the metadata and direct authored entities. For a loaded instance, pass the root's direct children.

Extraction preserves numeric file keys and writes linked scenes as references. The component filter keeps runtime state out of the document. Generated links remain part of the instance until an author [bakes them](SceneEditor.md#generate-and-bake-a-layout) into ordinary placements.

## Resolve generated scenes

[`generate_scenes`](../../Codes/civic_game/src/scene/generation.rs) accepts a `SceneRecipe` with named pitches, weighted candidates, reserved volumes and optional pins. Supply candidate footprints and reserve the volumes that must remain clear. The graph compiler accounts for nested links and their generated footprints.

The generator sorts IDs and derives an independent random sequence for each pitch from the recipe ID, pitch ID and seed. A versioned integer algorithm keeps choices reproducible across the editor, client and server. Placement checks use conservative transformed bounds. A blocked optional pitch produces a diagnostic. An invalid recipe or blocked required pitch produces an error.

Use `SceneRequest::with_seed` to override the root recipe for one instance. `SceneInstance::generated` returns the resolved choices, including nested placements, in path order.

## Synchronize a session

Before play, both endpoints compute a [BLAKE3 fingerprint](../../Codes/civic_game/src/scene/agreement.rs) over the registered scene catalog and shared gameplay definitions. Canonical ordering makes generator entries comparable. Formatting, file-local entity numbers, visual keys and profession icon names stay outside the comparison.

The server publishes the startup key, fingerprint and generated choices. The client checks the key and fingerprint, then compares its resolved placements with the server's choices. The first matching snapshot lets the session proceed. If a check fails, compare the selected roots, catalog entries, gameplay tables and generator inputs on both endpoints.

## Change an active scene

Use the server's [`SceneEdits` resource](../../Codes/civic_server/src/scene/live/edits.rs) for placements that clients need to see. The [console](Debug-console.md#live-scene-edits) exposes the same operations for interactive testing.

| Method | Contract |
| --- | --- |
| `place`, `place_seeded` | Request an instance in an empty named slot, optionally with a seed. |
| `replace`, `replace_seeded` | Keep an occupied slot's current instance active until its successor passes validation. |
| `place_generated` | Queue a generation result through the same placement checks. Each pitch supplies a slot name and receives a ticket. |
| `remove` | Release the instance in an occupied slot. |
| `cancel` | Request cancellation of a pending placement by ticket. The cancellation has its own ticket. |
| `status`, `forget` | Inspect a ticket's `SceneEditStatus` and release a completed record when the caller is finished with it. |

The server processes queued edits when the session root is ready. A slot accepts one pending placement at a time. Immediately before activation, the server checks the candidate's transformed solids against characters and existing scene geometry. A replacement can occupy the space held by the instance it supersedes.

On connection and after changes, the server sends a complete revisioned snapshot over the reliable session channel. Each live placement includes its pose, seed, generated choices and collision footprints. The [client reconciler](../../Codes/civic_client/src/session/scenes.rs) stages new instances, displays temporary footprint geometry during loading and checks the generated choices before revealing the finished visuals.

## Verify a scene

Use [editor validation](SceneEditor.md#validate-and-save) for a project's files. For the shared loader's round-trip and instantiation tests, run the following command from the repository root.

```sh
cargo test --manifest-path Codes/Cargo.toml -p civic_game --test scenes
```

The [workspace and standalone tests](Runtime.md#verification) also exercise server activation, live changes and client agreement.
