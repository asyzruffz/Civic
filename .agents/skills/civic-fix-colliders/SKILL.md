---
name: civic-fix-colliders
description: Fit or repair SolidBox colliders on Civic 3D model scenes using native editor subcommands, mesh measurements, multi-angle overlays and gameplay clearance checks.
---

# Fit Civic scene colliders

Use the [Civic Editor commands](../../../Docs/Implementations/SceneEditor.md#review-and-edit-through-the-command-line) for measurements, edits and visual checks. Find the owning scene and its placements with `rg`. A shared source changes every linked copy. Check for existing edits and preserve the mesh transform, visual key, occlusion bounds, existing IDs and gameplay components.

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

Resize existing boxes first. Group changes with repeated `--then 'ID FLAGS'` arguments in one undo step. Adapt the IDs and measurements in this example to the actual model.

```powershell
$state = & $editor send $session inspect | ConvertFrom-Json
$edit = & $editor send $session edit seat --revision $state.revision --half-size 0.19 0.05 0.19 --then 'back-rail --translation 0 0.6 -0.15' | ConvertFrom-Json
& $editor send $session views
```

For a mesh whose broad box obscures openings, use `edit mesh --revision $state.revision --remove-box` with one `--then 'mesh --add-collider --rename leg --offset 0.15 0.18 0.15 --half-size 0.04 0.18 0.04'` per measured part, choosing unique descriptive IDs. Check that the source actually owns a box before removing it.

Inspect the new comparison image and correct mismatches before saving. Use `undo --revision $edit.revision` to reverse a batch. After a timeout, stale revision or capture failure, inspect the live state before retrying. Confirm the scene and revision still match the reviewed edit.

```powershell
& $editor send $session validate
& $editor send $session save --revision $edit.revision
```

Close only a clean session you launched with `& $editor send $session close`. Check the diff and reload from disk with `& $editor --validate Assets` or the selected project path. For Merebridge buildings or routes run `cargo test --manifest-path Codes/Cargo.toml --locked -p civic_server merebridge_starts_and_all_doors_allow_round_trips`. Report the models changed, review image paths, checks and intentional approximations.
