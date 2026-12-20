use bevy::prelude::*;

/// Blocks local gameplay devices while a menu or another client overlay is active.
#[derive(Resource, Default)]
pub struct GameplayInputBlocked {
    pub pause_menu: bool,
    pub console: bool,
    pub settings: bool,
    pub dialogue: bool,
}
