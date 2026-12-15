use crate::flow::Screen;
use bevy::prelude::*;

mod scene;

pub(crate) struct SandboxPlugin;

#[derive(Component)]
struct SandboxEntity;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Sandbox), scene::setup)
            .add_systems(OnExit(Screen::Sandbox), cleanup);
    }
}

fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<SandboxEntity>>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
) {
    focus.clear();
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
