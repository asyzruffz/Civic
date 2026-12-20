# Assets and sources

[Implementation guides](README.md) · [Runtime](Runtime.md) · [UI library](UI.md) · [Content inventory](../Roadmap/ContentResources.md)

The client, headless server and UI showcase configure the repository's `Assets/` directory as their development asset root. Load paths relative to that directory, for example `Images/Title.png` or `UI/surfaces/raised.png`. This root is distinct from Bevy's conventional lowercase `assets` directory on case-sensitive systems. Packaged applications need their own asset-root configuration. The client enables Bevy features needed for UI, 3D, glTF, and PNG; verify additional requirements when importing other formats.

## Shared scene assets

`CivicClientPlugin` and `CivicServerPlugin` each install [CivicScenePlugin](../../Codes/civic_game/src/scene/mod.rs). The executables provide Bevy's asset plugin and root. For a standalone tool, install `CivicScenePlugin` after `AssetPlugin`. It registers the authored components, the shared scene catalog and Bevy's world serialization support.

The catalog maps `market.row` to [row.scn.ron](../../Assets/Scenes/Market/row.scn.ron), which links two copies of [stall.scn.ron](../../Assets/Scenes/Market/stall.scn.ron) under the names `west` and `east`. Use `SceneCatalog::register` to add keys with asset-root-relative paths. The gameplay sandbox uses its [market layout](../../Codes/civic_game/src/scene/market/layout.rs) for startup.

```rust
use bevy::prelude::*;
use civic_game::scene::{Placement, SceneRequest};

fn add_row(mut commands: Commands) {
    commands.spawn(SceneRequest::new(
        "market.row",
        Placement { x: 0.0, z: -4.6, quarter_turns: 0 },
    ));
}
```

The request entity owns pending handles. During `PreUpdate` the loader follows references, checks the complete placement and replaces the request with either `SceneInstance` or `SceneError`. Inspect the error's `path` and `reason` for failures. Despawn the request to cancel, or despawn a live root to release its hierarchy and handles. Each linked instance owns its own strong handle.

Use `SceneInstance::find(world, root, "west/vendor")` to locate a socket. Spawn a fresh request with `ChildOf(socket)` to place a micro scene relative to that socket. A socket accepts one live attachment. Local `Placement` uses XZ coordinates and quarter turns about +Y. `ScenePose` and `Position` store the composed world coordinates at activation. Each `SolidBox` produces an entity-owned `AreaObstacle` which movement queries alongside the static area geometry. Scene metadata, arrival markers, interaction keys and visual keys are available to the consuming systems.

### Authoring and validation

Use one standalone `SceneInfo` entity per document with the catalog key, `SCENE_VERSION` and a `SceneKind`. A district has positive half-extents and one clear `PlayerSpawn`. A micro scene is reusable below a district or another micro scene. Each placed entity needs a unique `LocalId` and a `Placement`. The [component definitions](../../Codes/civic_game/src/scene/definition.rs) use stable reflected paths. Keep the RON resources map empty.

Call `SceneSchema::serialize` with the source world and the document's entity IDs. For a loaded instance, pass its direct children. Extraction filters runtime components, preserves existing numeric file keys and retains linked scenes as references. Validate catalog references at load time. The resolver bounds a request to 32 levels and 16,384 expanded entities, checks for cycles and verifies character and spawn clearance before activation.

Run `cargo test --manifest-path Codes/Cargo.toml -p civic_game --test scenes` for the [round-trip and instantiation tests](../../Codes/civic_game/tests/scenes.rs). See [scene design](../Design/SceneAssets.md) for the editor, generation and session integration plans.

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

To regenerate the market models and textures from the local library, run `python Assets/3D/import-market.py "E:/Data/Kenney"`. The importer checks the source licenses, selects the models, and rewrites their texture references. `MarketAssets` in the client catalog owns their scene handles. Commercial, industrial, and suburban buildings share a scale of 8.4: door frames approximately 0.27 source units high become about 2.27 units high beside the roughly 1.81-unit player. Car Kit models use a scale of 1.45, giving the sedan a length of roughly 3.7 units.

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
