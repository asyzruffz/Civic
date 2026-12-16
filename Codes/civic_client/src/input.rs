//! Device sampling shared by locally controlled characters and cameras.
#[cfg(test)]
#[path = "tests/input.rs"]
mod tests;
use bevy::{
    input::mouse::AccumulatedMouseMotion, picking::hover::Hovered, prelude::*, ui::Pressed,
    window::PrimaryWindow,
};

pub struct PlayerInputPlugin;

/// Blocks local gameplay devices while a menu or another client overlay is active.
#[derive(Resource, Default)]
pub struct GameplayInputBlocked {
    pub pause_menu: bool,
    pub console: bool,
    pub settings: bool,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlSystems {
    Sample,
    Camera,
    Character,
}

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub movement: Vec2,
    pub orbit_delta: f32,
    pub run: bool,
}

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInput>()
            .init_resource::<GameplayInputBlocked>()
            .configure_sets(
                PreUpdate,
                (
                    ControlSystems::Sample,
                    ControlSystems::Camera,
                    ControlSystems::Character,
                )
                    .chain()
                    .after(bevy::input::InputSystems),
            )
            .add_systems(PreUpdate, sample.in_set(ControlSystems::Sample));
    }
}

fn sample(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Query<(&Hovered, Has<Pressed>)>,
    mut input: ResMut<PlayerInput>,
    blocked: Res<GameplayInputBlocked>,
) {
    *input = PlayerInput::default();
    if blocked.pause_menu
        || blocked.console
        || blocked.settings
        || !windows.single().is_ok_and(|window| window.focused)
        || ui.iter().any(|(hovered, pressed)| hovered.get() || pressed)
        || keys.pressed(KeyCode::Escape)
    {
        return;
    }
    input.movement = Vec2::new(
        f32::from(keys.pressed(KeyCode::KeyD)) - f32::from(keys.pressed(KeyCode::KeyA)),
        f32::from(keys.pressed(KeyCode::KeyS)) - f32::from(keys.pressed(KeyCode::KeyW)),
    );
    input.run = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if mouse.pressed(MouseButton::Middle) {
        input.orbit_delta = -motion.delta.x;
    }
}
