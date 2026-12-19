use bevy::prelude::Resource;

#[derive(Resource)]
pub(crate) struct AnimationSettings {
    pub walk_reference: f32,
    pub run_reference: f32,
}

impl Default for AnimationSettings {
    fn default() -> Self {
        Self {
            walk_reference: 2.0,
            run_reference: 6.0,
        }
    }
}
