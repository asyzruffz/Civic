# Walking sandbox

[Iteration plan](../Roadmap/WalkingSandbox.md) · [Architecture](../Design/GameArchitecture.md) · [Asset sources](Kenney-3D-assets.md)

Run `cargo run --manifest-path Codes/Cargo.toml -p civic`, then select Play. WASD walks relative to the screen, middle-mouse dragging rotates the elevated camera, and Escape or Return to title opens the menu. The HUD uses the shared Civic UI components. Hovering or pressing a HUD control suppresses world input, and losing window focus stops movement. Each entry starts a fresh character at the center of the area; there are no saves or network dependencies.

`civic` composes the engine, `SimulationPlugin`, `CivicUiPlugin`, and `CivicClientPlugin`. `civic_game` owns `Character`, `Position`, `MoveIntent`, `Velocity`, and `WalkingArea`. Fixed-step movement normalizes input, applies a walking speed of 3.5 units per second, and keeps the character center within the area minus its radius. Actual velocity is calculated after boundary constraints. A headless test app exercises movement without rendering or input plugins.

`civic_client`'s reusable [client systems](Client-systems.md) own device input, character presentation, camera control, animation, and asset handling. The sandbox module only assembles its scene/HUD and manages entry/exit. Play passes through a loading screen that waits for required assets and exposes failure/retry feedback. Input is retained before fixed updates, the visual character follows simulation position, and camera transforms update before transform propagation. Scene roots are removed on exit, including their model and HUD descendants; focus and camera orientation reset between sessions.

The area is a 20 × 20 ground plane with low boundary walls and flush paving. The player character from Animated Characters Protagonists uses the adventurer skin and crossfades between looping idle/walk clips based on actual velocity. Holding movement against a wall therefore returns to idle. The camera orbits horizontally at a fixed elevation and distance. Both scenery and movement limits use the same area resource.
