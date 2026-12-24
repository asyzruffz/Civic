use super::*;
use bevy::{
    input::mouse::AccumulatedMouseMotion, picking::hover::Hovered, ui::Pressed,
    window::PrimaryWindow,
};
use serde_json::{from_value as json_from_value, json, to_value as json_to_value};

#[test]
fn focus_loss_and_ui_press_clear_held_controls() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerInput>()
        .init_resource::<KeyBindings>()
        .init_resource::<GameplayInputBlocked>()
        .add_systems(Update, sample);
    let window = app
        .world_mut()
        .spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Middle);
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::new(20.0, 0.0);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::NEG_Z);
    assert_eq!(app.world().resource::<PlayerInput>().orbit_delta, -20.0);
    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::ZERO);
    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    app.world_mut().spawn((Hovered::default(), Pressed));
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::ZERO);
    assert_eq!(app.world().resource::<PlayerInput>().orbit_delta, 0.0);
}

#[test]
fn remapped_action_drives_movement_and_conflicts_are_rejected() {
    let mut app = App::new();
    let mut bindings = KeyBindings::default();
    assert!(bindings.bind(Action::Forward, KeyCode::KeyS).is_err());
    assert!(bindings.bind(Action::Forward, KeyCode::Escape).is_err());
    bindings.bind(Action::Forward, KeyCode::ArrowUp).unwrap();
    app.insert_resource(bindings)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerInput>()
        .init_resource::<GameplayInputBlocked>()
        .add_systems(Update, sample);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::ZERO);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ArrowUp);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::NEG_Z);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftRight);
    app.update();
    assert!(app.world().resource::<PlayerInput>().run);
}

#[test]
fn resetting_one_action_rejects_conflicts_without_changing_bindings() {
    let mut bindings = KeyBindings::default();
    bindings.bind(Action::Forward, KeyCode::ArrowUp).unwrap();
    bindings.bind(Action::Backward, KeyCode::KeyW).unwrap();
    assert!(bindings.reset(Action::Forward).is_err());
    assert_eq!(bindings.label(Action::Forward), "Up Arrow");
    bindings.reset(Action::Backward).unwrap();
    bindings.reset(Action::Forward).unwrap();
    assert_eq!(bindings.label(Action::Forward), "W");
}

#[test]
fn dialogue_blocks_held_movement_until_closed() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerInput>()
        .init_resource::<KeyBindings>()
        .init_resource::<GameplayInputBlocked>()
        .add_systems(Update, sample);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::NEG_Z);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, true);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::ZERO);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, false);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::NEG_Z);
}

#[test]
fn blocking_set_runs_before_sampling_and_controls() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .add_plugins(PlayerInputPlugin)
        .add_systems(
            PreUpdate,
            (|mut blocked: ResMut<GameplayInputBlocked>| blocked.set(InputBlocker::Dialogue, true))
                .in_set(ControlSystems::UpdateBlocking),
        )
        .add_systems(
            PreUpdate,
            (|input: Res<PlayerInput>| assert_eq!(input.movement, Vec3::ZERO))
                .in_set(ControlSystems::Character),
        );
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    app.world_mut().resource_mut::<PlayerInput>().movement = Vec3::X;
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Dialogue)
    );
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::ZERO);
}

#[test]
fn overlapping_blockers_keep_movement_blocked_until_all_close() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerInput>()
        .init_resource::<KeyBindings>()
        .init_resource::<GameplayInputBlocked>()
        .add_systems(Update, sample);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    {
        let mut blocked = app.world_mut().resource_mut::<GameplayInputBlocked>();
        blocked.set(InputBlocker::PauseMenu, true);
        blocked.set(InputBlocker::Settings, true);
        blocked.set(InputBlocker::Settings, false);
        assert!(blocked.contains(InputBlocker::PauseMenu));
    }
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::ZERO);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::PauseMenu, false);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec3::NEG_Z);
}

#[test]
fn legacy_controls_keep_custom_keys_and_get_nonconflicting_shortcuts() {
    let mut value = json_to_value(KeyBindings::default()).unwrap();
    let rows = value["keys"].as_array_mut().unwrap();
    rows.truncate(6);
    rows[0] = json!(["KeyC"]);
    rows[5] = json!(["KeyJ"]);
    let bindings: KeyBindings = json_from_value(value).unwrap();
    assert!(bindings.valid());
    assert_eq!(bindings.label(Action::Forward), "C");
    assert_eq!(bindings.label(Action::Interact), "J");
    assert_eq!(bindings.label(Action::Skills), "K");
    assert_ne!(bindings.label(Action::Career), "C");
    assert_ne!(bindings.label(Action::Journal), "J");
}

#[test]
fn every_action_supports_remapping_conflict_checks_and_reset() {
    let mut bindings = KeyBindings::default();
    for action in Action::ALL {
        bindings.bind(action, KeyCode::F8).unwrap();
        assert!(bindings.valid());
        assert_eq!(bindings.label(action), "F8");
        assert!(bindings.bind(action, KeyCode::Tab).is_err());
        bindings.reset(action).unwrap();
        assert_eq!(bindings, KeyBindings::default());
    }
}
