# Walking sandbox

[Iteration plan](../Roadmap/WalkingSandbox.md) · [Architecture](../Design/GameArchitecture.md) · [Asset sources](Kenney-3D-assets.md)

Run `cargo run --manifest-path Codes/Cargo.toml -p civic`, then select Play. WASD walks relative to the screen, middle-mouse dragging rotates the elevated camera, and Escape or Return to title opens the menu. The HUD uses the shared Civic UI components. Hovering or pressing a HUD control suppresses world input, and losing window focus stops movement. Each entry starts a fresh character at the center of the area; there are no saves or network dependencies.

`civic` composes the engine, `SimulationPlugin`, `CivicUiPlugin`, and `CivicClientPlugin`. `civic_game` owns `Character`, `Position`, `MoveIntent`, and `WalkingArea`. Fixed-step movement normalizes input, applies a walking speed of 3.5 units per second, and keeps the character center within the area minus its radius. A headless test app exercises movement without rendering or input plugins.

`civic_client` owns title/sandbox states and the sandbox scene, controls, camera, and HUD modules. Input is retained before fixed updates, the visual character follows simulation position, and camera transforms update before transform propagation. Scene roots are removed on exit, including their model and HUD descendants; focus and camera orientation reset between sessions.

The area is a 20 × 20 ground plane with low boundary walls and flush paving. The imported Kenney resident uses one texture and a static model, with movement-facing rotation. Idle/walk animations are deferred. The camera orbits horizontally at a fixed elevation and distance. Both scenery and movement limits use the same area resource.
