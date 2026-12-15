# First iteration: walking sandbox

[Roadmap](GeneralRoadmap.md) · [Development systems](DevelopmentSystems.md) · [Later online prototype](../Design/Prototype.md) · [Title screen](../Implementations/Title-screen.md)

## Goal and scope

Deliver a small, single-player sandbox that opens from the title screen and lets a player walk a character around a bounded area. This is an initial iteration before the larger online prototype, not a replacement for its design or acceptance checks. It establishes a playable route through the existing application while leaving room to extend the world and player controls in later iterations.

Include one small 3D area, one visible player character, keyboard and mouse controls, and a rotatable camera that keeps the character and surrounding space visible. Use simple placeholder geometry or suitable imported assets; a finished district and polished art are not prerequisites. Keep the area traversable and its edges clear, with boundaries that prevent the character from leaving the playable space. Show the controls to the player.

Do not include multiplayer, accounts, persistence or save loading, quests, jobs, progression, interactions, NPCs, economy, or a gameplay loop in this iteration. Continue remains unavailable until save loading exists.

## Camera, controls, and interface

- Use a raised, angled top-down view inspired by the Harvest Moon series, rendered in 3D. Follow the player and frame enough of the surrounding area for comfortable navigation. Allow the player to rotate the view around the character while maintaining the elevated angle and keeping the character visible.
- Take the keyboard and mouse control conventions of [Stardew Valley](https://stardewvalleywiki.com/Controls) as the reference: WASD moves the character and the mouse operates interface controls. Movement directions are relative to the screen and follow the camera's orientation. Reserve left and right click for future tool and interaction actions rather than inventing those actions for this sandbox.
- As an initial camera control, drag with the middle mouse button to rotate horizontally. Display this binding alongside WASD and the return-to-title control; tune its sensitivity and direction during playtesting. Camera rotation is an addition for the 3D view, not a Stardew Valley control.
- Use `civic_ui` components, assets, and styling for the HUD and menus, following the [UI showcase and implementation](../Implementations/Civic-UI.md). Keep the HUD minimal: controls and a return action are sufficient for this iteration.

## Crate boundaries

Follow the [game systems architecture](../Design/GameArchitecture.md): introduce `civic_game` for reusable world, character, and movement simulation, and `civic_client` for input, camera, presentation, screens, and HUD. The sandbox is the first playable slice of these systems. Keep `civic` as the application composition root and `civic_ui` as the reusable interface library.

## Implementation plan

- [x] Connect Play on the title screen to the sandbox. Starting play must not create or modify a save.
- [x] Introduce `civic_game` and feature plugins, and extend `civic_client` for gameplay presentation. `civic` composes the application; the title screen and UI showcase already live in their respective libraries.
- [x] Add application states and scene setup/cleanup so title-screen UI is removed when the sandbox opens and sandbox entities belong to the sandbox state. Provide a way to return to the title screen and start again without duplicated entities.
- [x] Build a small, lit 3D ground area with visible boundaries, a player spawn point, and the elevated following camera. Implement horizontal rotation around the player and tune framing for visibility.
- [x] Implement camera-relative WASD movement on the ground plane, with consistent speed across frame rates and diagonal directions. Stop on release and keep the player within the playable area. Orient the character in the direction of movement if the chosen representation makes facing visible.
- [x] Add minimal on-screen control guidance and a return-to-title action using `civic_ui`. Support mouse activation and preserve usable keyboard navigation. Prevent UI interaction from triggering camera or movement input.
- [x] Enable the Bevy rendering features needed for the selected scene and assets. If importing models, follow the [3D asset guidance](../Implementations/Kenney-3D-assets.md), including dependencies and license notices; placeholders are acceptable.
- [x] Verify the end-to-end flow and update implementation notes to reflect the actual controls, assets, and title-screen behavior. Leave broader prototype checklist items unchecked until their full acceptance criteria are met.

Implementation notes: [walking sandbox](../Implementations/Walking-sandbox.md). Automated checks cover movement speed, bounds, rotated input, focus/UI suppression, and mouse-driven rotation. The running client was checked for scene entry, character/texture rendering, repeat entry, Escape, and the return button. Physical middle-mouse dragging and extended movement at different display frame rates still need a manual playtest.

## Acceptance checks

- Launch the game using the documented command. Play opens the sandbox; Continue remains unavailable.
- The title UI disappears and a visible character appears on a lit ground area with the camera showing enough space to navigate.
- WASD moves the character in the displayed screen-relative directions before and after camera rotation; movement stops on release, diagonal movement is not faster, and movement remains consistent at different frame rates.
- Middle-mouse dragging rotates the elevated camera around the player. The character remains visible and the ground remains readable during movement and rotation.
- The character stays inside the visible area, including at corners.
- The HUD matches the shared UI style, displays the controls, and its return action works with mouse and keyboard without also moving the character or rotating the camera.
- Return to the title screen and play again. The menu and sandbox each appear once, movement still works, and no save is created or changed.
- The sandbox works without a network connection and has no gameplay objectives or multiplayer dependencies.
- Movement and bounds run independently of input devices, camera, rendering, and UI. Client controls supply movement intent to shared simulation; `civic` composes the library plugins.

## Follow-on work

Use feedback on movement, camera, scale, and scene readability to guide subsequent iterations. Add interactions, world content, persistence, and online systems incrementally toward the [online prototype](../Design/Prototype.md), with their own scope and checks.
