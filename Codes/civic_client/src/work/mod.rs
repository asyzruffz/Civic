mod field;
mod guidance;
mod props;
#[cfg(test)]
mod tests;
mod utility;
mod workspace;

pub(crate) use field::WorkFocus;
pub(crate) use guidance::Hint;
pub(crate) use workspace::work as workspace;

use crate::{flow::Screen, input::ControlSystems, panels::PanelSystems, session};
use bevy::prelude::*;

pub(crate) struct WorkPlugin;

impl Plugin for WorkPlugin {
    fn build(&self, app: &mut App) {
        session::install_gameplay(app);
        app.init_resource::<WorkFocus>()
            .add_systems(
                PreUpdate,
                field::operate
                    .after(ControlSystems::Sample)
                    .before(ControlSystems::Camera)
                    .run_if(in_state(Screen::Gameplay)),
            )
            .add_systems(
                Update,
                guidance::hint
                    .in_set(PanelSystems::Guidance)
                    .after(session::GameplayReplies)
                    .run_if(in_state(Screen::Gameplay)),
            )
            .add_systems(
                Update,
                props::display
                    .in_set(PanelSystems::Props)
                    .after(session::GameplayReplies)
                    .run_if(in_state(Screen::Gameplay)),
            )
            .add_systems(OnExit(Screen::Gameplay), |mut focus: ResMut<WorkFocus>| {
                *focus = WorkFocus::default();
            });
    }
}
