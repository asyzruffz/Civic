# Civic scene editor

[Design overview](Overview.md) · [Scene assets and runtime composition](SceneAssets.md) · [Architecture](GameArchitecture.md)

## First workflow

Build `civic_editor` as a standalone Rust workspace executable using the same Bevy version and `Assets/` root as the game. Its first useful task is to open Alder Market, place a linked stall, rotate it, inspect its footprint and save a reviewable `.scn.ron` change.

Use one window and one active document. The breadcrumb identifies the file being edited. A dirty marker indicates unsaved changes.

```text
 Alder Market *             Open   Save   Undo   Redo   Validate   Preview
 ┌──────────────────┬─────────────────────────────────┬────────────────────┐
 │ Scene tree       │ Top / Orbit     Grid   Solids   │ Inspector          │
 │   arrival        │                                 │ west-01            │
 │   landing        │         ┌── landing ──┐         │ Source market.stall│
 │ ▸ west-01      < │         └──── ramp ───┘         │ Open source        │
 │ ▸ east-01        │                                 │                    │
 │                  │     [west-01]     east-01       │ X    -6.4          │
 │ Scene library    │                                 │ Z    -4.6          │
 │ Search…          │                                 │ Yaw   90°          │
 │ Bench            │           + arrival             │                    │
 │ Stall            │                                 │ Awning   Green     │
 │ Street lamp      │                                 │ Reset override     │
 └──────────────────┴─────────────────────────────────┴────────────────────┘
 Problems    west-01 › vendor socket     Clearance overlaps the ramp
```

### Editing a linked scene

1. Drag a library item onto the ground. Show a ghost, footprint and socket markers. Snap to the grid or a compatible socket. Report a blocked placement with the conflicting object's name. Click to commit, Escape to cancel.
2. Pick a mesh to select its owning placement. Highlight the matching tree row. Provide top-down and orbit views, pan, zoom, focus selection, three-axis movement, rotation, scaling and precise numeric fields. Route input to the viewport only when appropriate so typing in a field cannot delete the selection.
3. Edit the placement pose and exposed parameters in the inspector. Display inherited values and overrides separately. Duplicate creates a fresh local ID. Delete checks incoming links. One drag creates one undo operation.
4. Expand a linked placement to inspect its children read-only. **Open source** enters the stall document and shows which scene will change. After saving, go back to the district and rebuild every affected preview. Keep the parent edits intact. This follows the [linked scene workflow in Godot](https://docs.godotengine.org/en/4.4/getting_started/step_by_step/instancing.html).
5. **Preview** runs the same expansion and spatial validation as the game in a disposable instance. Toggle collision, terrain, paths, spawn clearance, interaction reach and sockets. Selecting a diagnostic focuses its entity. Stop discards preview state.

### Creating a micro scene

Use **New → Micro scene** to choose a key and place an origin. Add entities and attach components from a filtered list. For a stall, add a counter with a visual and solid box, a parasol visual and a named vendor socket. Define a footprint for placement checks. Save under `Assets/Scenes/Market/` and register the key in the library. A dedicated palette entry can combine frequently used components.

Support **Save selection as micro scene** once creation and placement work. Choose a pivot, convert positions into local coordinates and replace the selection with a linked placement. Identify links crossing the selection boundary and require an explicit socket or an adjusted selection. Validate both documents before committing the edit.

### Generating a row

Select a group of pitches and add a `Populate` component. Show eligible scenes, weights, seed, occupied bounds and rejected choices. **Preview seed** displays temporary linked placements. **Pin** preserves a selected result through rerolls. **Bake** converts selected results into ordinary linked placements and disables the matching slots. Make baking one undoable operation. The [market generator](SceneAssets.md#filling-market-pitches) runs in both the editor and server.

## Implementation approach

Use Bevy UI and [Feathers controls](https://bevy.org/news/bevy-0-20/) for the first fixed layout. Bevy provides examples for a [pickable viewport](https://bevy.org/examples/ui-user-interface/viewport-node/), [mesh picking](https://bevy.org/examples/picking/mesh-picking/), [transform gizmo](https://bevy.org/examples/gizmos/transform-gizmo/) and [number input](https://bevy.org/examples/ui-user-interface/feathers-number-input/). Use translation arrows, rotation rings and scale handles for the three axes. Test camera input and picking together before adding more gizmos.

Use reflection for component discovery and simple field controls. Provide specific editors for scene keys, visual keys, sockets, dimensions and references. Route edits through commands keyed by local ID so validation, undo and dirty tracking work identically for the inspector and viewport. [bevy-inspector-egui](https://github.com/jakobhellermann/bevy-inspector-egui) is a useful reference for reflection-driven inspectors. Its general world inspector exposes a broader set of runtime data than scene authors need.

| Feature module in `civic_editor` | Responsibility |
| --- | --- |
| `document` | Open, create, save, ID mapping, command history and dirty state |
| `library` | Search scene and visual keys, dependencies, reverse references and new entries |
| `viewport` | Picking, camera input, placement, snapping and overlays |
| `inspector` | Scene tree, selection, allowed component fields and validation feedback |
| `preview` | Rebuild instances, generator controls and ownership of temporary visuals |

Keep `main.rs` focused on application composition. Use the shared registration and placement code from `civic_game`. Expose a focused presentation plugin from `civic_client` for model resolution and scenery. The editor installs that plugin independently of the title screen, local server launcher and player controls. Keep editor dependencies confined to the editor.

## Saving and Git

Maintain a separate authoring `World` for each open document. Preview entities, generated placements, imported mesh descendants and editor helpers live in the display world. The authoring world stores the placement reference once, regardless of how many entities it expands into.

1. On open, load through Bevy's [world serialization API](https://docs.rs/bevy_world_serialization/0.20.1/bevy_world_serialization/). Validate types and version. Retain the original numeric Bevy file key for each authored local ID. For unknown types or unsupported versions, preserve the source and report a migration error.
2. On save, validate the document and expanded dependencies. Extract its authored entities using [`DynamicWorldBuilder`](https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_world_serialization/src/dynamic_world_builder.rs) with `deny_all()` followed by explicit component allowances. Check that every expected component survived extraction.
3. Restore retained file keys on the extracted entities. Allocate fresh, valid, unused Bevy keys for new records and keep them through undo and redo. Sort by file key and serialize with `DynamicWorld::serialize`. [Bevy sorts component entries by type path](https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_world_serialization/src/serde.rs). Use ordered collections for authored values. Stable Civic links make this key restoration independent of live entity numbers.
4. Skip writes for clean documents. For changed documents, check for external edits, write a temporary sibling file, read it back and compare authored content before replacing the destination. Keep the original and dirty state on failure. Store author notes in a component because reserialization can discard RON comments and custom formatting.

Test that opening and saving a clean scene leaves Git unchanged, moving a stall changes only that placement, deleting a sibling preserves surviving keys, and editing a source updates linked previews without rewriting parent files. Put schema migrations in explicit conversion commands with fixture tests, including compatibility types for old reflected paths when needed.

## First milestone

Open a small scene, select and move a linked stall, undo and redo the move, validate, save, reopen and verify the same footprint in a running server and graphical client. Then add source editing, extraction and the seed preview workflow. Keep a command-line validation mode in the editor executable so CI can check every scene without opening a window.
