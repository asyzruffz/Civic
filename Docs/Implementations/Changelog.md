# Changelog

[Implementation overview](README.md)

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
