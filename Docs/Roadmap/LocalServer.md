# Local server implementation

[Roadmap](GeneralRoadmap.md) · [Game architecture](../Design/GameArchitecture.md) · [Runtime](../Implementations/Runtime.md)

## Goal

Run each single-player session on an authoritative local server. The player starts the game normally; the client starts and connects to the server during loading, presents the world, and stops the session when the player returns to the title screen or quits. Use Lightyear for networking and replication. Keep the server boundary suitable for later online work without implementing multiplayer in this iteration.

The workspace uses Bevy 0.20. Lightyear 0.31 targets Bevy 0.20 and requires Rust 1.97.1 or newer; verify the project toolchain and the selected Lightyear features before integration. See the [Lightyear documentation](https://docs.rs/crate/lightyear/0.31.0).

## Responsibilities

| Crate | Planned responsibility |
| --- | --- |
| `civic` | Compose the client and manage the local server process and connection lifecycle. |
| `civic_headless` | Compose a headless Bevy application with server and simulation plugins. |
| `civic_server` | Own session creation, authoritative entities and world state, command validation, and replication adapters. |
| `civic_protocol` | Define versioned commands, responses, replicated state, and Lightyear registration shared by the adapters. |
| `civic_game` | Supply shared domain types, movement, world rules, and simulation systems without depending on server, client, or protocol crates. |
| `civic_client` | Sample input, send requests, apply replicated state, and own screens, camera, animation, and presentation. |
| `civic_ui` | Supply reusable UI components independently of game rules. |

Use separate processes connected through a Lightyear-supported loopback transport. Configure only the Lightyear features needed by each application and verify the headless package separately so client rendering dependencies do not leak into its build. Keep network-facing types and registration in `civic_protocol`, with adapters translating to and from game state. Give replicated entities stable network identities rather than passing local Bevy entity IDs as game identifiers.

## Implementation stages

1. **Prove the boundary.** Add the protocol, server library, and headless executable. Launch a local server from the client, establish a version-checked connection, and stop it on session exit. Exercise a minimal character and state update across the process boundary. Select the transport and message delivery modes using Lightyear's supported options.
2. **Move world and movement authority.** Create the area, obstacles, terrain, and character on the server. Provide a shared area definition or explicit data contract so collision and visible geometry match. Send camera-relative movement and run input to the server; apply it in the fixed simulation loop and replicate position and resolved velocity. Keep the client's visual pose distinct from authoritative state.
3. **Connect presentation.** Associate the replicated character with its client model, camera, and animation. Use resolved velocity for movement presentation. Measure responsiveness and use interpolation where useful; introduce prediction and reconciliation only if measurements justify the added simulation and rollback work.
4. **Move session actions.** Send interaction requests to the server for authoritative range and target checks, then show returned dialogue on the client. Send pause and resume requests to the server and reflect the confirmed state in the UI. Route movement tuning commands to the server; retain animation-only tuning on the client.
5. **Complete lifecycle and validation.** Integrate server readiness and failure into loading, clear pending input and session state on exit, and handle connection loss and unexpected server termination with a visible recovery path. Bind the transport to loopback and use a per-session connection mechanism to restrict access to the intended local client. Document the final run and troubleshooting flow.

Use Lightyear's input synchronization, replication, and delivery guarantees as appropriate rather than building a parallel replication system. Choose message semantics per operation: held movement input, discrete actions, and state updates have different delivery needs. Ensure blocked input, focus loss, pause, and disconnect stop movement even if a previous input remains in flight. The server validates requests and remains authoritative; transport security and process ownership do not replace game-rule checks.

## Detailed implementation work

### Workspace and application composition

- Add `civic_protocol`, `civic_server`, and `civic_headless` to `Codes/Cargo.toml`. Pin a compatible Lightyear 0.31 release and select its client, server, replication, input, and transport features according to the actual 0.31 API.
- Compose Lightyear client plugins in the client application and server plugins with `SimulationPlugin` in the headless application. Configure a fixed simulation tick consistently on both sides. Set up a headless runner and only the Bevy facilities needed by the server.
- Remove `SimulationPlugin` from `civic/src/main.rs` when authoritative movement moves to the server. Keep client presentation systems running without registering the authoritative movement system. Inspect `cargo tree` with the server package selected and build that package separately to check Bevy feature isolation.
- Package and locate the server executable for both development and distribution. Define a clear startup error when the executable is missing or cannot start. Ensure the normal development command builds or locates the matching server binary; document the chosen workflow.

### Protocol and transport

- Register the same protocol on both peers. Define a handshake with protocol version and session identity, an initial session/world description, player identity, movement input, replicated character state, interaction requests and results, pause state, and debug command results. Include authoritative position, velocity, and the locomotion information needed to select walk or run animation.
- Define stable identifiers for gameplay targets and replicated entities, and map those identifiers to local ECS entities separately on each peer. Keep serialization and Lightyear-specific metadata out of `civic_game`; translate at the adapters. Establish compatible ordering for registration and reject a protocol mismatch before gameplay.
- Send held movement as tick-associated input through Lightyear's input facilities. Use suitable reliable delivery for discrete commands and responses and state replication for current world state. Correlate requests with responses and prevent duplicate discrete actions when retrying. Validate finite and bounded input, session ownership, target identity, and command parameters on the server.
- Bind a supported interprocess transport to a loopback address and obtain an available port without assuming a fixed one. Pass connection details and a fresh session credential to the child through a suitable local channel; do not rely on a public fixed credential. Verify the credential before accepting gameplay requests, enforce one client for this iteration, and handle port allocation or handshake failures. Review the selected transport's actual authentication and encryption properties before choosing its configuration.

### Process and session lifecycle

- Add a client-owned session controller with explicit starting, connecting, synchronizing, ready, stopping, and failed states. Spawn one server per Play session, observe child exit, and make transitions idempotent so rapid retries or cancellation cannot leave extra processes or stale connections.
- Start the child with a bounded startup/connection timeout. On Back, Return to Menu, Quit, failure, or disconnect, stop sending input, close the connection, request server shutdown, wait for a bounded interval, and terminate and reap the owned child if needed. Handle application exit and startup cancellation as well as normal screen transitions.
- Extend `loading_screen.rs` so entering the sandbox requires both existing asset readiness and a connected, initialized session with the player state available. Report asset and server errors separately; Retry restarts the failed work and Back performs session cleanup. During gameplay, surface an unexpected disconnect and provide a path back to the title screen.
- The server creates and destroys its own session and character independently of `Screen`. Keep client screen state in `civic_client`; do not use it to drive server systems. Clear client replicated entities, pending requests, focus, input, and visual session resources when the session ends.

### Market world and authoritative simulation

- Extract the gameplay-relevant market definition from `sandbox/scene/market`: bounds, clearance, obstacle boxes, raised landing and ramp, player spawn, and interaction target definitions. Put a shared, non-rendering definition under the appropriate `civic_game` world module or a focused shared data module. Server setup uses it to populate `PlayableArea`, `AreaObstacles`, and `Terrain`; client scene construction uses the same definitions for matching visual geometry.
- Separate scene mesh, materials, lights, camera, and asset spawning from the creation of collision and interaction data. Refactor `sandbox/scene.rs` and the market and targets modules so entering a client screen does not create or reset authoritative resources. Preserve the current market layout, collision footprints, spawn location, and ramp height.
- In `civic_server`, create a session-scoped authoritative character with `Character`, `Position`, `MoveIntent`, `RunIntent`, and `Velocity`. Map incoming input to that character before `FixedUpdate` movement, then publish resolved state after the simulation tick. Preserve the existing clamp, obstacle sweep, bounds, and speed behavior in `civic_game`.
- Define what happens when input is missing: send neutral input immediately when locally blocked, clear the server's retained intent on pause and disconnect, and expire stale input after a bounded interval. Test delayed or reordered input so an older movement update cannot restart motion after a newer stop.

### Client character and presentation

- Refactor `character::control` to produce network input from `PlayerInput` and `OrbitCamera` instead of mutating authoritative `MoveIntent` and `RunIntent` in the client world. Preserve the `PreUpdate` order for sampling, camera rotation, and movement mapping.
- Split `spawn_character` into presentation setup and server entity creation. When the local player's replicated identity and initial state arrive, associate a visual entity and camera with it. Apply authoritative state through a client adapter and keep any smoothed transform separate from confirmed position.
- Update character synchronization, camera following, and locomotion selection to consume replicated position, velocity, and authoritative run or locomotion state. Continue sampling the shared terrain definition for presentation height. Handle replicated spawn, update, and despawn without leaving orphaned models or camera targets.
- Measure local input-to-visible-motion latency and inspect jitter at different render and simulation rates. Configure interpolation if useful. If prediction is subsequently required, define replay-safe systems and correction rules and test rollback against collisions and pause before enabling it.

### Interactions, pause, and console

- Move creation of gameplay interaction targets from `sandbox/scene/targets.rs` to authoritative session setup, keeping their visible representations on the client. Replace the client-side `nearest_interaction` decision in `interaction.rs` with a request. On the server, use authoritative positions and range rules, resolve the target, and return dialogue or a rejection. Correlate responses with the active session so a late response cannot open a panel after exit.
- Change `pause_menu.rs` to block local input immediately and request pause or resume. The server owns `SimulationPaused`, clears movement on pause, and confirms its state. Represent pending and failed requests in the UI; do not display the simulation as confirmed paused until acknowledgement. Keep settings and dialogue input blocking consistent with the current controls.
- Split `console/commands.rs` into client-local presentation tuning and server-authoritative movement tuning. Validate server values, return status and errors, and preserve the debug gate as a local convenience rather than an authorization boundary. Make reset update both sides and report partial failure if either operation fails.

### Verification and documentation

- Add focused tests for protocol compatibility, server-side input and interaction validation, fixed-tick ordering, pause, stale-input expiry, replicated entity lifecycle, and console command results. Add an interprocess integration test for startup, handshake, state exchange, shutdown, and failure paths, with bounded timeouts and child cleanup.
- Exercise repeated Play/Return cycles, startup cancellation, missing server binary, occupied port or bind failure, incompatible protocol, disconnected client, and killed server. Verify that retries do not duplicate a session and that no child remains after normal shutdown.
- Run formatting and workspace checks and tests, plus a separately selected `civic_headless` build and dependency-feature inspection. Use the existing `CARGO_HOME`, or set it to `C:\ExtLib\rust\.cargo` if missing. Manually check the market's movement, collision, ramp, interaction, pause, console, camera, animation, loading, and recovery.
- Update the architecture and runtime implementation guides when the new composition is implemented. Document the server binary's development and packaging workflow, configuration, and user-visible failure recovery; keep the documentation aligned with the implemented state.

## Acceptance checks

| Area | The implementation passes when |
| --- | --- |
| Session lifecycle | Play starts a local server and enters the sandbox after connection; Return to Menu and Quit end the session and server process. Startup failure and unexpected exit produce actionable feedback and allow recovery. |
| Movement | Walking, running, diagonal speed, boundaries, obstacles, terrain height, and animation match the current sandbox. The server determines position and velocity. |
| Input safety | Releasing controls, opening an input-blocking overlay, losing focus, pausing, and disconnecting do not leave the character moving on stale input. |
| Interaction and pause | The server checks interaction range and responds to requests; dialogue remains usable. Pausing freezes authoritative movement and resuming restores it. |
| World consistency | Visible area geometry aligns with authoritative bounds, obstacles, and terrain across session starts. |
| Isolation | A separate headless package build succeeds without client windowing or rendering features. The game simulation has no dependency on client, server, or protocol infrastructure. |
| Protocol and lifecycle | Client and server detect incompatible protocol versions, handle connection failure, and clean up session entities and pending requests. Local connections are limited to the intended session. |
| Verification | Relevant unit and integration tests cover authority, movement, input safety, interaction, pause, and lifecycle; a manual playthrough checks camera, presentation, responsiveness, and recovery. |
