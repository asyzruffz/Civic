# Assets and sources

[Implementation guides](README.md) · [Runtime](Runtime.md) · [UI library](UI.md) · [Content inventory](../Roadmap/ContentResources.md)

The client, headless server and UI showcase configure the repository's `Assets/` directory as their development asset root. Load paths relative to that directory, for example `Images/Title.png` or `UI/surfaces/raised.png`. This root is distinct from Bevy's conventional lowercase `assets` directory on case-sensitive systems. Packaged applications need their own asset-root configuration. The client enables Bevy features needed for UI, 3D, glTF, and PNG; verify additional requirements when importing other formats.

## Shared scene assets

`CivicClientPlugin` and `CivicServerPlugin` each install [CivicScenePlugin](../../Codes/civic_game/src/scene/mod.rs). The executables provide Bevy's asset plugin and root. For a standalone tool, install `CivicScenePlugin` after `AssetPlugin`. It registers the authored components, the shared scene catalog and Bevy's world serialization support.

The [default location](../../Assets/Scenes/default-location.txt) selects the session root. The server loads [locations.market](../../Assets/Scenes/Locations/market.scn.ron) before announcing readiness. The root supplies bounds, a spawn, collision, the landing and dialogue. The catalog also maps `locations.market.row` to [row.scn.ron](../../Assets/Scenes/Locations/Market/row.scn.ron), which links two copies of [stall.scn.ron](../../Assets/Scenes/Props/stall.scn.ron) under the names `west` and `east`. The bundled [scene catalog](../../Assets/Scenes/catalog.ron) maps keys to asset-root-relative paths, and [visual definitions](../../Assets/Scenes/visuals.json) map visual keys to rendering behaviors and model settings. These files are embedded at build time. Use `SceneCatalog::register` to add keys at runtime. The client loads the same root in client mode and resolves authored visual keys. The root links grouped scenes under `Locations/Market/`, which reference reusable scenes in categories such as `Props/`, `Characters/`, and `Vehicles/`. Ground layers have separate scenes for grass, roads, sidewalks, paving, markings and boundaries; shop entrances are individually placed copies of a reusable walkway scene. A session loads a snapshot of the scene graph. Restart the session after editing an asset to apply the change.

Visual definitions can describe `cuboids` with a position, size, and color. Optional `position_from_bounds` and `size_from_bounds` factors use the enclosing scene bounds; `size_from_solid` factors use the entity's collision half-size. A `composite` can combine cuboids with a model and use `ground_offset` to place them at the bottom of a collision box. Cuboid definitions may include other named cuboid definitions. Location-specific positions, dimensions, and colors live in the visual data.

```rust
use bevy::prelude::*;
use civic_game::{Placement, SceneRequest};

fn add_row(mut commands: Commands) {
    commands.spawn(SceneRequest::new(
        "locations.market.row",
        Placement { translation: Vec3::new(0.0, 0.0, -4.6), ..default() },
    ));
}
```

The request entity owns pending handles. During `PreUpdate` the loader follows references, checks the complete placement and replaces the request with either `SceneInstance` or `SceneError`. `SceneRequest::with_mode` accepts `SceneInstanceMode::Client` or `SceneInstanceMode::Server`. The client builds presentation, and the server derives collision, terrain and interaction components. `SceneRequest::new` defaults to server mode. Inspect an error's `path` and `reason` for failures. Despawn the request to cancel, or despawn a live root to release its hierarchy and handles. Each linked instance owns its own strong handle. Returning to the title releases the client scene handles. `ClientAssets` retains shared model and animation handles across sessions.

`civic_server::SceneEdits` queues authoritative additions, replacements, removals and cancellations using a stable slot name. Each operation returns a ticket whose `SceneEditStatus` can be inspected and forgotten after completion. `place_generated` queues generated records through the same placement path. Dynamic placement checks the candidate's transformed solid bounds against existing scene solids and characters immediately before activation; existing solid comparisons use conservative axis-aligned bounds. A replacement retains the old instance until its successor succeeds. The server sends a revisioned complete snapshot over the reliable session channel to each connection and after changes, including generated choices and collision footprints. The client compares the choices, displays footprint proxies while presentation assets load, and waits for the initial snapshot during session startup. With console debug mode enabled, `scene add <slot> <key> <x> <y> <z> [seed]`, `scene replace`, `scene remove`, `scene cancel` and `scene status` exercise the same API.

`generate_scenes` in `civic_game` accepts a `SceneRecipe` with named pitches, weighted scene candidates, reserved volumes and optional pinned choices. It sorts IDs and uses a versioned integer random algorithm seeded independently per pitch. It returns placement records and optional-pitch diagnostics or an error for an invalid recipe or blocked required pitch. Candidate and reserved collision checks use conservative transformed bounding boxes; callers supply the footprints and reserved paths appropriate to their scene. A scene can store a `SceneGenerator` on its metadata entity. The runtime expands enabled pitches when the scene is loaded as a root, a linked scene or a dynamic instance. Generated links are owned by that instance and are omitted from serialization until baked.

