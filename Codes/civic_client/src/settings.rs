//! Shared settings dialog for application and gameplay menus.
use crate::{
    console::ConsoleToggle,
    input::{ControlSystems, GameplayInputBlocked},
};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, DialogInitialFocus, DialogState, NavigationSelection, UiAssets};

const CATEGORIES: [&str; 5] = ["General", "Control", "Graphics", "Visual", "Audio"];

pub(crate) struct SettingsPlugin;

#[derive(Resource, Default)]
pub(crate) struct SettingsMenu {
    pub open: bool,
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SettingsEscape;

#[derive(Component)]
struct SettingsDialog;

#[derive(Component)]
struct SettingsTabs;

#[derive(Component)]
struct SettingsBack;

#[derive(Component)]
struct SettingsPage(usize);

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsMenu>()
            .add_systems(Startup, setup)
            .add_systems(
                PreUpdate,
                (close_on_escape, block_input)
                    .chain()
                    .in_set(SettingsEscape)
                    .after(bevy::input::InputSystems)
                    .before(ConsoleToggle)
                    .before(ControlSystems::Sample),
            )
            .add_systems(Update, (sync_dialog, sync_pages));
    }
}

pub(crate) fn open(_: On<Activate>, mut settings: ResMut<SettingsMenu>) {
    settings.open = true;
}

fn setup(mut commands: Commands, assets: Res<UiAssets>) {
    commands
        .spawn((ui::dialog(), SettingsDialog))
        .insert(GlobalZIndex(110))
        .with_children(|root| {
            root.spawn(ui::dialog_panel(&assets))
                .insert(Node {
                    width: px(720),
                    max_width: percent(92),
                    height: px(510),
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
                                container.spawn((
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
                                ui::button(&assets, "Back", ui::ButtonStyle::Secondary),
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

fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<SettingsMenu>) {
    if settings.open && keys.just_pressed(KeyCode::Escape) {
        settings.open = false;
    }
}

fn block_input(settings: Res<SettingsMenu>, mut blocked: ResMut<GameplayInputBlocked>) {
    blocked.settings = settings.open;
}

fn sync_dialog(
    settings: Res<SettingsMenu>,
    mut dialogs: Query<&mut DialogState, With<SettingsDialog>>,
) {
    for mut dialog in &mut dialogs {
        dialog.open = settings.open;
    }
}

fn sync_pages(
    tabs: Query<&NavigationSelection, (With<SettingsTabs>, Changed<NavigationSelection>)>,
    mut pages: Query<(&SettingsPage, &mut Node)>,
) {
    let Ok(selection) = tabs.single() else {
        return;
    };
    for (page, mut node) in &mut pages {
        node.display = if page.0 == selection.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use civic_ui::NavigationItem;

    fn assets() -> UiAssets {
        UiAssets {
            regular: default(),
            medium: default(),
            semibold: default(),
            bold: default(),
            raised: default(),
            base: default(),
            inset: default(),
            pressed: default(),
            field: default(),
            primary: default(),
            primary_hover: default(),
            primary_pressed: default(),
            outline: default(),
            secondary_hover: default(),
            check: default(),
            search: default(),
            calendar: default(),
            info: default(),
        }
    }

    #[test]
    fn settings_buttons_switch_empty_pages_and_back_closes_dialog() {
        let mut app = App::new();
        app.insert_resource(assets())
            .init_resource::<SettingsMenu>()
            .add_systems(Startup, setup)
            .add_systems(Update, (sync_dialog, sync_pages));
        app.update();
        let opener = app.world_mut().spawn(observe(open)).id();
        app.world_mut().trigger(Activate { entity: opener });
        app.update();
        let mut dialog_query = app
            .world_mut()
            .query_filtered::<&DialogState, With<SettingsDialog>>();
        assert!(dialog_query.single(app.world()).unwrap().open);

        let mut tab_query = app.world_mut().query::<(Entity, &NavigationItem)>();
        let audio = tab_query
            .iter(app.world())
            .find(|(_, tab)| tab.0 == 4)
            .unwrap()
            .0;
        app.world_mut().trigger(Activate { entity: audio });
        app.update();
        let mut page_query = app
            .world_mut()
            .query::<(&SettingsPage, &Node, Option<&Children>)>();
        let pages: Vec<_> = page_query.iter(app.world()).collect();
        assert_eq!(pages.len(), CATEGORIES.len());
        for (page, node, children) in pages {
            assert_eq!(node.display == Display::Flex, page.0 == 4);
            assert!(children.is_none_or(Children::is_empty));
        }
        let mut back_query = app
            .world_mut()
            .query_filtered::<Entity, With<SettingsBack>>();
        let back = back_query.single(app.world()).unwrap();
        app.world_mut().trigger(Activate { entity: back });
        app.update();
        assert!(!app.world().resource::<SettingsMenu>().open);
        assert!(!dialog_query.single(app.world()).unwrap().open);
    }

    #[test]
    fn escape_closes_settings_and_releases_gameplay_input() {
        let mut app = App::new();
        app.insert_resource(SettingsMenu { open: true })
            .init_resource::<GameplayInputBlocked>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (close_on_escape, block_input).chain());
        app.update();
        assert!(app.world().resource::<GameplayInputBlocked>().settings);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<SettingsMenu>().open);
        assert!(!app.world().resource::<GameplayInputBlocked>().settings);
    }
}
