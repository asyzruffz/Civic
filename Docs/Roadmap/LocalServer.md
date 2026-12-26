# Local server implementation

[Roadmap](GeneralRoadmap.md) · [Game architecture](../Design/GameArchitecture.md) · [Runtime](../Implementations/Runtime.md)

## Current scope

The playable session uses a client-launched, authoritative local server connected with Lightyear over loopback. The server accepts one client per session. Career progress, quest history, and live world changes are scoped to that session. Client control settings persist separately. See [Runtime](../Implementations/Runtime.md) for launch, packaging, controls, and the playable career loop.

## Implemented

- [x] `civic_protocol`, `civic_server`, and `civic_headless` provide shared messages, server composition, and a headless executable.
- [x] Play starts the server, connects with a per-session key, checks protocol and content agreement, and waits for the initial scene and character state.
- [x] The server owns movement, collision, interaction validation, scene state, career requests, rewards, and session deadlines. The client owns input, camera, animation, and presentation.
- [x] The loading and session flow handles startup failures, retry, disconnect, shutdown, and return to the title. Server simulation continues while local menus block input.
- [x] Automated tests cover career rules, scene composition, server movement, protocol mismatch, concurrent local server ports, interprocess gameplay, and shutdown.

## Remaining checks and follow-on work

- [ ] Complete the documented [standalone server verification](../Implementations/Runtime.md#verification), including the separately built headless binary and ignored client integration test.
- [ ] Perform a manual packaged-build playthrough covering startup, movement, collisions, interaction, career work, camera, animation, failure recovery, and repeated Play/Return cycles.
- [ ] Verify the intended release packaging, target platforms, headless dependency isolation, and production deployment configuration.
- [ ] Design and implement persistent identity, character and world storage, remote connections, multi-client shared worlds, reconnection, and MMO services. Track those broader items in [Development systems](DevelopmentSystems.md).

## Acceptance checks

Use these checks for the local-server milestone, including the manual verification above.

| Area | The implementation passes when |
| --- | --- |
| Session lifecycle | Play starts a local server and enters the sandbox after connection; Return to Menu and Quit end the session and server process. Startup failure and unexpected exit produce actionable feedback and allow recovery. |
| Movement | Walking, running, diagonal speed, boundaries, obstacles, terrain height, and animation match the current sandbox. The server determines position and velocity. |
| Input safety | Releasing controls, opening an input-blocking overlay, losing focus, and disconnecting do not leave the character moving on stale input. |
| Interaction and menu | The server checks interaction range and responds to requests; dialogue remains usable. The gameplay menu blocks local input while server simulation continues. |
| World consistency | Visible area geometry aligns with authoritative bounds, obstacles, and terrain across session starts. |
| Isolation | A separate headless package build succeeds without client windowing or rendering features. The game simulation has no dependency on client, server, or protocol infrastructure. |
| Protocol and lifecycle | Client and server detect incompatible protocol versions, handle connection failure, and clean up session entities and pending requests. Local connections are limited to the intended session. |
| Verification | Relevant unit and integration tests cover authority, movement, input safety, interaction, pause, and lifecycle; a manual playthrough checks camera, presentation, responsiveness, and recovery. |
