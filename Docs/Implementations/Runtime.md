# Game runtime

[Implementation guides](README.md) · [Architecture](../Design/GameArchitecture.md) · [Assets](Assets.md)

From the repository root, run:

```sh
cargo build --manifest-path Codes/Cargo.toml -p civic_headless
cargo run --manifest-path Codes/Cargo.toml -p civic
```

The Rust 2024 workspace uses Bevy and Lightyear. `civic` composes the client and UI plugins and starts the `civic_headless` executable from the same directory for each session. Build both executables for the selected profile and keep them together when distributing the game. The client uses the [configured asset root](Assets.md#asset-root) and a 1440 × 900 window with a 960 × 640 minimum. The package version is passed to the client plugin.

To check interoperability with independently selected Cargo features, build the server separately and run the standalone client test (PowerShell):

```powershell
cargo build --manifest-path Codes/Cargo.toml -p civic_headless
$env:CIVIC_HEADLESS_TEST_BINARY = (Resolve-Path Codes/target/debug/civic_headless.exe).Path
cargo test --manifest-path Codes/Cargo.toml -p civic_client --test standalone_server -- --ignored
```

## Application flow

The title screen displays `Assets/Images/Title.png`, the package version, and menu actions using [Civic UI](UI.md). Play enters a loading state and then the sandbox. About shows a description, version, copyright, and website, support, privacy, and terms links; Back returns to the main menu. Those links use the configured destinations and open through the default browser. Settings opens a shared modal with General, Control, Graphics, Visual, and Audio tabs. Back or Escape closes it and restores focus to the opening menu. Quit exits. Game metadata is in `civic_client/src/app_info.rs`.

The Control tab changes the movement and run key bindings. The bindings list scrolls independently of the fixed message and Reset all footer. Select a key and press a replacement; Escape cancels the change. Keys already assigned to another action are rejected. Escape, Tab, Enter, Space, and Backquote are reserved for menu navigation and the console. Each row can restore its default when its default keys are available; Reset all restores every default, including both Shift keys for running. Changes apply immediately and are saved in `settings.json` beside the executable. If saving fails, the panel reports the error and the change remains active for the session. Invalid saved bindings fall back to defaults.

`ClientAssetsPlugin` creates strong handles before the initial screen transition and tracks `AssetStatus` for required UI, title, character, animation, and market assets, including recursive dependencies. The loading screen waits for assets and server state, shows a failure message, and offers Retry and Back. The client starts the server with a per-session key and connects over loopback. Returning to the title closes the session and stops the server. The catalog in `civic_client/src/assets/catalog.rs` owns the asset paths and character scene, graph nodes, skeleton root, and scale. Assets persist across scene transitions. See [Assets](Assets.md) for the runtime files and source.

## Sandbox and controls

Each Play session starts a fresh character in a lit 76 × 76 market area. Paving, shopfronts, vendor stalls, trees, benches, and lamps frame a central walkway leading to a raised landing and ramp. An inner sidewalk connects the courtyard to building entrances; paths between buildings join the outer sidewalk and the perimeter road's crossings. Parked cars line the road. The ground layout combines roads, paving, and tiles into non-overlapping surfaces with a cutout for the ramp. Building and vehicle footprints, solid props, and landing rails constrain movement. Buildings obstructing the controlled camera become translucent until the view clears. On leaving, scene roots and descendants are despawned, terrain and obstacles are cleared, the area resets, and focus is cleared.

| Input | Action |
| --- | --- |
| WASD | Walk relative to the camera's horizontal view; configurable in Control settings. |
| Shift + WASD | Run; configurable in Control settings. |
| Middle-mouse drag | Rotate the elevated camera horizontally around the character. |
| Escape | Open or close the gameplay pause menu. |
| Backquote | Open or close the [gameplay console](Debug-console.md). |

The gameplay menu contains Resume, Settings, Return to Menu, and Quit. Settings opens the shared modal over the menu; closing it returns to the menu. The menu blocks local gameplay input while the server continues running. The settings modal and console also block movement and camera input while open. Losing window focus or interacting with UI also suppresses gameplay input.

## Simulation and presentation

`civic_game` owns `Character`, `Position`, `MoveIntent`, `RunIntent`, `Velocity`, `MovementSettings`, `CharacterCollision`, `AreaObstacles`, and `Terrain`. The server runs `MovementPlugin` in `FixedUpdate`. Character positions are 3D coordinates at the feet. WASD sets the walking direction. Terrain, gravity and contact with solids determine elevation. Default walking and running speeds are 3.5 and 6.0 world units per second.

Movement sweeps an upright 1.81-unit character box along its 3D displacement and slides on contact. The same collision test checks spawn clearance against rotated and scaled solids. Characters can pass below a high obstacle, land on top of it and walk off. Interaction range uses 3D distance.

Protocol v7 sends XYZ direction samples, positions, resolved velocities and revisioned scene snapshots. Build the client and server together when changing this schema.

The server loads `locations.market` from the scene catalog. Its scene entities provide collision boxes, the landing and dialogue. Enabled generation recipes expand during scene loading, including in linked and dynamically loaded scenes. The server selects a clear authored spawn and announces readiness after activation. The client loads the same root in client mode and checks the catalog fingerprint and server's generated choices. For live additions, collision-footprint proxies remain visible while presentation assets load. Loading reports errors and supports retry. Returning to the title releases the scene hierarchy.

Reusable `civic_client` modules separate device input, camera, character presentation, animation, and asset handling from the sandbox scene:

| Module | Responsibility |
| --- | --- |
| `input` | `PlayerInputPlugin` samples devices into `PlayerInput`, suppressing gameplay input when unfocused, blocked by the pause menu or console, or interacting with UI. |
| `camera` | `OrbitCamera` follows an explicit `Position` target in 3D and stores framing and rotation settings. `ControlledCamera` receives local orbit input; tagged scenery blocking its view uses translucent materials. |
| `character` | `spawn_character` combines game components with a model using `CharacterAssets`; `LocallyControlled` associates a character with its camera. Presentation follows the authoritative XYZ position and faces in the direction of travel. |
| `animation` | `AnimationRig` binds named skeleton descendants to a graph and player from the configured root. `AnimationRequest` selects a clip, repeat mode, fade, and speed. Each model owns its playback state while graph and clip assets are shared. |
| `assets` | `ClientAssets` owns typed handles and `CharacterAssets`; the loading status and retry flow are described above. |

`ControlSystems` orders input sampling, camera rotation, and camera-relative movement mapping in `PreUpdate`. Simulation runs at a fixed rate; animation selection, rig binding, and playback requests run in ordered `Update` sets. Character and camera transforms update before transform propagation. Install Bevy asset, rendering, and animation plugins before the client plugins; the client executable does this through `DefaultPlugins`.

The server input module validates and retains movement samples until the fixed movement tick, expiring stale input. Discrete interaction requests are handled by the session adapter, which validates them against the authoritative world.

The character adapter selects idle, walk, or run from actual velocity and run intent. At a boundary, zero velocity selects idle. Playback rate is actual speed divided by the clip's reference speed; the defaults are 2.0 for walking and 6.0 for running. Adjust movement and reference speeds through the [console](Debug-console.md). The active rate changes without restarting the clip. The character uses the adventurer skin and compatible idle, walk, and run clips; the asset importer checks skeleton paths.

## Verification

Use `cargo fmt --manifest-path Codes/Cargo.toml --all -- --check`, `cargo check --manifest-path Codes/Cargo.toml --workspace --all-targets`, and `cargo test --manifest-path Codes/Cargo.toml --workspace --all-targets`. Tests cover movement, obstacles and terrain height, pause, input suppression, camera targets, animation binding/playback, console commands, and UI behavior.
