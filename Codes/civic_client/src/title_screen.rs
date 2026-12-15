//! The application's opening scene and its local menu state.
use bevy::{
    app::AppExit,
    input_focus::{
        FocusCause, InputFocus,
        tab_navigation::{TabGroup, TabIndex},
    },
    picking::Pickable,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, ButtonStyle, UiAssets};

use crate::app_info;
use crate::flow::Screen;

pub struct TitleScreenPlugin {
    pub version: &'static str,
}

#[derive(Resource)]
struct AppVersion(&'static str);

#[derive(Component)]
struct TitleEntity;

impl Plugin for TitleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AppVersion(self.version))
            .init_resource::<MenuView>()
            .add_systems(OnEnter(Screen::Title), setup)
            .add_systems(OnExit(Screen::Title), cleanup)
            .add_systems(Update, sync_menu_view.run_if(in_state(Screen::Title)));
    }
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
enum MenuView {
    #[default]
    Main,
    About,
}

#[derive(Component)]
struct MenuPanel(MenuView);

#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct SettingsButton;

#[derive(Component)]
struct AboutButton;

#[derive(Component)]
struct BackButton;

fn setup(mut commands: Commands, server: Res<AssetServer>, version: Res<AppVersion>) {
    let assets = UiAssets::load(&server);
    let logo = server.load("Images/Title.png");
    commands.insert_resource(assets.clone());
    commands.insert_resource(MenuView::Main);
    commands.spawn((Camera2d, TitleEntity));

    commands
        .spawn((
            TitleEntity,
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(32)),
                row_gap: px(32),
                ..default()
            },
            BackgroundColor(ui::PAPER),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(logo),
                Pickable::IGNORE,
                Node {
                    width: percent(100),
                    max_width: px(560),
                    aspect_ratio: Some(777.0 / 276.0),
                    ..default()
                },
            ));
            root.spawn(Node {
                width: px(340),
                max_width: percent(100),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|menu| {
                menu.spawn((
                    MenuPanel(MenuView::Main),
                    Node {
                        width: percent(100),
                        ..default()
                    },
                ))
                .with_children(|container| {
                    container
                        .spawn(ui::panel(&assets))
                        .with_children(|panel| spawn_main_menu(panel, &assets));
                });
                menu.spawn((
                    MenuPanel(MenuView::About),
                    Node {
                        width: percent(100),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|container| {
                    container
                        .spawn(ui::panel(&assets))
                        .with_children(|panel| spawn_about(panel, &assets, version.0));
                });
            });
            root.spawn((
                ui::text(
                    format!("v{}", version.0),
                    assets.medium.clone(),
                    11.0,
                    ui::MUTED,
                ),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(24),
                    bottom: px(20),
                    ..default()
                },
            ));
        });
}

fn spawn_main_menu(panel: &mut ChildSpawnerCommands, assets: &UiAssets) {
    panel.spawn((
        ui::button(assets, "Play", ButtonStyle::Primary),
        PlayButton,
        TabIndex(0),
        observe(|_: On<Activate>, mut next: ResMut<NextState<Screen>>| next.set(Screen::Sandbox)),
    ));
    panel.spawn((
        ui::button(assets, "Settings", ButtonStyle::Secondary),
        SettingsButton,
        TabIndex(0),
        observe(|_: On<Activate>, mut view: ResMut<MenuView>| *view = MenuView::About),
    ));
    panel
        .spawn(Node {
            width: percent(100),
            column_gap: px(10),
            ..default()
        })
        .with_children(|actions| {
            actions.spawn((
                ui::button(assets, "About", ButtonStyle::Secondary),
                AboutButton,
                TabIndex(0),
                observe(|_: On<Activate>, mut view: ResMut<MenuView>| *view = MenuView::About),
            ));
            actions.spawn((
                ui::button(assets, "Quit", ButtonStyle::Secondary),
                TabIndex(0),
                observe(|_: On<Activate>, mut commands: Commands| {
                    commands.write_message(AppExit::Success);
                }),
            ));
        });
}

fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<TitleEntity>>,
    mut focus: ResMut<InputFocus>,
) {
    focus.clear();
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

fn spawn_about(panel: &mut ChildSpawnerCommands, assets: &UiAssets, version: &str) {
    panel.spawn(ui::text(
        format!("About {}", app_info::NAME),
        assets.bold.clone(),
        20.0,
        ui::INK,
    ));
    panel.spawn(ui::text(
        format!("{} {}", app_info::NAME, app_info::DESCRIPTION),
        assets.regular.clone(),
        14.0,
        ui::INK,
    ));
    panel.spawn(ui::text(
        format!("Version {version}"),
        assets.medium.clone(),
        12.0,
        ui::MUTED,
    ));
    panel.spawn(ui::text(
        format!("© {} {}", app_info::COPYRIGHT_YEAR, app_info::DEVELOPER),
        assets.regular.clone(),
        12.0,
        ui::MUTED,
    ));
    panel
        .spawn(Node {
            column_gap: px(8),
            row_gap: px(4),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|contact| {
            contact.spawn((
                ui::browser_link(assets, "Website", app_info::WEBSITE),
                TabIndex(0),
            ));
            contact.spawn(ui::text("·", assets.regular.clone(), 12.0, ui::MUTED));
            contact.spawn((
                ui::browser_link(assets, "Support Email", app_info::SUPPORT_EMAIL),
                TabIndex(0),
            ));
        });
    panel
        .spawn(Node {
            column_gap: px(8),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|links| {
            links.spawn((
                ui::browser_link(assets, "Privacy Policy", app_info::PRIVACY_POLICY),
                TabIndex(0),
            ));
            links.spawn(ui::text("·", assets.regular.clone(), 12.0, ui::MUTED));
            links.spawn((
                ui::browser_link(assets, "Terms of Service", app_info::TERMS_OF_SERVICE),
                TabIndex(0),
            ));
        });
    panel.spawn((
        ui::button(assets, "Back", ButtonStyle::Secondary),
        BackButton,
        TabIndex(0),
        observe(|_: On<Activate>, mut view: ResMut<MenuView>| *view = MenuView::Main),
    ));
}

fn sync_menu_view(
    view: Res<MenuView>,
    mut panels: Query<(&MenuPanel, &mut Node)>,
    about: Query<Entity, With<AboutButton>>,
    back: Query<Entity, With<BackButton>>,
    mut focus: ResMut<InputFocus>,
) {
    if !view.is_changed() {
        return;
    }
    for (panel, mut node) in &mut panels {
        node.display = if panel.0 == *view {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !view.is_added() {
        let target = match *view {
            MenuView::Main => about.single(),
            MenuView::About => back.single(),
        };
        if let Ok(entity) = target {
            focus.set(entity, FocusCause::Navigated);
        }
    }
}
