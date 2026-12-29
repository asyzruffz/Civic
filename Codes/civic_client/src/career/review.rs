//! Preview consequences against the same rules used by the authority.
use super::{desk::Control, view::View};
use bevy::prelude::*;
use civic_game::{CareerAction, Location};
use civic_ui::GameplayIcon as Icon;

pub(super) fn modal(
    v: &View,
    commands: &mut Commands,
    draw: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    let mut backdrop = commands.spawn((
        super::desk::CareerRoot,
        bevy::input_focus::tab_navigation::TabGroup::modal(),
        GlobalZIndex(100),
        BackgroundColor(Color::srgba(0.04, 0.09, 0.09, 0.52)),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    ));
    backdrop.with_children(|layer| {
        layer
            .spawn((
                civic_ui::GameplaySurface::Panel.image(v.assets),
                Node {
                    width: px(488),
                    max_height: percent(96),
                    padding: UiRect::all(px(42)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                },
            ))
            .with_children(|card| {
                card.spawn((
                    bevy::ui_widgets::ScrollArea,
                    Node {
                        overflow: Overflow::scroll_y(),
                        min_height: px(0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(10),
                        ..default()
                    },
                ))
                .with_children(|viewport| {
                    viewport
                        .spawn(civic_ui::career::column(10.))
                        .with_children(draw);
                });
            });
    });
    backdrop.id()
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
                    format!(
                        "Bag   •   {} free after confirmation",
                        after.inventory.space(v.data, Location::Bag).free()
                    ),
                );
                v.button(p, confirm, Control::Submit(action), true);
            }
            Err(error) => v.body(p, error.reason()),
        }
        v.link(p, "Cancel", Control::CancelReview);
    })
}
