---
name: civic-fix-colliders
description: Fit or repair SolidBox colliders on Civic 3D model scenes using live editor measurements, multi-angle overlays and gameplay clearance checks.
---

# Fit Civic scene colliders

Use the native editor for visual review and scene edits. See [the command reference](../../../Docs/Implementations/SceneEditor.md#review-and-edit-through-the-command-line) for request fields and PowerShell examples.

1. Find the owning model scene and check its placements with `rg`. A shared source changes every linked copy. Preserve the mesh transform, visual key, occlusion bounds, existing local IDs and gameplay components when fitting collision. Check for existing edits.
2. From the repository root, build with `cargo build --manifest-path Codes/Cargo.toml --locked -p civic_editor`. Launch `Codes/target/debug/civic_editor.exe --agent Codes/target/fit-01 <scene.scn.ron>` as a running process. Choose a fresh session directory under an existing parent. Keep the window rendering while sending commands from a second shell. Use the same session for related scenes.
3. Run `Codes/target/debug/civic_editor.exe --send Codes/target/fit-01 views`. Open the returned `review` PNG with the image viewer. Compare clean and overlaid views from the front, side, top and orbit. Inspect full resolution images or request a custom angle for hidden surfaces. Check both sides of entrances, overhead clearance and space between supports. An entrance facing negative Z is visible at yaw 180 degrees.
4. Send `{"op":"measure","path":"mesh"}` using the actual visual entity path. Read the returned revision, entities, vertex planes and height ranges. Measurements include visual scale in placement-local coordinates. For each box use center `(min + max) / 2` and half-size `(max - min) / 2`. Apply the center once, as a local offset or as a separate collider's translation with zero offset. Cloned boxes inherit the source placement. Preserve its axes and scale, especially for rotated models.
5. Submit related changes in one `edit` batch with the current revision. Resize existing boxes first. When replacing a mesh's broad box with parts, use `remove_box` on that mesh and `add_collider` with descriptive `rename` values for the new parts. Prefer simple structural volumes. Leave usable recesses and openings clear. Check the 1.7-wide, 1.81-tall character against paths and door approaches.
6. Capture and inspect `views` again. Compare silhouettes, exposed corners and empty space across the paired images. Correct mismatches before saving. If a capture times out or the revision changes, inspect the live state before retrying. Send `validate`, then `save` with the latest revision. Close only a clean session you launched. Check the diff and reload from disk with `Codes/target/debug/civic_editor.exe --validate Assets` or the selected project path.
7. For Merebridge buildings or routes, run `cargo test --manifest-path Codes/Cargo.toml --locked -p civic_server merebridge_starts_and_all_doors_allow_round_trips`. Report the models changed, review image paths, checks and any intentional approximations. The kit importer preserves existing model scene files.
