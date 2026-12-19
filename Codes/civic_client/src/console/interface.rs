use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct Console {
    pub(super) open: bool,
    pub(super) pending: Vec<(u64, Option<String>)>,
    pub(super) previous_focus: Option<Entity>,
    pub(super) output: String,
}

impl Default for Console {
    fn default() -> Self {
        Self {
            open: false,
            pending: Vec::new(),
            previous_focus: None,
            output: "Type help for commands.".into(),
        }
    }
}

#[derive(Component)]
pub(super) struct ConsoleRoot;

#[derive(Component)]
pub(super) struct ConsoleInput;

#[derive(Component)]
pub(super) struct ConsoleOutput;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ConsoleToggle;
