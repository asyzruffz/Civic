use bevy::prelude::Resource;

#[derive(Resource)]
pub(crate) struct ConsoleState {
    pub debug: bool,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            debug: cfg!(debug_assertions),
        }
    }
}
