use super::{SandboxPlugin, SceneEditStatus, SceneEdits};
use crate::console::{ConsoleState, ServerConsolePlugin, execute};
use bevy::prelude::*;

#[test]
fn scene_command_is_owned_by_the_scene_plugin() {
    let mut app = App::new();
    app.add_plugins(ServerConsolePlugin);
    assert!(execute("help", app.world_mut()).contains("debug civic"));
    assert!(execute("scene status 1", app.world_mut()).contains("Unknown command"));

    app.add_plugins(SandboxPlugin);
    let world = app.world_mut();
    assert!(execute("help", world).contains("scene <add|replace|remove|cancel|status>"));
    world.resource_mut::<ConsoleState>().debug = false;
    assert!(execute("scene remove sample", world).contains("Debug mode required"));
    assert!(world.resource::<SceneEdits>().status(1).is_none());

    world.resource_mut::<ConsoleState>().debug = true;
    assert_eq!(
        execute("scene add slot key NaN 0 0", world),
        "Expected finite XYZ coordinates."
    );
    assert!(world.resource::<SceneEdits>().status(1).is_none());
    assert_eq!(
        execute("scene add slot key 1 2 3 7", world),
        "Scene edit 1 queued."
    );
    assert_eq!(
        world.resource::<SceneEdits>().status(1),
        Some(&SceneEditStatus::Pending)
    );
    assert!(execute("scene status 1", world).contains("Pending"));
}

#[test]
fn scene_command_registration_survives_console_plugin_added_after_scene() {
    let mut app = App::new();
    app.add_plugins((SandboxPlugin, ServerConsolePlugin));
    assert!(execute("help", app.world_mut()).contains("scene <add|replace|remove|cancel|status>"));
}
