use crate::{Checked, INK, UiAssets, WHITE, pill_surface, raised_shadow, text};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

#[derive(Component)]
pub(crate) struct SwitchTrack;

#[derive(Component)]
pub(crate) struct SwitchColor;

/// An independently toggleable switch. Read or update its `Checked` component.
pub fn switch(assets: &UiAssets, label: impl Into<String>, checked: bool) -> impl Bundle {
    (
        Button,
        Checked(checked),
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            min_height: px(30),
            ..default()
        },
        observe(|event: On<Activate>, mut values: Query<&mut Checked>| {
            if let Ok(mut value) = values.get_mut(event.entity) {
                value.0 = !value.0;
            }
        }),
        children![
            (
                SwitchTrack,
                Node {
                    width: px(44),
                    height: px(24),
                    padding: UiRect::all(px(3)),
                    border_radius: BorderRadius::MAX,
                    justify_content: if checked {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    ..default()
                },
                pill_surface(assets.inset_pill.clone()),
                children![
                    (
                        SwitchColor,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(3),
                            right: px(3),
                            top: px(3),
                            bottom: px(3),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        pill_surface(assets.primary_pill.clone()),
                        if checked {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        },
                    ),
                    (
                        Node {
                            width: px(18),
                            height: px(18),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(WHITE),
                        raised_shadow(2.0, 5.0)
                    )
                ]
            ),
            text(label, assets.regular.clone(), 13.0, INK)
        ],
    )
}

pub(crate) fn sync_switches(
    switches: Query<(&Checked, &Children), Changed<Checked>>,
    mut tracks: Query<&mut Node, With<SwitchTrack>>,
    mut switch_colors: Query<&mut Visibility, With<SwitchColor>>,
    children: Query<&Children>,
) {
    for (checked, descendants) in &switches {
        for child in descendants.iter() {
            if let Ok(mut node) = tracks.get_mut(child) {
                node.justify_content = if checked.0 {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::FlexStart
                };
                for part in children.iter_descendants(child) {
                    if let Ok(mut color) = switch_colors.get_mut(part) {
                        *color = if checked.0 {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };
                    }
                }
            }
        }
    }
}