For example, this component on the scene's metadata entity generates `props.stall` at the local marker entity named `pitch-a`:

```ron
"civic::scene::SceneGenerator": (
  seed: 7,
  pitches: [(id: "pitch-a", pinned: Some("props.stall"), enabled: true)],
  candidates: [(key: "props.stall", weight: 1)],
),
```

Each marker has a `LocalId` and `Placement`. The generator creates an owned link named `generated-pitch-a`; its child entities can be addressed through `SceneInstance::find`. Disable a pitch when its generated link is baked into the authored scene. `SceneRequest::with_seed` overrides the root recipe's seed for a runtime instance. On the server, `SceneEdits::place_seeded` and `replace_seeded` send that seed and the resolved choices to clients.

The client and server compare a BLAKE3 fingerprint of the registered scene catalog before entering the session. The fingerprint includes generator candidate definitions and canonical shared components, while ignoring file-local entity numbers, formatting and visual keys. Referenced keys must be registered in both catalogs. A mismatch reports a scene-content error.

Use `SceneInstance::find(world, root, "west/vendor")` to locate a socket. Spawn a fresh request with `ChildOf(socket)` to place a scene relative to that socket. A socket accepts one live attachment. Scene format v1 uses local XYZ `translation`, `rotation_degrees` and `scale`. Angles are stored as X, Y, Z and evaluated in YXZ order. Scale defaults to one on each axis and must be finite and nonzero. `ScenePose` stores the full affine world transform at activation. `Position` holds the XYZ world position. Bevy's `Transform` and `GlobalTransform` components carry the local and world transforms for rendering. A server-mode request turns each `SolidBox` into an entity-owned `AreaObstacle`. A client-mode request keeps authored visual data without creating the gameplay components. `SceneLanding` produces a transformed walkable ramp and platform. `SceneDialogue` produces an interaction with its authored speaker and messages. These runtime components are owned by the scene hierarchy. Scene metadata, arrival markers, interaction keys and visual keys are available to the consuming systems.

### Authoring and validation

Use one standalone `SceneInfo` entity per document with a unique catalog key, `SCENE_VERSION` and optional positive XYZ bounds. Any scene can be loaded as a root or linked from another scene. Each placed entity needs a unique `LocalId` and a `Placement`. Any number of entities may have `PlayerSpawn`. Keep the RON resources map empty. The server calls `select_scene_spawn` after loading the root. It chooses a clear spawn inside the root bounds when supplied. Startup fails if loading or spawn selection fails.

Call `SceneSchema::serialize` with the source world and the document's entity IDs. For a loaded instance, pass its direct children. Extraction filters runtime components, preserves existing numeric file keys and retains linked scenes as references. Validate catalog references at load time. The resolver bounds a request to 32 levels and 16,384 expanded entities, checks for cycles before activation.

Run `cargo test --manifest-path Codes/Cargo.toml -p civic_game --test scenes` for the [round-trip and instantiation tests](../../Codes/civic_game/tests/scenes.rs). See [scene design](../Design/SceneAssets.md) for generation and session integration plans.

## Scene editor

