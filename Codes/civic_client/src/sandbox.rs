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
    mut obstacles: ResMut<civic_game::AreaObstacles>,
    mut terrain: ResMut<civic_game::Terrain>,
    mut area: ResMut<civic_game::PlayableArea>,
) {
    focus.clear();
    obstacles.0.clear();
    terrain.0.clear();
    *area = civic_game::PlayableArea::default();
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
