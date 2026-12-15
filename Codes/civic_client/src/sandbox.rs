use crate::flow::Screen;
use bevy::prelude::*;

mod hud;
mod scene;

pub(crate) struct SandboxPlugin;

#[derive(Component)]
struct SandboxEntity;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Sandbox), (scene::setup, hud::setup))
            .add_systems(OnExit(Screen::Sandbox), cleanup)
            .add_systems(Update, return_to_title.run_if(in_state(Screen::Sandbox)));
    }
}

fn return_to_title(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<Screen>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Screen::Title);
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
