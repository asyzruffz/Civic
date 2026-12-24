# Changelog

[Implementation guides](README.md)

## 0.4.0

**Content projects and careers**

- A project manifest connects the starting scene, gameplay catalogs, character, fonts and interface artwork. The game, editor and showcase use the same [project configuration](Assets.md#asset-root).
- [Alder Market](Runtime.md#careers-at-alder-market) offers supervised placements, repeat jobs, transferable skills and personal quests. The server checks work locations, applies deadlines and settles rewards.
- The [scene editor](SceneEditor.md) supports linked documents, hierarchy editing, component inspection, extraction, preview, validation and saving.
- The editor and game share 3D scene composition, collision footprints and seeded generation. [Live scene edits](Scenes.md#change-an-active-scene) let the server place or replace scenery during a session.
- The [UI showcase](UI.md#run-the-showcase) demonstrates how gameplay panels combine reusable artwork with live text and controls.

## 0.3.0

- Added a local headless server for each single-player session. The client launches it, connects over Lightyear loopback networking, and closes it when returning to the title screen. The loading screen reports startup failures and offers retry.
- Moved movement, collision, interactions, and console commands to the authoritative server. The gameplay menu blocks local input while the server continues running.
- Added market interactions with residents and objects, including dialogue with continue and skip controls. Interact defaults to E and can be rebound in Control settings.
- Added reusable character dialogue UI and gameplay artwork for inventory, careers, districts, jobs, journals, companies, parties, and trade. The UI showcase includes examples of these designs.
- Shared the market layout and collision data between server simulation and client presentation, keeping visible shops, vehicles, obstacles, and terrain aligned.
- Added protocol-version validation, per-session connection keys, and end-to-end coverage for server startup, gameplay requests, and shutdown.

## 0.2.0

- Added a shared settings dialog to the title and pause menus, with General, Control, Graphics, Visual, and Audio tabs. Back and Escape return to the previous menu.
- Added configurable movement and run key bindings, including conflict checks, reserved keys, individual and full resets, and persistence in `settings.json`. The Control tab provides a scrollable bindings list and reports save errors.

## 0.1.0

- Established the Bevy workspace with application composition, shared game simulation, client presentation, and the reusable Civic UI library and showcase.
- Added the title screen, About screen, asset loading and retry flow, gameplay pause menu, and return to title.
- Created the Alder Market walking sandbox with shops, homes, a workshop, market stalls, roads, pedestrian paths, parked vehicles, and a raised landing with a walkable ramp.
- Added camera-relative walking and running, obstacle and terrain handling, a rotating follow camera, and translucent camera obstructions.
- Integrated the player character, skin, and reusable idle, walk, and run animation systems, with animation speed tied to resolved movement.
- Added the gameplay console, debug mode, and movement and animation tuning commands.
- Added the shared UI theme, components, dialogs, fonts, and surface assets, along with asset cataloging, loading, import scripts, and source notices for the 3D content.
