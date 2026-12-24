//! Device sampling shared by locally controlled characters and cameras.

use super::{Action, BoundKeys, GameplayInputBlocked, PlayerInput};
use bevy::{
    input::mouse::AccumulatedMouseMotion, picking::hover::Hovered, prelude::*, ui::Pressed,
    window::PrimaryWindow,
};

pub(super) fn sample(
    keys: BoundKeys,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Query<(&Hovered, Has<Pressed>)>,
    mut input: ResMut<PlayerInput>,
    blocked: Res<GameplayInputBlocked>,
) {
    *input = PlayerInput::default();
    if blocked.is_blocked()
        || !windows.single().is_ok_and(|window| window.focused)
        || ui.iter().any(|(hovered, pressed)| hovered.get() || pressed)
        || keys.pressed(Action::Back)
    {
        return;
    }
    input.movement = Vec3::new(
        f32::from(keys.pressed(Action::Right)) - f32::from(keys.pressed(Action::Left)),
        0.,
        f32::from(keys.pressed(Action::Backward)) - f32::from(keys.pressed(Action::Forward)),
    );
    input.run = keys.pressed(Action::Run);
    if mouse.pressed(MouseButton::Middle) {
        input.orbit_delta = -motion.delta.x;
    }
}
