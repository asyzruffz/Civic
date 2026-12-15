# Reusable client systems

[Architecture](../Design/GameArchitecture.md) · [Walking scene](Walking-sandbox.md) · [Character asset sources](Kenney-3D-assets.md)

The public `civic_client` feature modules run through ECS components and resources. They do not depend on the sandbox or its screen state. `CivicClientPlugin` composes them, while `civic` installs engine plugins and shared simulation.

| Module and plugin | Contract |
| --- | --- |
| `input::PlayerInputPlugin` | Samples keyboard/mouse into `PlayerInput` before fixed updates; suppresses control input while the window is unfocused or a UI control is hovered/pressed. |
| `camera::OrbitCameraPlugin` | `OrbitCamera` stores an explicit target entity and configurable orbit/framing values. `ControlledCamera` selects the camera receiving local input. Cameras follow their own target's shared `Position`; no single-character query is used. |
| `character::CharacterPresentationPlugin` | `spawn_character` creates shared character state and its animated model using a `CharacterAssets` profile. Attach `LocallyControlled { camera }` to route screen-relative input through that camera. `CharacterView` synchronizes simulation position and facing. |
| `animation::AnimationPlaybackPlugin` | `AnimationRig` binds named skeleton descendants to a graph/player, starting at its configured root rather than importer wrappers. `AnimationRequest` selects a node, looping, and fade duration. Unchanged requests retain playback time. |
| `assets::ClientAssetsPlugin` | Owns typed scene, skin, clip, graph, title, and UI handles. Creates handles before the initial screen transition, tracks recursive readiness/failures, and retries failed loads without recreating scene entities. |

The gameplay pause menu is composed separately from scenes. `Screen::is_gameplay` identifies gameplay screens; add future gameplay screens to that predicate. Escape toggles the shared dialog, blocks `PlayerInput` before control mapping, and sets `SimulationPaused` for this local simulation. Resuming or leaving gameplay clears both. Online worlds will need a separate authority-aware policy rather than pausing a shared server from the client.

`ControlSystems` explicitly orders sampling, camera rotation, and character input mapping in `PreUpdate`. Shared movement runs in `FixedUpdate` and produces resolved `Velocity`. `AnimationControlSystems` orders locomotion selection, rig binding, and playback requests in `Update`; Bevy advances/evaluates animation afterward. Character and camera transforms update before transform propagation.

The character adapter selects idle, walk, or run from resolved velocity and run intent. It scales playback rate by actual speed divided by the selected clip's reference speed. The playback system updates the active rate without restarting its clip. The [debug console](Debug-console.md) can tune movement and clip reference speeds in play. Each model owns its player, binding, and playback state; graph and clip assets are shared. The skeleton root and graph belong to the spawned model's rig configuration; spawn a new model when changing skeletons.

`ClientAssets` retains strong handles across scene transitions. `CharacterAssets` describes the player character scene, graph nodes, skeleton root, and scale. The asset catalog contains runtime paths; scene assembly contains none. `AssetStatus` reports initial/retried loading, ready, or failure; the loading screen consumes that status and offers retry/back navigation. Detailed loader errors are logged, while the UI identifies the failed resource. Runtime hot-reload orchestration is outside this loading flow.

Engine asset/render/animation plugins must be installed before the client feature plugins. Camera and character control consume `PlayerInput`, normally supplied by `PlayerInputPlugin`. The [asset importer](../../Assets/3D/import-protagonist.py) validates clip/skeleton compatibility and creates the runtime files; it is separate from runtime loading.

Regression tests cover input suppression, multiple targeted cameras, velocity-based locomotion, independent rig binding across scene wrappers, unchanged-request playback continuity, transitions, and hierarchy cleanup. Runtime checks confirmed the textured protagonist's idle pose and missing-animation recovery through Retry.
