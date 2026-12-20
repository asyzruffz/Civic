//! The application's opening scene and its local menu state.

use bevy::{
    input_focus::{InputFocus, tab_navigation::TabGroup},
    picking::Pickable,
    prelude::*,
};
use civic_ui::{self as ui, UiAssets};

use crate::assets::ClientAssets;

use super::*;

pub(super) fn setup(
    mut commands: Commands,
    assets: Res<UiAssets>,
    catalog: Res<ClientAssets>,
    version: Res<AppVersion>,
) {
    let logo = catalog.title.clone();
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

pub(super) fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<TitleEntity>>,
    mut focus: ResMut<InputFocus>,
) {
    focus.clear();
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
