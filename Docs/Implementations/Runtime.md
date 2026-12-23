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

The title screen displays `Assets/Images/Title.png`, the package version, and menu actions using [Civic UI](UI.md). Play enters a loading state and then the sandbox. About shows a description, version, copyright, and website, support, privacy, and terms links; Back returns to the main menu. Those links use the configured destinations and open through the default browser. Settings opens a shared modal with General, Control, Graphics, Visual, and Audio tabs. Back or the Pause / Back key closes it and restores focus to the opening menu. Quit exits. Game metadata is in `civic_client/src/app_info.rs`.

The Control tab lists movement, interaction, careers and dialogue actions. Select a binding and press its replacement. The current Pause / Back key cancels capture. Tab navigates controls. Enter and Space activate focused buttons. The console uses Enter or Numpad Enter to submit commands. Each action has a Reset button. Reset all restores every default, including both Shift keys for running. Conflicting keys are rejected. Changes apply immediately and save to `settings.json` beside the executable. If saving fails, the change remains active for the session. Existing movement bindings take precedence when initializing new shortcuts.

`ClientAssetsPlugin` creates strong handles before the initial screen transition and tracks `AssetStatus` for required UI, title, character, animation, and market assets, including recursive dependencies. The loading screen waits for assets and server state, shows a failure message, and offers Retry and Back. The client starts the server with a per-session key and connects over loopback. Returning to the title closes the session and stops the server. The catalog in `civic_client/src/assets/catalog.rs` owns the asset paths and character scene, graph nodes, skeleton root, and scale. Assets persist across scene transitions. See [Assets](Assets.md) for the runtime files and source.

## Sandbox and controls

Each Play session starts a fresh character in a lit 76 × 76 market area. Paving, shopfronts, vendor stalls, trees, benches, and lamps frame a central walkway leading to a raised landing and ramp. An inner sidewalk connects the courtyard to building entrances; paths between buildings join the outer sidewalk and the perimeter road's crossings. Parked cars line the road. The ground layout combines roads, paving, and tiles into non-overlapping surfaces with a cutout for the ramp. Building and vehicle footprints, solid props, and landing rails constrain movement. Buildings obstructing the controlled camera become translucent until the view clears. On leaving, scene roots and descendants are despawned, terrain and obstacles are cleared, the area resets, and focus is cleared.

| Default input | Action |
| --- | --- |
| WASD | Walk relative to the camera's horizontal view; configurable in Control settings. |
| Shift + WASD | Run; configurable in Control settings. |
| Middle-mouse drag | Rotate the elevated camera horizontally around the character. |
| E | Interact with a nearby person, display or job board. Configurable in Control settings. |
| Space | Continue dialogue. |
| C | View your current profession, browse career paths and switch between unlocked professions. |
| K | Review skills, train them and manage the three toolkit slots between assignments. |
| J | Review your next stop, results, history and personal quests. |
| Escape | Pause or return from the current screen. |
| Backquote | Open or close the [gameplay console](Debug-console.md). |
| Enter or Numpad Enter | Submit a console command. |

The gameplay menu contains Resume, Settings, Return to Menu, and Quit. Settings opens the shared modal over the menu; closing it returns to the menu. The menu blocks local gameplay input while the server continues running. The settings modal and console also block movement and camera input while open. Losing window focus or interacting with UI also suppresses gameplay input.

## Careers at Alder Market

Choose **Play** and follow the marker to **Mara**. Use Interact or click the marker in range. Continue the conversation, select the Student placement, review your kit and accept **Welcome day**. You can review skills before accepting and return to the same offer. Skipping the conversation returns you to the street.

1. Walk to the market display and interact. Choose a response that fits the request.
2. Follow the marker to the welcome desk by the east stalls. Inspect or anticipate the next cue and respond.
3. Return to Mara and hand in the result. You can also turn in unfinished work early.

**Career**, **Skills** and **Journal** open separate views. The journal shows your objective and results. On-site actions open beside the world. The marker shows the next destination and distance. The notice board between the benches lists work and marks the resident to speak with. Each resident offers placements and repeat work directly. Progress belongs to the Play session.

