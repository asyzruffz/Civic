//! Gameplay-wide local pause overlay.

use super::*;
use crate::{
    flow::Screen,
    input::{GameplayInputBlocked, InputBlocker, KeyBindings},
    settings::SettingsMenu,
};
use bevy::prelude::*;

#[test]
fn escape_leaves_pause_open_while_settings_is_open() {
    let mut app = App::new();
    app.insert_resource(State::new(Screen::Gameplay))
        .insert_resource(SettingsMenu { open: true })
        .insert_resource(PauseMenu { open: true })
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<GameplayInputBlocked>()
        .add_systems(Update, toggle);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(app.world().resource::<PauseMenu>().open);
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::PauseMenu)
    );
}

#[test]
fn escape_toggles_only_during_gameplay_and_blocks_input() {
    let mut app = App::new();
    app.insert_resource(State::new(Screen::Title))
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<PauseMenu>()
        .init_resource::<SettingsMenu>()
        .init_resource::<GameplayInputBlocked>()
        .add_systems(Update, toggle);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<PauseMenu>().open);
    app.world_mut()
        .insert_resource(State::new(Screen::Gameplay));
    app.update();
    assert!(app.world().resource::<PauseMenu>().open);
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::PauseMenu)
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Escape);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<PauseMenu>().open);
    assert!(
        !app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::PauseMenu)
    );
    app.world_mut().resource_mut::<PauseMenu>().open = true;
    app.world_mut().insert_resource(State::new(Screen::Title));
    app.update();
    assert!(
        !app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::PauseMenu)
    );
}

#[test]
fn open_menu_does_not_stop_the_simulation() {
    use civic_game::{Character, MoveIntent, MovementPlugin, Position};
    use std::time::Duration;

    let mut app = App::new();
    app.insert_resource(State::new(Screen::Gameplay))
        .insert_resource(Time::<Fixed>::from_seconds(0.1))
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<PauseMenu>()
        .init_resource::<SettingsMenu>()
        .init_resource::<GameplayInputBlocked>()
        .add_plugins(MovementPlugin)
        .add_systems(Update, toggle);
    let player = app.world_mut().spawn((Character, MoveIntent(Vec3::X))).id();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.world_mut().run_schedule(Update);
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    app.world_mut().run_schedule(FixedUpdate);
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::PauseMenu)
    );
    assert!(app.world().get::<Position>(player).unwrap().0.x > 0.0);
}
