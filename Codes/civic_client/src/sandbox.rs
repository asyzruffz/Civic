use crate::flow::Screen;
use bevy::prelude::*;

mod camera;
mod controls;
mod hud;
mod scene;

pub(crate) struct SandboxPlugin;

#[derive(Component)]
struct SandboxEntity;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<camera::Orbit>()
            .add_systems(OnEnter(Screen::Sandbox), (scene::setup, hud::setup))
            .add_systems(OnExit(Screen::Sandbox), cleanup)
            .add_systems(
                PreUpdate,
                controls::read_input
                    .after(bevy::input::InputSystems)
                    .run_if(in_state(Screen::Sandbox)),
            )
            .add_systems(
                PostUpdate,
                (scene::sync_character, camera::follow)
                    .chain()
                    .before(bevy::transform::TransformSystems::Propagate)
                    .run_if(in_state(Screen::Sandbox)),
            );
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
