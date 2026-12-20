use super::*;
use bevy::{
    input::mouse::AccumulatedMouseMotion, picking::hover::Hovered, ui::Pressed,
    window::PrimaryWindow,
};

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
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::NEG_Y);
    assert_eq!(app.world().resource::<PlayerInput>().orbit_delta, -20.0);
    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::ZERO);
    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    app.world_mut().spawn((Hovered::default(), Pressed));
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::ZERO);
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
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::ZERO);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ArrowUp);
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::NEG_Y);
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
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::NEG_Y);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .dialogue = true;
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::ZERO);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .dialogue = false;
    app.update();
    assert_eq!(app.world().resource::<PlayerInput>().movement, Vec2::NEG_Y);
}
