//! Shared settings dialog for application and gameplay menus.

use super::*;
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, DialogInitialFocus, DialogState, UiAssets};

pub(super) fn setup(
    mut commands: Commands,
    assets: Res<UiAssets>,
    settings: Option<Res<GameSettings>>,
) {
    commands
        .spawn((ui::dialog(), SettingsDialog))
        .insert(GlobalZIndex(110))
        .with_children(|root| {
            root.spawn(ui::dialog_panel(&assets))
                .insert(Node {
                    width: px(720),
                    max_width: percent(92),
                    height: px(560),
                    max_height: percent(90),
                    padding: UiRect::all(px(24)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(18),
                    border_radius: BorderRadius::all(px(16)),
                    ..default()
                })
                .with_children(|panel| {
                    panel
                        .spawn(Node {
                            width: percent(100),
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|container| {
                            container
                                .spawn((ui::tabs_group(&assets, 0), SettingsTabs))
                                .with_children(|tabs| {
                                    for (index, label) in CATEGORIES.iter().enumerate() {
                                        let mut tab = tabs.spawn((
                                            ui::navigation_item(&assets, *label, index, index == 0),
                                            TabIndex(0),
                                        ));
                                        if index == 0 {
                                            tab.insert(DialogInitialFocus);
                                        }
                                    }
                                });
                        });
                    panel
                        .spawn((
                            Node {
                                width: percent(100),
                                flex_grow: 1.0,
                                min_height: px(100),
                                border_radius: BorderRadius::all(px(12)),
                                ..default()
                            },
                            ui::surface(assets.inset.clone(), 20.0),
                        ))
                        .with_children(|container| {
                            for index in 0..CATEGORIES.len() {
                                let mut page = container.spawn((
                                    SettingsPage(index),
                                    Node {
                                        width: percent(100),
                                        height: percent(100),
                                        display: if index == 0 {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        ..default()
                                    },
                                ));
                                if index == 1 {
                                    page.with_children(|page| controls::setup(page, &assets));
                                } else {
                                    page.with_children(|page| {
                                        preferences::draw(
                                            page,
                                            &assets,
                                            index,
                                            settings
                                                .as_ref()
                                                .map(|s| s.preferences)
                                                .unwrap_or_default(),
                                        )
                                    });
                                }
                            }
                        });
                    panel
                        .spawn(Node {
                            width: percent(100),
                            justify_content: JustifyContent::FlexEnd,
                            ..default()
                        })
                        .with_children(|actions| {
                            actions.spawn((
                                ui::text_link(&assets, "Back"),
                                SettingsBack,
                                TabIndex(0),
                                observe(|_: On<Activate>, mut settings: ResMut<SettingsMenu>| {
                                    settings.open = false
                                }),
                            ));
                        });
                });
        });
}

pub(super) fn sync_dialog(
    settings: Res<SettingsMenu>,
    mut dialogs: Query<&mut DialogState, With<SettingsDialog>>,
) {
    for mut dialog in &mut dialogs {
        dialog.open = settings.open;
    }
}
