# Game runtime

[Implementation guides](README.md) · [Architecture](../Design/GameArchitecture.md) · [Assets](Assets.md)

From the repository root, run:

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic
```

The Rust 2024 workspace uses Bevy and contains `civic`, `civic_game`, `civic_client`, and `civic_ui`. `civic` composes Bevy's default plugins, keyboard tab navigation, `CivicUiPlugin`, `SimulationPlugin`, and `CivicClientPlugin`. It configures `Assets/` as the development asset root and a 1440 × 900 window with a 960 × 640 minimum. The package version is passed to the client plugin. The [architecture design](../Design/GameArchitecture.md) distinguishes existing code from proposed systems, including a future dedicated server.

## Application flow

The title screen displays `Assets/Images/Title.png`, the package version, and menu actions using [Civic UI](UI.md). Play enters a loading state and then the sandbox. About shows a description, version, copyright, and website, support, privacy, and terms links; Back returns to the main menu. Those links use the configured destinations and open through the default browser. Settings on the title screen currently opens About as a placeholder. Quit exits. There is no Continue action or save loading. Game metadata is in `civic_client/src/app_info.rs`.

`ClientAssetsPlugin` creates strong handles before the initial screen transition and tracks `AssetStatus` for required UI, title, character, skin, and animation assets, including recursive dependencies. The loading screen waits for readiness, shows a failure message, and offers Retry and Back; detailed errors are logged. Retry requests the assets again. The catalog in `civic_client/src/assets/catalog.rs` owns paths and the character scene, graph nodes, skeleton root, and scale. Assets persist across scene transitions; runtime hot-reload orchestration is not part of this flow. See [Assets](Assets.md) for the runtime files and source.

## Sandbox and controls

Each Play session starts a fresh character at the center of a lit 20 × 20 area with low boundaries and paving. The scene contains a player, ground, directional light, and a following camera. On leaving, scene roots and descendants are despawned and focus is cleared. There are no saves, networking, objectives, or gameplay interactions in this slice.

| Input | Action |
| --- | --- |
| WASD | Walk relative to the camera's horizontal view. |
| Shift + WASD | Run. |
| Middle-mouse drag | Rotate the elevated camera horizontally around the character. |
| Escape | Open or close the gameplay pause menu. |
| Backquote | Open or close the [gameplay console](Debug-console.md). |

The pause dialog contains Resume, Settings, Return to Menu, and Quit. Settings is disabled until a settings screen exists. Pausing blocks local controls and pauses local movement simulation. It does not define pause behavior for a future shared online world. `Screen::is_gameplay` identifies screens that use the shared pause menu; include future gameplay screens in that predicate. The console blocks local movement and camera input while open without pausing simulation. Losing window focus or interacting with UI also suppresses gameplay input.

## Simulation and presentation

`civic_game` owns `Character`, `Position`, `MoveIntent`, `RunIntent`, `Velocity`, `MovementSettings`, `SimulationPaused`, and `WalkingArea`. Character components are required together. `SimulationPlugin` runs movement in `FixedUpdate`: it clamps diagonal input, applies walking or running speed, bounds the character center by the area minus its radius, and computes velocity after constraints. Pausing sets velocity to zero. Default walk/run speeds are 3.5/6.0 world units per second. Both scene boundaries and movement limits use `WalkingArea`.

Reusable `civic_client` modules separate device input, camera, character presentation, animation, and asset handling from the sandbox scene:

| Module | Responsibility |
| --- | --- |
| `input` | `PlayerInputPlugin` samples devices into `PlayerInput`, suppressing gameplay input when unfocused, blocked by the pause menu or console, or interacting with UI. |
| `camera` | `OrbitCamera` follows an explicit `Position` target and stores framing and rotation settings. `ControlledCamera` receives local orbit input. |
| `character` | `spawn_character` combines game components with a model using `CharacterAssets`; `LocallyControlled` associates a character with its camera. Presentation copies position and faces resolved velocity. |
| `animation` | `AnimationRig` binds named skeleton descendants to a graph and player from the configured root. `AnimationRequest` selects a clip, repeat mode, fade, and speed. Each model owns its playback state while graph and clip assets are shared. |
| `assets` | `ClientAssets` owns typed handles and `CharacterAssets`; the loading status and retry flow are described above. |

`ControlSystems` orders input sampling, camera rotation, and camera-relative movement mapping in `PreUpdate`. Simulation runs at a fixed rate; animation selection, rig binding, and playback requests run in ordered `Update` sets. Character and camera transforms update before transform propagation. Install Bevy asset, rendering, and animation plugins before the client plugins; the client executable does this through `DefaultPlugins`.

The character adapter selects idle, walk, or run from actual velocity and run intent. At a boundary, zero velocity selects idle. Playback rate is actual speed divided by the clip's reference speed; the defaults are 2.0 for walking and 6.0 for running. Adjust movement and reference speeds through the [console](Debug-console.md). The active rate changes without restarting the clip. The character uses the adventurer skin and compatible idle, walk, and run clips; the asset importer checks skeleton paths.

## Verification

Use `cargo fmt --manifest-path Codes/Cargo.toml --all -- --check`, `cargo check --manifest-path Codes/Cargo.toml --workspace --all-targets`, and `cargo test --manifest-path Codes/Cargo.toml --workspace --all-targets`. Tests cover movement speed and boundaries, pause, input suppression, camera targets, animation binding/playback, console commands, and UI behavior. The sandbox has been checked for scene entry, character/texture rendering, repeat entry, and return to title. Physical middle-mouse dragging and extended movement at different display frame rates remain to be playtested.
