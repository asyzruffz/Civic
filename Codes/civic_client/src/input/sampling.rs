//! Device sampling shared by locally controlled characters and cameras.

use super::*;

use bevy::{
    input::mouse::AccumulatedMouseMotion, picking::hover::Hovered, prelude::*, ui::Pressed,
    window::PrimaryWindow,
};

pub(super) fn sample(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Query<(&Hovered, Has<Pressed>)>,
    mut input: ResMut<PlayerInput>,
    blocked: Res<GameplayInputBlocked>,
    bindings: Res<KeyBindings>,
) {
    *input = PlayerInput::default();
    if blocked.pause_menu
        || blocked.console
        || blocked.settings
        || blocked.dialogue
        || !windows.single().is_ok_and(|window| window.focused)
        || ui.iter().any(|(hovered, pressed)| hovered.get() || pressed)
        || keys.pressed(KeyCode::Escape)
    {
        return;
    }
    input.movement = Vec2::new(
        f32::from(bindings.pressed(Action::Right, &keys))
            - f32::from(bindings.pressed(Action::Left, &keys)),
        f32::from(bindings.pressed(Action::Backward, &keys))
            - f32::from(bindings.pressed(Action::Forward, &keys)),
    );
    input.run = bindings.pressed(Action::Run, &keys);
    if mouse.pressed(MouseButton::Middle) {
        input.orbit_delta = -motion.delta.x;
    }
}
