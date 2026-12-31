# Civic Editor field guide

Run from the repository root. Use the existing CARGO_HOME or set it to C:\ExtLib\rust\.cargo if missing. Scene files use .scn.ron and local XYZ transforms. Y points up, east is +X and north is −Z. Angles are degrees. Allow room for the 1.7-unit wide, 1.81-unit tall player plus margin. Merebridge spans X −144 to 200 and Z −104 to 104 outdoors. Vehicle lanes are eight units wide with two-unit sidewalks. Entrances have paired interior exits. Interior instances can share a model at widely separated coordinates.

## Start and inspect

```powershell
cargo build --manifest-path Codes/Cargo.toml --locked -p civic_editor
$editor = 'Codes/target/debug/civic_editor.exe'
$session = 'Codes/target/compose-01'
& $editor --check-layout Assets > Codes/target/compose-before.json
& $editor --agent $session Assets
```

Use a fresh private session directory under an existing parent. The last command keeps a window rendering. In a second shell set the same two variables. Use a project directory for its startup scene or pass the owning .scn.ron. A headless scan prints JSON and exits nonzero for conflicts. Check for an actual report before interpreting failure. Review `issues` by kind, path, other and world center. The live client's response is JSON, including image paths. Never handcraft request files.

```powershell
& $editor send $session list --filter office
& $editor send $session open locations.merebridge
& $editor send $session layout --center -70 0 -4 --span 22
& $editor send $session views --layout --center -70 1 -4 --span 22 --depth 18
& $editor send $session views --focus welcome-8/desk-10 --span 6
```

A scoped layout shows nearby scene keys, source owners, world positions, half axes and issues in an XZ square. The window aspect may show extra context. Slash paths address composed entities. `select PATH` and `measure PATH` use those paths. Measure a visual for local vertex planes and height levels, including model scale. Convert local positions through parents before comparing them. Use `views` for solids and `views --layout` for planning guides. The comparison image shows clean views above annotated front, side, top and orbit views. A focused sheet clips depth to span by default. Use `view --angle 180 15 --center X Y Z --span N --depth D --review --solids false` for a clean reverse view.

## Compose

Open a source by key. Inspect its local IDs and fresh revision. Use `new KEY --revision N` for a new unsaved scene. This example assumes an empty active scene called demo.studio.

```powershell
$s = & $editor send $session inspect | ConvertFrom-Json
$edit = & $editor send $session edit desk --revision $s.revision --check-in demo.studio --place models.furniture.desk --translation 2.6 0 -1.5 --then 'laptop --place models.furniture.laptop --relative-to desk --translation 0 0.77 0' | ConvertFrom-Json
& $editor send $session views --focus desk --span 4
```

Each quoted `--then 'ID FLAGS'` shares the transaction and undo step. Use `--translation X Y Z`, `--rotation-degrees X Y Z`, `--scale X Y Z`, or `--move-by X Y Z`. The one-time `--relative-to ID` uses the anchor's origin and orientation, ignoring scale. `--link KEY` replaces a reference. `--delete` removes the local entity. `extract KEY ID... --revision N` groups local placements in a child. Save the child before its parent.

Use `--new --guide reserve --group aisle --scale 5 2 2` to reserve a volume above its base center with local X length, Y height and Z width. Blue marks reserves, purple marks nonblocking reference volumes, amber marks planning footprints and green arrows show marker Z. Match groups by name. Along and across align local Z to reference X or its perpendicular, within five degrees and five percent of width from center. Permit admits an intended occupant to matching reserves only. Red outlines and crosses identify problems. Physical checks use oriented solid boxes with 0.001 contact tolerance. Planning footprints can represent visual-only objects. A guard compares conflict kind and path pair, so it may miss a worsening existing contact. Inspect visuals even for passing edits.

## Judge contacts

For each warning, identify what the objects do and inspect their actual surfaces. A bounding box can include empty space. Check a front or side view for support and a top view for footprint. Use the orbit view and a reverse angle to check silhouettes from the route people will take.

- Keep convincing decorative intersections such as adjoining rock faces, overlapping leaves and trim seated against a facade. Check for flicker, disconnected parts and implausible cuts.
- Check clearance independently. A decorative plant can still obstruct a doorway. Keep access to seats, entrances, equipment, paths and spawn points. Check both the visible shape and the collision volumes.
- Record intentional contacts and their visual justification. Compare remaining pairs after edits. A clear report alone does not establish a good composition.

## Finish

Undo or redo with `--revision N`. After a timeout, capture error or revision mismatch, inspect again before retrying. Reopening changes revision. Check dirty documents before closing. Save only reviewed edits. Reinspect after changing scenes and use the revision of the document you are saving.

```powershell
& $editor send $session validate
$current = & $editor send $session inspect | ConvertFrom-Json
& $editor send $session save --revision $current.revision
& $editor send $session close
& $editor --validate Assets
& $editor --check-layout Assets > Codes/target/compose-after.json
cargo test --manifest-path Codes/Cargo.toml --locked -p civic_server merebridge_starts_and_all_doors_allow_round_trips
```

Add `--require-clear` to save for a composition with no remaining contacts. Only close a clean session you launched. Check the working diff for unrelated changes, reload and compare the saved composition. For generated layers verify that a rebuild preserves the placement edits. Native editing and review need no Python scripts.
