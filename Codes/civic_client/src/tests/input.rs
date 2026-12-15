use super::*;

#[test]
fn focus_loss_and_ui_press_clear_held_controls() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerInput>()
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
