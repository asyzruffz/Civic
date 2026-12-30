use super::{PanelRoot, View};
use bevy::prelude::*;

pub(crate) fn modal(
    v: &View,
    commands: &mut Commands,
    draw: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    let mut backdrop = commands.spawn((
        PanelRoot,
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
