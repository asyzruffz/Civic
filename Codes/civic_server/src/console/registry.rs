use bevy::prelude::{Resource, World};
use std::collections::BTreeMap;

type Handler = fn(&[&str], &mut World) -> String;

pub(super) struct Command {
    pub(super) usage: &'static str,
    pub(super) handler: Handler,
}

#[derive(Clone, Copy)]
pub(super) struct Setting {
    pub(super) default: f32,
    pub(super) get: fn(&World) -> f32,
    pub(super) set: fn(&mut World, f32),
}

#[derive(Resource, Default)]
pub(crate) struct ConsoleRegistry {
    pub(super) commands: BTreeMap<&'static str, Command>,
    pub(super) settings: BTreeMap<&'static str, Setting>,
}

impl ConsoleRegistry {
    pub(crate) fn command(&mut self, name: &'static str, usage: &'static str, handler: Handler) {
        let cmd = self.commands.insert(name, Command { usage, handler });
        assert!(cmd.is_none(), "duplicate console command: {name}");
    }

    pub(crate) fn setting(
        &mut self,
        name: &'static str,
        default: f32,
        get: fn(&World) -> f32,
        set: fn(&mut World, f32),
    ) {
        let setting = self.settings.insert(name, Setting { default, get, set });
        assert!(setting.is_none(), "duplicate console setting: {name}");
    }
}
