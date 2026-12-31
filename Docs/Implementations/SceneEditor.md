# Scene editor

[Implementation guides](README.md) · [Content projects](Assets.md) · [Scene format](Assets.md#shared-scene-assets) · [Visual definitions](Art.md#visual-definitions)

The editor works with a library of linked scenes. Each file owns its entities and history. A parent scene controls where a linked scene appears. Its source document controls what appears at every placement. Decide which of those you want to change before editing a repeated object.

## Open a project

From the repository root, run the editor with the [configured project](Assets.md#asset-root).

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_editor
```

The editor opens the startup scene. To work on a particular file, pass its path. For example, open the bus shelter in Merebridge with the following command.

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- Assets/Scenes/Models/street/bus-stop.scn.ron
```

You can also pass a project folder or a directory within its scene library. The editor locates the containing manifest and indexes sibling folders so links can cross categories.

To switch projects while the editor is running, save all open changes, choose **Asset folder**, browse to the folder containing the manifest and select **Use folder**. The editor checks the candidate library and startup key before switching. It refreshes previews, visual definitions and fonts even when the new project uses the same filenames. This selection lasts for the editor session.

## Fit a model with several collision boxes

Open the source scene under `Scenes/Models`. Select its local mesh and choose **Separate collision box** in the component menu. This selects a new collision-only entity at the selected placement. Adjust its transform, offset and half-size with **Solids** enabled. Repeat for each distinct part. Keep passageways clear for the 1.7-unit-wide, 1.81-unit-tall character. A single large solid covering the entire model will also block the gaps.

Save the source and place the model by scene reference in a district or furnished room. The model’s boxes follow each instance. Use `OcclusionBounds` on the visual to control camera fading separately.

**Review** (H) hides transform handles and markers and pauses object dragging. Toggle **Solids** in this mode for a wireframe overlay visible through the model. Teal identifies the selected box and orange identifies other boxes. Use **Frame** to fit the current projection.

## Review and edit through the command line

Build the editor from the repository root. Start a visible session with a fresh local directory under an existing parent. Only enable this mode for a directory you control. Anyone with write access there can issue editor commands.

```powershell
cargo build --manifest-path Codes/Cargo.toml --locked -p civic_editor
Codes/target/debug/civic_editor.exe --agent Codes/target/fit Assets/Scenes/Models/furniture/bench.scn.ron
```

In another shell at the repository root, run `send DIR COMMAND` or `--send DIR COMMAND`. The editor reads commands from the session directory and prints JSON responses. Use `--help` after any command to see its arguments.

```powershell
$editor = 'Codes/target/debug/civic_editor.exe'
$session = 'Codes/target/fit'
& $editor send $session --help
& $editor send $session list --filter chair
& $editor send $session open models.furniture.chair
& $editor send $session measure mesh
& $editor send $session views
& $editor send $session select seat
& $editor send $session view --angle -35 15 --review --solids
```

`views` returns a comparison PNG and the full resolution images. Columns show front, side, top and angled views. The first row shows the model and the second adds the boxes. `view --angle YAW PITCH` takes degrees and fits the scene unless you supply a camera frame such as `--center 0 0.45 0 --span 1.5`. Span is the orthographic height of the full window in world units. Use `--review false` to resume direct manipulation and `--solids false` to hide the overlay.

`measure PATH` reads the rendered mesh vertices in the entity's local coordinates, including the model scale and offset. It returns XYZ limits and up to 64 distinct vertex coordinates per axis in `planes`. For meshes with at most 128 distinct vertex heights rounded to 0.001 units, each `levels` row gives `[y, min_x, min_z, max_x, max_z]` for vertices at that height. Check the images to distinguish connected surfaces from gaps between vertices.

Inspect the returned `entities` and `revision` before editing. The following example changes the seat and a rail together, reviews the result and undoes both changes.

```powershell
$scene = & $editor send $session inspect | ConvertFrom-Json
$changed = & $editor send $session edit seat --revision $scene.revision --half-size 0.19 0.05 0.19 --then 'back-rail --translation 0 0.6 -0.15' | ConvertFrom-Json
& $editor send $session views
& $editor send $session undo --revision $changed.revision
```

Each `edit ID` targets a local entity. Open a linked source by key to edit its entities. Supply three numbers per `--translation`, `--rotation-degrees`, `--scale`, `--offset` or `--half-size`. Omitted fields keep their values. Repeat `--then 'ID FLAGS'` to apply additional changes in order as one validated undo step. Each quoted change uses the same edit flags and shares the first change's revision.

Use `--add-collider` to create a separate box at the source placement. The other flags in that change target the new box. For example, `edit mesh --revision 3 --add-collider --rename leg --offset 0.15 0.18 0.15 --half-size 0.04 0.18 0.04` adds a leg. Use `--remove-box` to remove just the existing solid component.

Run `validate` to check the active scene. Supply the latest `--revision` with `save`, `undo`, `redo` and `edit`, for example `save --revision 3`. Saving checks for external changes. A capture failure can follow a successful edit, so inspect the current state before retrying. `close` exits a clean session. JSON responses and images remain in the session directory. Existing integrations can also pass a JSON object as the command argument or use `-` to read one from stdin.

## Place and edit an object

1. Use **Open** or **Ctrl+O** to browse the library. To start a document, choose **New** or **Ctrl+N**, select a folder, enter a unique key and choose **Create**. The editor supplies the `.scn.ron` extension.
2. Filter **Scene assets** by path or key. Click a filename to open it. Click **+** beside it to place a link at the origin of the active scene. For a local object, choose **+ Entity** in **Hierarchy**.
3. Select the mesh in the viewport or its row in **Hierarchy**. Expand the chevrons to inspect the contents of a link. Move the link to reposition this copy. Choose **Open source** to change all copies.
4. Choose **Add component** and pick the behavior you need. Use the scene and visual pickers for references. **Dialogue** stores the speaker, interaction range and lines. **Landing** defines a walkable ramp and platform. An **InteractionPoint** connects the entity to a [contact, work site or board](Assets.md#connect-a-placement-to-the-world).
5. Press **Enter** or leave the inspector to validate and apply pending fields in memory. **Escape** resets pending input. An asterisk marks a document with unsaved changes.

### Viewport and shortcuts

| Task | Controls |
| --- | --- |
| Look around | Right-drag to orbit, middle-drag to pan and scroll to zoom. **Top** switches to plan view and **Orbit** returns to the angled view. |
| Find an object | **Frame** fits the scene. **F** focuses the current selection. |
| Transform | **W** moves along world axes, **E** rotates about world axes and **R** scales along local axes. Drag red for X, green for Y or blue for Z. |
| Move across the ground | Drag the mesh parallel to the ground. **Escape** cancels the drag. |
| Set precise values | **Snap** uses 0.5 units for translation, 15° for rotation and 0.1 for scale. Enter individual XYZ values in the inspector for finer control. |
| Inspect clearance | **Grid** shows the ground grid. **Solids** shows transformed collision boxes and interaction spheres. Each box has a local center offset and half-extents. |
| Edit local entities | **Ctrl+D** duplicates the selection. **Delete** removes it. |
| Review and save | **Ctrl+Z** undoes and **Ctrl+Y** redoes edits in the active document. **Ctrl+S** saves it. **Ctrl+Shift+S** saves all changed documents. |

### Extract a reusable scene

For a group such as a stall, counter and sign, mark the local rows using their hierarchy checkboxes. Choose **Extract**, select a folder and enter a new scene key.

The first marked entity in document order supplies the new origin. The editor preserves the group's relative positions and replaces the selection in the parent with a single link at that origin. Choose **Save all** to write both files. Undoing the extraction in the parent restores its local entities and leaves the new document available in the library.

## Generate and bake a layout

A [generation recipe](Assets.md#generate-placements) assigns candidate scenes to marked locations called pitches. Use it to explore arrangements while keeping paths and existing solids clear.

1. Place local marker entities at the desired positions and orientations. Mark them in **Hierarchy** and choose **Scene → Use marked as pitches**.
2. Select candidate scenes with **G** beside their library entries. Each candidate needs solid geometry to establish its footprint. Adjust its weight with **+** and **−**.
3. Choose **Preview** to evaluate the recipe. **Reroll** changes the seed. Preview uses the runtime's nested scene footprints. Check the generator panel for blocked optional pitches and the status line for errors.
4. Select a marker and choose **Pin** to keep its current choice across rerolls. **Toggle pitch** controls whether an individual marker participates.
5. Save the scene to retain the seed, candidates, weights and pins. Choose **Bake** when you want ordinary editable links. Baking disables the corresponding recipe pitches so each object appears once.

## Validate and save

**Validate** checks the active scene and its links. A coral cube indicates an unresolved visual. Check the inspector message, the entity's visual key, the required components and the referenced model path.

To make a scene playable, include a `PlayerSpawn` locally or through a link. Inspect its clearance with **Solids**, save all changes and choose **Scene → Set as startup scene**. The editor writes the key to the project's `startup` file. The server tests actual spawn clearance when the session starts.

Use the command-line validator to check a complete library without opening the editor. The first command checks the configured project. The second selects the small harbor project explicitly.

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- --validate
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- --validate Codes/fixtures/harbor
```

A successful run lists each scene key and its expanded placement count. Validation checks references, generated placements, required visual components, referenced models and the startup spawn. Follow it with a [play session](Runtime.md#launch-and-packaging) to exercise gameplay relationships and interaction ranges.

The [document store](../../Codes/civic_editor/src/document/) keeps each scene in its own Bevy world. It preserves numeric file keys and links. A clean save leaves the original bytes untouched. Saving edits rewrites RON formatting and can discard comments. The editor verifies a temporary sibling file and checks for external changes before replacing the original.
