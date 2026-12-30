//! Preview consequences against the same rules used by the authority.
use crate::panels::{Control, PanelNavigation, View, modal};
use bevy::prelude::*;
use civic_game::{CareerAction, Location};
use civic_ui::GameplayIcon as Icon;

#[derive(Resource, Default)]
pub(super) struct ReviewState {
    action: Option<CareerAction>,
    navigation: u64,
}

impl ReviewState {
    pub fn open(&mut self, panel_navigation: &PanelNavigation, action: CareerAction) {
        self.action = Some(action);
        self.navigation = panel_navigation.revision();
    }

    pub fn current(&self, panel_navigation: &PanelNavigation) -> Option<CareerAction> {
        (self.navigation == panel_navigation.revision())
            .then_some(self.action)
            .flatten()
    }

    pub fn clear(&mut self) {
        self.action = None;
    }
}

pub(super) fn assignment_changed(
    event: On<crate::session::AssignmentChanged>,
    mut review: ResMut<ReviewState>,
) {
    if event.ended {
        review.clear();
    }
}

pub(super) fn dialog(v: &View, commands: &mut Commands, action: CareerAction) -> Entity {
    modal(v, commands, |p| {
        let confirm = match action {
            CareerAction::Switch(role) => {
                v.heading(
                    p,
                    v.icon(role),
                    format!("Switch to {}", role.profile(v.data).name),
                );
                "Switch profession"
            }
            CareerAction::Begin(role, kit) => {
                v.heading(
                    p,
                    v.icon(role),
                    format!("Switch to {}", role.profile(v.data).name),
                );
                let seconds = v.data.rules.window_seconds;
                v.accent(
                    p,
                    format!("{}   •   {}:{:02}", kit.label(), seconds / 60, seconds % 60),
                );
                "Switch and start"
            }
            CareerAction::Release => {
                v.heading(p, Icon::Journal, "Release work");
                if let Some(job) = &v.career.job {
                    v.accent(
                        p,
                        format!(
                            "Kept   •   {} XP   /   {} practice",
                            job.field.paid_xp, job.field.paid_practice
                        ),
                    );
                }
                "Release work"
            }
            _ => return,
        };
        let mut after = v.career.clone();
        match after.apply(v.data, action, civic_game::now_seconds(), 0) {
            Ok(()) => {
                for item in v.career.inventory.items() {
                    let change = match after.inventory.get(item.id) {
                        None => "Returned".to_string(),
                        Some(i) if i.location != item.location => match i.location {
                            Location::Rack(_) => "Returned to rack".into(),
                            Location::Primary | Location::Utility => "Equipped".into(),
                            Location::Bag => "To bag".into(),
                            Location::Locker => "To locker".into(),
                            Location::Tray => "To tray".into(),
                        },
                        Some(i) if i.reserved < item.reserved => "Reservation released".into(),
                        _ => continue,
                    };
                    v.body(p, format!("{}   •   {change}", item.kind.name(v.data)));
                }
                v.note(
                    p,
                    crate::inventory::load(v, &after.inventory, Location::Bag),
                );
                v.button(p, confirm, Control::Submit(action), true);
            }
            Err(error) => v.body(p, error.reason()),
        }
        v.link(p, "Cancel", Control::CancelReview);
    })
}
