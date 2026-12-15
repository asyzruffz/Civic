# Kenney 3D asset source

The local Kenney library is at `E:\Data\Kenney\`. It is an external source, not part of the repository. Selected runtime files are imported as described below. The kits below are candidates for Civic's urban districts and prototype; counts refer to model files in the source library.

## Available kits

Paths are relative to `E:\Data\Kenney\`. Each kit has a `License.txt` and preview images at its root. Most also have an `Overview.html` and individual previews to help identify models.

| Source folder | GLB models | Useful resources |
| --- | ---: | --- |
| `Animated Characters Protagonists` | 4 | Character body variants; separate GLB animations including idle, walk, and run, plus PNG skins. |
| `Building Kit` | 79 | Modular building pieces, borders, doors, windows, and barricades. |
| `Car Kit` | 50 | Vehicles, including an ambulance, and traffic or vehicle debris. |
| `City Kit - Commercial` | 41 | Commercial buildings for streets and business districts. |
| `City Kit - Industrial` | 37 | Industrial buildings for work and service areas. |
| `City Kit - Roads` | 95 | Roads, bridges, construction barriers, utility poles, and street props. |
| `City Kit - Suburban` | 40 | Residential buildings and suburban surroundings. |
| `Furniture Kit` | 140 | Indoor furniture and fixtures, including beds, benches, cabinets, and bathroom fittings. |
| `Mini Characters` | 43 | Character models and accessories, including mobility and medical aids. |
| `Modular Buildings` | 108 | Composable building blocks, corners, doors, and windows. |
| `Nature Kit` | 329 | Outdoor scenery and nature props, including bridges. |
| `Road Block Kit` | 317 | Modular roads, paths, and bridges. |

Models are under each kit's `Models\GLB format\` folder, except Furniture Kit and Nature Kit, whose `.glb` files are in `Models\GLTF format\`. Other formats remain available in the source. Animated Characters Protagonists also has ten separate files under `Animations\GLB format\` and skins under `Skins\`.

## Import when needed

1. Select only the models needed for the feature, using the source previews and filenames. Organize them under `Assets/3D/` by Civic feature and purpose, without `Kenney` or `Kit` in the directory or asset names.
2. Give imported files descriptive, lowercase, hyphen-separated names that identify their role and distinguish variants, such as `buildings/market-stall.glb` or `vehicles/ambulance.glb`. Resolve collisions in the destination using meaningful feature or variant names rather than source kit names.
3. Include any required textures, skins, and animations, updating references if renaming requires it. Check the selected files' dependencies and appearance after copying; do not assume that character animations or skins work with every model without testing.
4. Maintain one shared license notice for assets from this library, rather than copying a `License.txt` into each asset folder.
5. Load from a path relative to `Assets`, which the game configures as its asset root. The client enables Bevy's 3D, glTF, and PNG support. Verify any additional rendering requirements when a feature uses new models.

## Imported resources

| Runtime resource | Source | Use |
| --- | --- | --- |
| `Assets/3D/characters/player-character.glb` | Animated Characters Protagonists, `Models/GLB format/character-medium.glb` | Player character with the adventurer skin assigned during import. |
| `Assets/3D/characters/textures/adventurer.png` | Animated Characters Protagonists, `Skins/adventurer.png` | Character skin. |
| `Assets/3D/characters/animations/idle.glb` | Animated Characters Protagonists, `Animations/GLB format/idle.glb` | Idle clip, index 1 after the targeting pose. |
| `Assets/3D/characters/animations/walk.glb` | Animated Characters Protagonists, `Animations/GLB format/walk.glb` | Walk clip, index 1 after the targeting pose. |
| `Assets/3D/characters/animations/run.glb` | Animated Characters Protagonists, `Animations/GLB format/run.glb` | Run clip, index 1 after the targeting pose. |

The shared [asset notice](../../Assets/3D/NOTICE.md) records the source and CC0 terms. Reimport with `python Assets/3D/import-protagonist.py "E:/Data/Kenney/Animated Characters Protagonists"`. The script validates the license and each locomotion clip's bone paths against the player model, assigns the skin, and strips unused reference meshes from the animation files. The reusable [client systems](Client-systems.md) load and bind these assets.

## License

The `License.txt` in each listed kit identifies its content as Creative Commons Zero (CC0) and permits personal, educational, and commercial use. Crediting Kenney is appreciated but not required. When the first asset is imported, create one shared notice under `Assets/3D/` identifying the creator, source, and CC0 terms. Recheck the source license on each import and update the shared notice if needed.