Run the [editor](../../Codes/civic_editor/src/main.rs) from the repository root. The first command opens the market row. The second checks every scene under `Assets/Scenes` without opening a window.

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- Assets/Scenes/Locations/Market/row.scn.ron
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- --validate
```

The editor scans the supplied directory recursively for `.scn.ron` files. A file argument selects that scene and uses its parent directory as the library. With no path it scans `Assets/Scenes` and selects the first scene by key. Each file declares a unique key. Use a common parent directory for links that cross folders. Register new keys in the game's `SceneCatalog` for runtime loading.

Choose **New** or **Ctrl+N**, select a folder and enter the scene key as the file name. Choose **New scene** to create an empty scene. Add player spawn components to entities and use the scene bounds controls when needed. The first save creates the file. **Open** or **Ctrl+O** browses folders and accepts a file path. Opening a file with unsaved edits returns to its in-memory document.

Select a scene in **Scene library**. Use **+** beside a scene to place a link at the origin. Click a mesh to select its owning placement, or select a row in **Scene hierarchy**. Indented children show the linked source's values. **Open source** edits that file. Returning to the parent shows all instances with the current source edits. Each file retains its own undo history and unsaved changes.

To extract entities, mark local rows using the checkboxes in the hierarchy and choose **Extract selected**. Enter a new scene key and choose a folder. The editor places the new scene origin at the first selected entity, moves the selected entities into the new document, and replaces them with one linked placement. Save the new scene and its parent separately. Undo restores the parent entities while the new document remains available in the library.

For procedural placement, create local marker entities at the desired pitch transforms, mark them in the hierarchy and choose **Use marked as pitches**. Use **G** beside library scenes to select candidates; candidates need solid geometry for their footprints. Adjust their weights, then choose **Preview** or **Reroll**. Preview uses the same generator graph and nested generated footprints as the runtime. Select a pitch marker and choose **Pin** to keep its current choice across rerolls. The recipe, seed, candidate weights and pins are saved in the scene. **Bake** adds ordinary scene links and disables their recipe pitches; **Toggle pitch** changes the selected pitch's enabled state. Existing scene solids reserve space during preview. The status line reports errors and blocked optional pitches are listed in the generator controls.

| Task | Controls |
| --- | --- |
| Inspect the scene | Right-drag to orbit, middle-drag to pan, scroll to zoom. **Top** switches to plan view. **Frame** fits the scene and **F** focuses the selection. |
| Transform an entity | **W** moves along world axes, **E** rotates about world axes and **R** scales along local axes. Drag the red X, green Y or blue Z handle. Dragging the mesh moves it parallel to the ground. **Esc** cancels a drag. |
| Snap | **Snap** uses 0.5 units for movement, 15° for rotation and 0.1 for scale. Enter individual XYZ values in the inspector for precise adjustments. |
| Inspect collision | **Solids** shows transformed boxes and interaction spheres. Each box uses an XYZ center offset and XYZ half-extents in local coordinates. |
| Edit components | Use **+ Entity**, the component buttons and inspector fields. **Enter** applies fields and **Esc** resets pending input. **Ctrl+D** duplicates and **Delete** removes a local entity. |
| Review changes | **Grid** and **Solids** toggle overlays. **Validate** checks the active scene and its links. **Ctrl+Z** and **Ctrl+Y** undo and redo. |
| Save | **Ctrl+S** saves the active file. An asterisk marks each changed file. Save linked sources separately. |

The [visual resolver](../../Codes/civic_client/src/scene/visuals.rs) provides the market's ground, landing, shops, vehicles, stalls, props and characters. Visuals are children of their authored entities and follow the same placements as gameplay. Unknown visual keys appear as coral cubes.

The [document store](../../Codes/civic_editor/src/document.rs) keeps authored entities in isolated Bevy worlds. Saving preserves existing numeric keys and linked references. A clean save leaves the original bytes untouched. An edited file uses Bevy's RON formatting, which can discard comments. The editor verifies a temporary sibling file and checks for external edits before replacing the original.

## Runtime resources

| Resource | Location and source |
| --- | --- |
| Title image | `Assets/Images/Title.png`; source rights, editable original, and packaging still need verification. |
| Fonts | Inter Regular, Medium, SemiBold, and Bold in `Assets/Fonts/Inter/`; see the [font notice](../../Assets/Fonts/README.md) and included OFL license. Check glyph coverage and fallback fonts for target languages. |
| UI surfaces | Eleven 64 × 64 RGBA textures in `Assets/UI/surfaces/`: `base`, `raised`, `inset`, `inset-pill`, `pressed`, `primary`, `primary-pill`, `primary-hover`, `primary-pressed`, `secondary`, and `secondary-hover`. Generate them with `python Assets/UI/generate-neumorphic.py`. |
| UI icons | The dark `Assets/UI/icons/` and light `Assets/UI/icons-light/` sets contain 15 transparent 64 × 64 PNGs each. `UiAssets` loads calendar, info, search, and the light check icon. Regenerate on Windows with `powershell -NoProfile -ExecutionPolicy Bypass -File Assets/UI/generate-assets.ps1`. |
| Gameplay interface | Original text-free transparent PNGs in `Assets/UI/gameplay/`. The set contains eight dialogue textures, twelve other gameplay pieces and twenty pictograms. |
| Player model | `Assets/3D/characters/player-character.glb`, derived from Animated Characters Protagonists' `Models/GLB format/character-medium.glb`. |
| Player skin | `Assets/3D/characters/textures/adventurer.png`, from `Skins/adventurer.png` in that collection. |
| Player animations | `Assets/3D/characters/animations/idle.glb`, `walk.glb`, and `run.glb`, from corresponding files in `Animations/GLB format/`. Each uses clip index 1, after the targeting pose. |
| Market area | Commercial buildings and parasol, industrial workshop, suburban townhouse, street lamp, sedan, van, bench, tree, and sign in `Assets/3D/market/`, from the corresponding city, car, furniture, and nature kits. |

The UI textures contain no text or behavior; compose those with UI nodes. The [UI guide](UI.md) documents slicing, components, and visual conventions. The [3D notice](../../Assets/3D/NOTICE.md) records the Kenney source and CC0 terms; the collection's source license permits commercial use and modification without required attribution. Recheck the source license for each import and update the shared notice when needed.

## Gameplay artwork

Regenerate the 2× transparent PNGs from the repository root with `node Assets/UI/art/render.mjs`. The renderer uses Inkscape on PATH or the standard Windows installation. Set `INKSCAPE` to point at a custom executable. Use `node Assets/UI/art/render.mjs --svg` for editable SVG exports alongside the PNGs. The JavaScript modules are the source for regeneration.

[Dialogue](../../Assets/UI/art/dialogue.mjs), [system pieces](../../Assets/UI/art/systems.mjs) and [pictograms](../../Assets/UI/art/icons.mjs) define original vector paths. They share the warm paper and deep teal palette in [render.mjs](../../Assets/UI/art/render.mjs) and the highlights and contact shadows in [shapes.mjs](../../Assets/UI/art/shapes.mjs). The two interaction references guide the silhouette and placement. In Bevy, use the [gameplay artwork API](UI.md#gameplay-artwork) to keep labels and quantities live.

Keep the straight portions of the artwork inside the stretch regions. The frame is drawn at 384 × 216 logical pixels with 168 horizontal and 106 vertical pixels reserved on each side. The 182 × 72 nameplate insets are 54 left, 104 right, 32 top and 39 bottom. The Rust helper doubles these design insets to address texture pixels and caps corner scale at 0.5. Outer transparent margins include the contact shadow.

## Character import

The local source collection is `E:/Data/Kenney/Animated Characters Protagonists/`; it is external to the repository. To regenerate the imported character, skin, and locomotion clips:

```sh
python Assets/3D/import-protagonist.py "E:/Data/Kenney/Animated Characters Protagonists"
```

The importer checks for CC0 in the source license and verifies each animation channel's skeleton path against the model. It assigns the adventurer skin, gives the runtime model and mesh game-specific names, removes an unsupported secondary color attribute, and strips duplicate reference meshes, materials, and skins from animation files while retaining animation channels and skeleton paths. The original model, clips, skins, and editable source remain in the external collection. `CharacterAssets` in the client catalog binds the runtime scene and clip handles; see [Runtime](Runtime.md).

To regenerate the market models and textures from the local library, run `python Assets/3D/import-market.py "E:/Data/Kenney"`. The importer checks the source licenses, selects the models, and rewrites their texture references. Visual definitions refer to the scene handles used by authored content. Commercial, industrial, and suburban buildings share a scale of 8.4: door frames approximately 0.27 source units high become about 2.27 units high beside the roughly 1.81-unit player. Car Kit models use a scale of 1.45, giving the sedan a length of roughly 3.7 units.

For other imports, select only needed files, verify their dependencies, proportions against the player, and appearance in game, and include textures, skins, or animations when required. Apply consistent scaling to buildings from the same source, while checking each kit's dimensions against the character. Place assets under `Assets/3D/` by game feature and purpose, using descriptive lowercase, hyphen-separated names and meaningful variant names. Avoid source-library and kit names in runtime asset names. Update references after renaming, record provenance and licensing, and maintain one shared notice rather than copying a license into every folder.

## External Kenney library

`E:/Data/Kenney/` is an external source, not a runtime dependency. Each kit has `License.txt` and previews; most also have `Overview.html` and individual previews. This inventory identifies candidates, not imported or verified game content. Counts are GLB files in the source library.

| Source folder | GLB files | Candidate use |
| --- | ---: | --- |
| Animated Characters Protagonists | 4 | Character variants, separate idle/walk/run animations and PNG skins. |
| Building Kit | 79 | Modular building pieces, borders, doors, windows, and barricades. |
| Car Kit | 50 | Vehicles, including an ambulance, and debris. |
| City Kit - Commercial | 41 | Commercial buildings. |
| City Kit - Industrial | 37 | Industrial buildings. |
| City Kit - Roads | 95 | Roads, bridges, barriers, utility poles, and street props. |
| City Kit - Suburban | 40 | Residential surroundings. |
| Furniture Kit | 140 | Indoor furniture and fixtures. |
| Mini Characters | 43 | Character models and accessories, including mobility and medical aids. |
| Modular Buildings | 108 | Composable building blocks, corners, doors, and windows. |
| Nature Kit | 329 | Outdoor scenery and nature props. |
| Road Block Kit | 317 | Modular roads, paths, and bridges. |

Models are under each kit's `Models/GLB format/` folder except Furniture Kit and Nature Kit, which use `Models/GLTF format/`. Other formats remain in the source. Animated Characters Protagonists also supplies separate animation files under `Animations/GLB format/` and skins under `Skins/`.