Student occupies the **Foundation** tier of the career path. A Full result on Welcome day delivers a Learning Portfolio and earns the 30 shared XP needed to try any of the six Stage 1 professions. A placement requires a Full result to unlock the profession. The Career panel shows Student alone on Foundation. Higher tiers show anonymous locked cards. Placements describe the request, and completing one reveals its profession, connections and skills. Stage 2 needs 110 XP and Stage 3 needs 230 XP. One unlocked predecessor qualifies the route. Use **Switch** between jobs or accept work in another unlocked profession.

Each of the [24 professions](../Design/Professions/Index.md) has a supervised placement and a repeatable solo offer. A job allows five minutes and a limited number of work turns. Inspection and responses each cost two turns. Predicting a change takes three turns and combines both steps on a match. A miss reveals the cue for a second attempt. The loan kit allows one spare turn on the inspection route. The compact kit trades that turn for higher pay. Polish adds a bonus to a Full result. Return to the requester after the last objective or when turns run out. The deadline automatically settles the earned result. At least half the objectives earns Partial. Deferred can give five learning XP for the first inspection in a profession.

Full results award credits, reputation, shared XP and profession practice. At 10 and 30 practice, Skilled and Expert each unlock a skill. Master unlocks a longer work budget at 60 practice. **Skills** shows the collection, compatible targets and three shared slots. Each equipped skill can be used once per compatible assignment. Train a learned skill to rank II for 60 credits after earning 10 more practice beyond its unlock. Rank II costs zero turns.

For a transfer example, complete the Musician placement and play the market once. Speak to Alex, choose **Rehearse a duet after a cast change**, equip **Read the Room** in Review skills, and start the placement. Match the opening cue, then use the skill to reveal the partner's next cue in one turn. The spare turn makes room for Polish. Clerk's **Organize Requests** reveals the second cue after a match at the first stop.

## Personal quests

The [quest journal](../../Codes/civic_client/src/career/quests.rs) follows requests from six Alder Market residents. Each character has a [quest log](../../Codes/civic_game/src/quests/progress.rs) for the Play session. It records the latest result and total deliveries for each profession. A Full result publishes a handoff. Partial and Deferred leave a follow-up with the requester. The deadline settles the earned result even while a menu is open.

Each first profession begins one of [six personal stories](../../Assets/Data/stories.ron). A story accepts each step in sequence, through a placement or repeatable assignment. Work on another story between steps to earn more XP. **Track quest** marks the next eligible requester in the world and selects the corresponding offer when you speak with them.

For **An encore at Alder**, deliver an Audience Notice, then rehearse a scene or arrange a house act through the Event Plan. Host the showcase to publish the Show Programme. The final Full payout includes a one-time 60-credit story bonus. A shared handoff can advance multiple open requests. The server applies the same settlement rules to hand-ins and expiry.

## Simulation and presentation

`civic_game` owns `Character`, `Position`, `MoveIntent`, `RunIntent`, `Velocity`, `MovementSettings`, `CharacterCollision`, `AreaObstacles`, and `Terrain`. The server runs `MovementPlugin` in `FixedUpdate`. Character positions are 3D coordinates at the feet. WASD sets the walking direction. Terrain, gravity and contact with solids determine elevation. Default walking and running speeds are 3.5 and 6.0 world units per second.

Movement sweeps an upright 1.81-unit character box along its 3D displacement and slides on contact. The same collision test checks spawn clearance against rotated and scaled solids. Characters can pass below a high obstacle, land on top of it and walk off. Interaction range uses 3D distance.

Protocol v11 sends XYZ direction samples, positions, resolved velocities, revisioned scene snapshots and career requests and results. The server selects the nearest reachable interaction from the character position. Acceptance and hand-in require the assigned resident. Each work action requires the current destination on the authored route. It owns each character's progression, validates actions and settles closeout. The client displays the returned state. Build the client and server together when changing this schema.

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
