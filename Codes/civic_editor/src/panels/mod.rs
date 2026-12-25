//! Persistent panel state and layout. Rebuild controls only when a document action has committed.
mod dialog;
mod entity_inspector;
mod hierarchy;
mod layout;
mod scene_assets;
mod scene_settings;
#[cfg(test)]
mod tests;
mod toolbar;
mod widgets;

use crate::{controls::Action, document::Library, viewport};
use bevy::prelude::*;
pub use layout::FileName;
use layout::full_screen;
pub use widgets::{Fonts, Input};
use widgets::{TreeIcon, column, gap, row, rule};

pub const LEFT: f32 = 270.;
pub const RIGHT: f32 = 346.;
pub const HEADER: f32 = 96.;
pub const FOOTER: f32 = 34.;
const BAR: Color = Color::srgb_u8(19, 23, 31);
const PANEL: Color = Color::srgb_u8(29, 35, 46);
const SURFACE: Color = Color::srgb_u8(44, 53, 68);
const HOVER: Color = Color::srgb_u8(59, 76, 94);
const MINT: Color = Color::srgb_u8(102, 228, 197);
const ACTIVE: Color = Color::srgb_u8(29, 76, 74);
const TEXT: Color = Color::srgb_u8(232, 238, 246);
const MUTED: Color = Color::srgb_u8(165, 181, 201);
const GOLD: Color = Color::srgb_u8(255, 192, 110);

pub struct PanelsPlugin;

impl Plugin for PanelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fonts>()
            .init_resource::<scene_assets::Search>()
            .add_observer(widgets::activate)
            .add_observer(hierarchy::mark)
            .add_systems(
                Update,
                (
                    layout::build,
                    toolbar::build,
                    scene_assets::filter,
                    widgets::interact,
                    layout::scroll_panels,
                )
                    .chain()
                    .after(viewport::guides),
            );
    }
}
