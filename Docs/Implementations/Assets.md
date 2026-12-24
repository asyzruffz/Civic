# Assets and sources

[Implementation guides](README.md) · [Runtime](Runtime.md) · [UI library](UI.md) · [Content inventory](../Roadmap/ContentResources.md)

## Gameplay data and quest scenes

The [market root](../../Assets/Scenes/Locations/market.scn.ron) links [locations.market.quests](../../Assets/Scenes/Locations/Market/quests.scn.ron). This layer places the work sites and references individual character scenes for Lina, Ren, Noor and Tao. Mara, Alex and the market display use interaction points on their existing scenes. Edit placements in the scene editor. The interaction key joins each entity to the shared gameplay catalog.

| Asset | Contents |
| --- | --- |
| [market.ron](../../Assets/Data/market.ron) | Location, contacts, dialogue, site instructions, time budget, XP thresholds and story bonus |
| [professions.ron](../../Assets/Data/professions.ron) | Profession IDs, predecessors, requester keys, ordered work sites, placements, job briefs, responses, equipment and skills |
| [stories.ron](../../Assets/Data/stories.ron) | Personal story IDs, goals, required handoffs, alternate paths and outcomes |

[GameDataPlugin](../../Codes/civic_game/src/data/mod.rs) loads the shared definitions and includes them in session content agreement. Profession, story and target IDs are independent unsigned integers. Keep IDs stable when changing names or reordering records. The career list and job offers use ascending ID order within each group.

- Set `starter` to the single stage-zero profession. The first XP threshold is zero. Each later stage has a higher threshold and links to professions in the preceding stage.
- Give the board, contacts and sites separate interaction keys. Match the board and each contact and site to one `InteractionPoint` in the configured career location. The server validates the anchors before spawning the character.
- With three skill slots, give each profession a route of 1 to 61 sites with distinct adjacent stops, 2 to 255 response pairs, and one skill for each of the two practice milestones. A target defines the label, shortcut and support for paired requests.
- Configure practice milestones, slot count, training, base pay, stage increments, compact kit and quality bonuses in `balance`. The three practice milestones must increase. Full work earns base pay plus the stage increment times the stage. Partial work halves pay and reputation and gives half practice for an unlocked profession. The turn counter supports routes satisfying `4 × stops + 3 × slots ≤ 255`.
- Give each story a nonempty list of profession IDs. Optional `alternatives` maps a zero-based step index to another profession. Every choice must connect to every choice at the preceding step.
- Set the profession icon to the suffix of an `art.icons.*` entry. The UI resolves this key independently of the profession name.

## Asset root

The client, server, editor and UI showcase read `civic.ron` beside the executable. Debug builds fall back to [the workspace configuration](../../Codes/civic.ron). Packaged release builds default to the adjacent `Assets` directory. The `asset_root` path can be absolute or relative to the configuration file. The client passes its resolved root to the local server with `--asset-root`.

Each project has one `*.civic.ron` manifest directly inside the root. The [sample manifest](../../Assets/project.civic.ron) maps roles to relative paths with forward slashes. Move a file by changing its entry and any references inside other authored assets. Use `(asset_root: "my-project")` in `civic.ron` to select a sibling folder named `my-project`. Restart the game after editing the config. The [harbor fixture](../../Codes/fixtures/harbor/demo.civic.ron) illustrates a minimal headless project.

| Manifest role | Consumer |
| --- | --- |
| `scenes`, `startup` | Scene directory and text file containing the starting scene key |
| `rules`, `professions`, `stories` | Shared gameplay catalogs |
| `visuals` | Client and editor visual definitions, including optional glTF scene indices |
| `title`, `character` | Title image and [character definition](../../Assets/Data/player.ron) with model, scale, skeleton root and indexed animation clips |
| `font.*`, `ui.*`, `art.*` | UI fonts, widget images, dialogue, gameplay surfaces and icons |

The editor's **Asset folder** dialog selects a project for the current session. Switching or reloading a folder rebuilds the scene library, visual definitions and fonts with fresh Bevy asset handles. Save pending changes first.

## Shared scene assets

`CivicClientPlugin` and `CivicServerPlugin` install [CivicScenePlugin](../../Codes/civic_game/src/scene/mod.rs) after Bevy's asset plugin. The editor uses `SceneSchemaPlugin` to share component registration, serialization and validation with the game.

[SceneCatalog](../../Codes/civic_game/src/scene/catalog.rs) discovers `.scn.ron` files under the configured scene directory at startup. Each `SceneInfo.key` identifies a scene independently of its file path. Keys must be unique. The [startup key](../../Assets/Scenes/default-location.txt) selects the session root for both client and server. In-memory sources may supply a populated catalog before installing the plugin.

[The market](../../Assets/Scenes/Locations/market.scn.ron) links groups under `Locations/Market/`. These place reusable entities from categories including `Props/`, `Characters/`, `Vehicles/` and `Terrain/`. The [perimeter](../../Assets/Scenes/Locations/Market/perimeter.scn.ron) uses four ordinary `SolidBox` colliders. Their inner faces define the walking area. A scene with open edges allows movement through those edges.

The client and editor read [visual definitions](../../Assets/Scenes/visuals.json) at runtime. Model paths are relative to the asset root. The `cuboids` behavior uses position, size and color. A primitive can add per-axis multiples of its entity’s `SolidBox.half_size` with `size_from_solid`. The `composite` behavior combines cuboids and a model and can use `ground_offset` to place them at the bottom of a collision box. Cuboid definitions can include other cuboid definitions. The `character` behavior supports a preview model in the editor.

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

