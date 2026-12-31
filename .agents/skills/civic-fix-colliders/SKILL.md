---
name: civic-fix-colliders
description: Fit or repair SolidBox colliders on Civic 3D model scenes using native editor subcommands, mesh measurements, multi-angle overlays and gameplay clearance checks.
---

# Fit Civic scene colliders

Use the native Civic Editor commands below for measurements, edits and visual checks. Find the owning scene and its placements with `rg`. A shared source changes every linked copy. Check for existing edits and preserve the mesh transform, visual key, occlusion bounds, existing IDs and gameplay components.

## Start a session

From the repository root, build with `cargo build --manifest-path Codes/Cargo.toml --locked -p civic_editor`. Launch `Codes/target/debug/civic_editor.exe --agent Codes/target/fit-01 <scene.scn.ron>` as a running process. Choose a fresh session directory under an existing parent. Keep the window rendering while sending commands from a second shell.

```powershell
$editor = 'Codes/target/debug/civic_editor.exe'
$session = 'Codes/target/fit-01'
& $editor send $session inspect
& $editor send $session measure mesh
& $editor send $session views
```

Use the actual visual entity path for `measure`. Use `list --filter chair` and `open models.furniture.chair` to switch sources in the same session. Run `edit --help` for all edit flags.

## Fit and review

Open the returned `review` PNG. Compare clean and overlaid front, side, top and orbit views. Check hidden faces, entrances, overhead clearance and space between supports. An entrance facing negative Z is visible with `view --angle 180 0 --review --solids`. Use `--center X Y Z --span HEIGHT` for close-ups and `--solids false` for the clean image.

Read the measured vertex planes and height ranges. They include visual scale in placement-local coordinates. Calculate center as `(min + max) / 2` and half-size as `(max - min) / 2`. Apply the center once. For a new box cloned from a mesh, use a local offset to retain the mesh placement, rotation and scale. Keep passageways clear for the 1.7-wide, 1.81-tall character.

Approximate the shape with as few solid boxes as practical. Start with a simple fit, merge nearby boxes where the combined volume preserves gameplay, and add boxes only when they make a meaningful difference. Small decorative details and inaccessible surfaces may remain uncovered when this does not affect movement, interactions, support or other gameplay. Avoid filling usable openings or creating obstacles in walkable space. Check representative placements and approaches with the player dimensions, then review the approximation from multiple angles. Record any intentional gaps or simplified coverage.

Fit the main gameplay-relevant body, such as building walls, separately from decorative protrusions. Whole-mesh bounds can include bushes, trim, mirrors or other small attachments, so do not extend a box across empty space merely to reach them. Inspect the visible wall footprint from above and from each side, measure the body separately where possible, and keep the approach to entrances and adjacent paths clear. Leave decorative protrusions uncovered when gameplay permits. Prefer another box when a single rectangular fit would obstruct meaningful empty space.

Resize existing boxes first. Group changes with repeated `--then 'ID FLAGS'` arguments in one undo step. Adapt the IDs and measurements in this example to the actual model.

```powershell
$state = & $editor send $session inspect | ConvertFrom-Json
$edit = & $editor send $session edit seat --revision $state.revision --half-size 0.19 0.05 0.19 --then 'back-rail --translation 0 0.6 -0.15' | ConvertFrom-Json
& $editor send $session views
```

For a mesh whose broad box obscures a gameplay-relevant opening, use `edit mesh --revision $state.revision --remove-box` with `--then 'mesh --add-box --rename leg --offset 0.15 0.18 0.15 --half-size 0.04 0.18 0.04'` for each box needed, choosing unique descriptive IDs. Check that the source actually owns a box before removing it.

Use a capsule for a rounded main body when it improves the fit. Create one with `--add-capsule --radius R --half-segment H --offset X Y Z`. The half segment is the distance from the center to a cap center. Use `--remove-capsule` to remove it. Capsules follow rotation and require uniform scale after parent transforms. Boxes follow the complete composed transform, including rotation and shear. Review the resulting outline from multiple angles and check gameplay clearance.

For a spherical body, use `--add-sphere --radius R --offset X Y Z`. Remove it with `--remove-sphere`. Spheres require uniform scale after parent transforms. The editor's layout checks use conservative bounds for curved shapes, so inspect their outlines and nearby objects before interpreting a reported contact.

Inspect the new comparison image and correct mismatches before saving. Use `undo --revision $edit.revision` to reverse a batch. After a timeout, stale revision or capture failure, inspect the live state before retrying. Confirm the scene and revision still match the reviewed edit.

```powershell
& $editor send $session validate
& $editor send $session save --revision $edit.revision
```

Close only a clean session you launched with `& $editor send $session close`. Check the diff and reload from disk with `& $editor --validate Assets` or the selected project path. For Merebridge buildings or routes run `cargo test --manifest-path Codes/Cargo.toml --locked -p civic_server merebridge_starts_and_all_doors_allow_round_trips`. Report the models changed, review image paths, checks and intentional approximations.

## Placement context and recovery

Civic uses Y up, local XYZ translations, degree rotations and per-axis scales. A slash path in the hierarchy addresses a composed entity. Open the owning scene by key before editing local IDs. `measure` returns per-axis minima, maxima, optional planes and height samples as [Y, minimum X, minimum Z, maximum X, maximum Z]. Check a transformed parent to avoid applying scale twice.

Use `layout --focus PATH --span 8` to inspect nearby volume centers and half axes. Use `views --focus PATH --span 8 --depth 6` to isolate a placement inside a larger composition. Add `--layout` for planning guides instead of solids. Span controls full-window height. Set depth to include the whole object. The editor returns PNG paths with every rendered command. Confirm the images actually show the proposed fit. Where an enclosing volume blocks open storage or leg space, measure separate shelves, rails or supports. Keep touching faces aligned.

For a source edit use `--check-in ROOT_KEY` to reject new conflicting pairs in that parent. Check existing pairs as well. Use `redo --revision N` to replay an undo. Opening a scene changes revision. When you reopen the edited source, inspect its current state before saving. `save --require-clear --revision N` checks the active composition. `--check-layout PATH` reads a saved parent and reports conflicts with a failing exit status. Distinguish intended contact from penetration.

## Local verification

Use the existing CARGO_HOME or set it to C:\ExtLib\rust\.cargo when missing. From Codes, use `cargo fmt --all -- --check` and `cargo test --locked -p civic_editor` for the relevant work. Include other affected crates. For independent endpoint checks build with `cargo build --locked -p civic_headless`, then run `cargo test --locked -p civic_client --test standalone_server -- --ignored`.
