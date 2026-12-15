use super::camera::Orbit;
use crate::flow::Screen;
use bevy::{
    input::mouse::AccumulatedMouseMotion, picking::hover::Hovered, prelude::*, ui::Pressed,
    window::PrimaryWindow,
};
use civic_game::{Character, MoveIntent};

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Devices<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
}

pub(super) fn read_input(
    devices: Devices,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Query<(&Hovered, Has<Pressed>)>,
    mut orbit: ResMut<Orbit>,
    mut players: Query<&mut MoveIntent, With<Character>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let Devices {
        keys,
        mouse,
        motion,
    } = devices;
    let focused = windows.single().is_ok_and(|window| window.focused);
    let blocked = !focused || ui.iter().any(|(hovered, pressed)| hovered.get() || pressed);
    if focused && keys.just_pressed(KeyCode::Escape) {
        next.set(Screen::Title);
    }
    if !blocked && mouse.pressed(MouseButton::Middle) {
        orbit.0 = (orbit.0 - motion.delta.x * 0.006).rem_euclid(std::f32::consts::TAU);
    }
    let mut axis = Vec2::ZERO;
    if !blocked && !keys.pressed(KeyCode::Escape) {
        axis.x = f32::from(keys.pressed(KeyCode::KeyD)) - f32::from(keys.pressed(KeyCode::KeyA));
        axis.y = f32::from(keys.pressed(KeyCode::KeyS)) - f32::from(keys.pressed(KeyCode::KeyW));
    }
    let (sin, cos) = orbit.0.sin_cos();
    let direction = Vec2::new(cos * axis.x + sin * axis.y, -sin * axis.x + cos * axis.y);
    for mut intent in &mut players {
        intent.0 = direction;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_drag_rotates_camera_but_releasing_stops_rotation() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<NextState<Screen>>()
            .init_resource::<Orbit>()
            .add_systems(Update, read_input);
        app.world_mut().spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Middle);
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = Vec2::new(100.0, 0.0);
        app.update();
        let angle = app.world().resource::<Orbit>().0;
        assert!((angle - (std::f32::consts::TAU - 0.6)).abs() < 0.001);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Middle);
        app.update();
        assert_eq!(app.world().resource::<Orbit>().0, angle);
    }

    #[test]
    fn camera_relative_movement_stops_when_unfocused_or_over_ui() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<NextState<Screen>>()
            .insert_resource(Orbit(std::f32::consts::FRAC_PI_2))
            .add_systems(Update, read_input);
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
        let player = app
            .world_mut()
            .spawn((Character, MoveIntent::default()))
            .id();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        app.update();
        assert!((app.world().get::<MoveIntent>(player).unwrap().0 + Vec2::X).length() < 0.001);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        app.update();
        assert_eq!(app.world().get::<MoveIntent>(player).unwrap().0, Vec2::ZERO);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
        app.world_mut().spawn((Hovered::default(), Pressed));
        app.update();
        assert_eq!(app.world().get::<MoveIntent>(player).unwrap().0, Vec2::ZERO);
    }
}
