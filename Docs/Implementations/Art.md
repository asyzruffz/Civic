# Artwork and models

[Implementation guides](README.md) · [Manifest roles](Assets.md#manifest-roles) · [Civic UI](UI.md) · [Content inventory](../Roadmap/ContentResources.md)

The project manifest points to the files the client presents. Scene entities select visuals by key. UI code selects images by role. The character definition selects a model and animation clips by file and index. This guide uses the bundled Merebridge project for paths, dimensions and import commands.

## Visual definitions

The client and editor read the same [visual catalog](../../Assets/Scenes/visuals.json). To change how an object looks everywhere it appears, edit the definition for its `VisualKey`. To change one placement, give that entity a different key in the [scene editor](SceneEditor.md#place-and-edit-an-object).

| Behavior | What to supply |
| --- | --- |
| `model` | A root-relative `.glb` or `.gltf` path and a positive scale. The optional scene index defaults to zero. Use offsets for alignment, `ground` for vertical placement and `occluder` for camera fading. |
| `cuboids` | Primitives with position, size and color, or includes pointing to other cuboid definitions. A nonzero `size_from_solid` adds per-axis multiples of the entity's `SolidBox.half_size`. |
| `composite` | A model plus primitives or includes. Use `ground_offset` to lower the group by the solid's half-height. |
| `landing` | A color for the platform and ramp described by the entity's `SceneLanding`. |
| `character` | An optional `preview` model for the editor and an optional root-relative `skin` PNG for both editor and client. The client uses the project’s `character` rig and animations. |

The [bus shelter](../../Assets/Scenes/Models/street/bus-stop.scn.ron) has a visual, four posts and a roof. The camera tests the entire shelter for fading. The character can walk between the posts.

## Runtime resources

Paths below are relative to the sample project's `Assets` directory. Use the [project manifest](../../Assets/project.civic.ron) for the exact role assigned to each file.

| Resource | Location and source |
| --- | --- |
| Title image | `Images/Title.png`. Verify the source rights, editable original and packaging terms before distribution. |
| Fonts | `Fonts/Inter/` contains Regular, Medium, SemiBold and Bold. The [font notice](../../Assets/Fonts/README.md) identifies the source and [SIL Open Font License](../../Assets/Fonts/Inter/OFL.txt). Check glyph coverage for each target language. |
| Widget surfaces | `UI/surfaces/` contains eleven 64 × 64 RGBA textures for base, raised, inset, pressed, primary and secondary states, including pill shapes. |
| Widget icons | `UI/icons/` and `UI/icons-light/` each contain fifteen 64 × 64 PNGs. The UI uses calendar, info, search, check and chevron images. |
| Gameplay art | `UI/gameplay/` contains eight dialogue images, twelve interface pieces and twenty pictograms. |
| Player | `3D/characters/player-character.glb` comes from `character-medium.glb` in Animated Characters Protagonists. The model references `3D/characters/textures/adventurer.png`. The [player definition](../../Assets/Data/player.ron) maps profession IDs to outfits. |
| Locomotion | `3D/characters/animations/` contains `idle.glb`, `walk.glb` and `run.glb`. Clip 1 follows the targeting pose in each file. |
| Merebridge | `3D/buildings/` separates commercial, industrial and residential shells. `architecture/`, `districts/`, `street/`, `freight/`, `furniture/`, `vehicles/` and `nature/` hold the other models under `3D/`. The [3D notice](../../Assets/3D/NOTICE.md) lists the kits. |

## Work equipment

[Equipment definitions](../../Assets/3D/merebridge/equipment.py) build 62 workstations, a shared teal locker model for 24 home counters and 32 portable items from colored cuboids. Each has a [model scene](../../Assets/Scenes/Models/work). Indoor devices use the top of a scaled Kenney desk, counter or table. Outdoor stands supply their own collision boxes. Pickup scenes link the item as `stock`. The client hides that copy after a confirmed pickup. It shows drawn goods in hand, bulky work cargo on the back and reserved supplies and outputs at the workstation. Loose labels, forms, portions and fasteners each have a separate scene, as do the script case and supply trunk.

Gold marks the goal, blue the movable piece, red an obstacle or surplus, and mint a finished step. [Text cues](../../Codes/civic_client/src/work/guidance.rs) show tile numbers, control bindings, values and receipt differences. The close-up uses the board’s axes, preserving the player’s orbit when they step away.

## Gameplay artwork

Keep labels, quantities and behavior in [UI nodes](UI.md#gameplay-artwork). The transparent artwork supplies the frame, highlights, shadows and symbols. The vector sources are [dialogue](../../Assets/UI/art/dialogue.mjs), [system pieces](../../Assets/UI/art/systems.mjs), [pictograms](../../Assets/UI/art/icons.mjs) and [inventory icons](../../Assets/UI/art/inventory.mjs). They share a [palette](../../Assets/UI/art/render.mjs) and [drawing helpers](../../Assets/UI/art/shapes.mjs).

Run the commands from the repository root. Choose the one for the resource you are producing.

| Output | Command |
| --- | --- |
| Widget surfaces | `python Assets/UI/generate-neumorphic.py` |
| Widget icons on Windows | `powershell -NoProfile -ExecutionPolicy Bypass -File Assets/UI/generate-assets.ps1` |
| Gameplay PNGs at twice the logical size | `node Assets/UI/art/render.mjs` |
| Inventory icons only | `node Assets/UI/art/render.mjs --inventory` |
| Editable SVGs alongside the PNGs | `node Assets/UI/art/render.mjs --svg` |

The PNG renderer uses Inkscape. It accepts a custom executable through `INKSCAPE` and otherwise checks the standard Windows installation and the system path.

### Preserve the stretch regions

Use straight edges in the portions that will stretch. Include the contact shadow in the outer transparent margin. The dialogue frame and nameplate have separate nine-slice settings in logical pixels.

| Piece | Width × height | Left | Right | Top | Bottom |
| --- | --- | ---: | ---: | ---: | ---: |
| Dialogue frame | 384 × 216 | 168 | 168 | 106 | 106 |
| Nameplate | 182 × 72 | 54 | 104 | 32 | 39 |

The [slicing helper](../../Codes/civic_ui/src/gameplay.rs) doubles those insets for texture coordinates and caps corner scale at 0.5. Check long speaker names and narrow layouts in the [UI showcase](UI.md#run-the-showcase).

## Character import

The [player definition](../../Assets/Data/player.ron) selects scene 0 at scale 0.48, the skeleton root `Root` and three animation clips. For a different character, specify the appropriate indices and root name. Ensure the animation channels address nodes in that skeleton. The model supplies its own material and texture references.

To reproduce the bundled character, point the [character importer](../../Assets/3D/import-protagonist.py) at the Animated Characters Protagonists source directory. The path below is an example local library location.

```sh
python Assets/3D/import-protagonist.py "E:/Data/Kenney/Animated Characters Protagonists"
```

The importer checks the source license for CC0 and verifies the skeleton path of each animation channel. It assigns the adventurer skin, names the runtime mesh and model, strips the unsupported secondary color attribute and keeps animation files focused on the skeleton and clips by stripping duplicate meshes, materials and skins. The external collection retains the originals.

After import, check the idle pose and foot contact in motion. [Console tuning](Debug-console.md#movement-and-animation) lets you try reference speeds while watching the character.

### Character skins

The [character sheets](../Design/Characters/README.md) show all 72 skins in the idle pose. Each 1024 × 1024 PNG follows the Animated Characters Protagonists UV layout. The head occupies the upper left, the torso and sleeves the lower left, the shoes and hands the upper right, and the trousers the lower right. The front of the shirt sits below the neck opening. The back sits above it.

**NPCs.** Select a `characters.resident.*` or `characters.profession.*` key in the scene editor. Each entry in the [visual catalog](../../Assets/Scenes/visuals.json) pairs a `skin` with the shared preview model. The client and editor copy the material named `skin` for that instance and replace its base color texture. Other materials retain their original settings.

**Player.** The optional `outfits` map in [player.ron](../../Assets/Data/player.ron) uses numeric IDs from [professions.ron](../../Assets/Data/professions.ron). The client applies the active role’s texture to the existing rig. An unmapped role uses the model’s own material.

**Authoring.** Edit the palettes, faces and assignments in [roster.mjs](../../Assets/3D/skins/roster.mjs), the [portrait drawing](../../Assets/3D/skins/faces.mjs) or the [clothing details](../../Assets/3D/skins/outfits.mjs). Run `node Assets/3D/skins/render.mjs` from the repository root with Inkscape on the path or set `INKSCAPE` to its executable. Append `--svg` to write editable vector artwork alongside the PNGs. Keep a new texture’s path in the appropriate catalog. Check the chest, cuffs and back in the idle and walking poses.

### Merebridge models

Run the [scene builder](../../Assets/3D/merebridge/build.py) from the repository root with Python 3 and NumPy. It reads the committed Merebridge and Interiors GLBs. The importer creates each reusable kit model scene once with an initial collision fit. Edit those scenes in [Civic Editor](SceneEditor.md#review-and-edit-through-the-command-line). Rebuilding preserves existing kit model scene files while refreshing the GLBs and visual definitions. Review collider and occlusion bounds again if a model's geometry or visual scale changes. The builder regenerates district geometry scenes, districts, interiors and the city root from the builder and source studies.

```sh
python -B Assets/3D/merebridge/build.py
```

The builder keeps each model’s mesh parts and embedded textures together. Each model has a source scene under `Scenes/Models` with its local scale and collision shape. Use the 1.81-unit player as a scale reference. The commercial, industrial and suburban buildings share a scale of 8.4, making a 0.27-unit source doorway about 2.27 units high. The [Merebridge scale study](../Design/Merebridge/README.md#character-scale) shows the player beside three entrances and gives clearances for walk-through doors. Use the [prop dimensions table](../Design/Merebridge/PropDimensions.csv) for individual furniture, vehicle and outdoor models. For example, the sedan measures about 3.70 units long at 1.45× and the fire engine measures 6.05 at 1.78×.

For another import, select the model and its dependencies, verify the source license and record provenance in the shared notice. Organize files by feature and purpose under `3D/`. Use descriptive lowercase names with hyphens and meaningful variants. Update paths in the appropriate definitions, validate the library and compare model proportions with the character in play.

## External Kenney library

The import scripts read from a separate source collection. Each kit contains `License.txt` and previews. Most also include `Overview.html` and individual previews. The counts below describe GLB files in that collection. The [runtime inventory](#runtime-resources) identifies which resources the game uses.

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

Look under `Models/GLB format/` in each kit. Furniture Kit and Nature Kit use `Models/GLTF format/`. Animated Characters Protagonists also supplies clips in `Animations/GLB format/` and textures in `Skins/`.

### City map

The map uses the geometry of the [Merebridge plan](../Design/Merebridge/World.svg). Export the contents of the `world` group through the water tower circle into an SVG with `viewBox="-144 -104 344 208"`. Render at 1376 × 832 with Inkscape to [atlas.png](../../Assets/UI/gameplay/atlas.png). The client projects X and Z positions from the scene into that rectangle. Indoor positions use the paired street entrance.