Use one metadata entity per document with a unique `SceneInfo.key` and `version: 1`. It can also carry a `SceneGenerator`. Each placed entity needs a unique `LocalId` and a `Placement`. Keep the RON resources map empty. Any number of entities may have `PlayerSpawn`. The server calls `select_scene_spawn` to choose a spawn clear of solids and other characters. Place spawn points on the intended side of perimeter walls. Startup requires a clear spawn.

Call `SceneSchema::serialize` with the source world and the document's entity IDs. For a loaded instance, pass its direct children. Extraction filters runtime components, preserves existing numeric file keys and retains linked scenes as references. Validate catalog references at load time. The resolver bounds a request to 32 levels and 16,384 expanded entities, checks for cycles before activation.

Run `cargo test --manifest-path Codes/Cargo.toml -p civic_game --test scenes` for the [round-trip and instantiation tests](../../Codes/civic_game/tests/scenes.rs). See [scene design](../Design/SceneAssets.md) for generation and session integration plans.

## Scene editor

Run the [editor](../../Codes/civic_editor/src/main.rs) from the repository root. The first command opens the market row. The second checks every scene under `Assets/Scenes` without opening a window.

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- Assets/Scenes/Locations/Market/row.scn.ron
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- --validate
```

Without arguments the editor opens the startup scene. A scene file or directory under another project's scene directory selects its asset root and indexes sibling categories for cross-folder links. **Asset folder** changes projects at runtime. **Use folder** applies the displayed folder or the entered path. The editor checks the new library before switching. The command-line validator also checks referenced visual keys, required components and model files.

Choose **New** or **Ctrl+N**, select a folder and enter a unique scene key. **Create** starts an empty scene. **Open** or **Ctrl+O** browses the library. **Scene → Set as startup scene** writes the saved scene key to the configured `startup` file. Give the scene a player spawn before choosing it as the starting location.

Browse **Scene assets** by folder and file name. Filter by path or scene key. Click a file to open its document or **+** to place a linked copy at the origin. Select a mesh or a **Hierarchy** row. Use the chevrons to expand linked entities and choose **Open source** to edit the shared document. Edits appear in every linked copy. Each file has its own undo history and unsaved changes.

Use **+ Entity** to place a local entity and **Add component** to attach a visual, solid box, scene reference, socket, spawn, dialogue, interaction key or landing. Use the scene and visual pickers for references. **Dialogue** stores the speaker, range and lines used in game. **Landing** defines the walkable platform and ramp. Leaving the inspector or pressing **Enter** validates pending fields and updates the in-memory scene. **Save** writes that scene to disk.

To extract entities, mark local rows using the checkboxes in the hierarchy and choose **Extract**. Enter a new scene key and choose a folder. The editor places the new scene origin at the first selected entity, moves the selected entities into the new document, and replaces them with one linked placement. Choose **Save all** to write both documents. Undo restores the parent entities while the new document remains available in the library.

For procedural placement, create local marker entities at the desired pitch transforms, mark them in the hierarchy and choose **Scene → Use marked as pitches**. Use **G** beside library scenes to select candidates; candidates need solid geometry for their footprints. Adjust their weights, then choose **Preview** or **Reroll**. Preview uses the same generator graph and nested generated footprints as the runtime. Select a pitch marker and choose **Pin** to keep its current choice across rerolls. The recipe, seed, candidate weights and pins are saved in the scene. **Bake** adds ordinary scene links and disables their recipe pitches; **Toggle pitch** changes the selected pitch's enabled state. Existing scene solids reserve space during preview. The status line reports errors and blocked optional pitches are listed in the generator controls.

| Task | Controls |
| --- | --- |
| Inspect the scene | Right-drag to orbit, middle-drag to pan, scroll to zoom. **Top** switches to plan view. **Frame** fits the scene and **F** focuses the selection. |
| Transform an entity | **W** moves along world axes, **E** rotates about world axes and **R** scales along local axes. Drag the red X, green Y or blue Z handle. Dragging the mesh moves it parallel to the ground. **Esc** cancels a drag. |
| Snap | **Snap** uses 0.5 units for movement, 15° for rotation and 0.1 for scale. Enter individual XYZ values in the inspector for precise adjustments. |
| Inspect collision | **Solids** shows transformed boxes and interaction spheres. Each box uses an XYZ center offset and XYZ half-extents in local coordinates. |
| Edit components | Use **+ Entity**, the component buttons and inspector fields. **Enter** applies fields and **Esc** resets pending input. **Ctrl+D** duplicates and **Delete** removes a local entity. |
| Review changes | **Grid** and **Solids** toggle overlays. **Validate** checks the active scene and its links. **Ctrl+Z** and **Ctrl+Y** undo and redo. |
| Save | **Ctrl+S** saves the active file. An asterisk marks each changed file. **Ctrl+Shift+S** saves every changed file. |

The [visual resolver](../../Codes/civic_client/src/scene/visuals/mod.rs) attaches presentation to each authored entity. The inspector shows diagnostics for unresolved visuals, which appear as coral cubes in the viewport.

The [document store](../../Codes/civic_editor/src/document/mod.rs) keeps authored entities in isolated Bevy worlds. Saving preserves existing numeric keys and linked references. A clean save leaves the original bytes untouched. An edited file uses Bevy's RON formatting, which can discard comments. The editor verifies a temporary sibling file and checks for external edits before replacing the original.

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
