//! Server-side movement presentation state and tuning.

use super::*;
use crate::{
    console::ConsoleRegistry, console::ConsoleState, console::ServerConsolePlugin, console::execute,
};
use bevy::prelude::*;
use civic_game::{Character, MoveIntent, MovementPlugin, MovementSettings, Velocity};
use std::time::Duration;

#[test]
fn console_speed_updates_authoritative_movement() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins((MovementPlugin, ServerConsolePlugin));
    register_console(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    app.world_mut().resource_mut::<ConsoleState>().debug = true;
    execute("set walk.speed 8", app.world_mut());
    let player = app.world_mut().spawn((Character, MoveIntent(Vec3::X))).id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Velocity>(player).unwrap().0.x - 8.0).abs() < 0.001);
}

#[test]
fn direct_speed_changes_remain_authoritative_and_visible_in_console() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins((MovementPlugin, ServerConsolePlugin));
    register_console(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    app.world_mut()
        .resource_mut::<MovementSettings>()
        .walk_speed = 7.0;
    let player = app.world_mut().spawn((Character, MoveIntent(Vec3::X))).id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Velocity>(player).unwrap().0.x - 7.0).abs() < 0.001);
    assert!(execute("status", app.world_mut()).contains("walk.speed 7.00"));
}
