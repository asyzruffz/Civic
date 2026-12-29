use crate::{
    assets::{AssetStatus, ClientAssets, retry_loading},
    flow::{Screen, destination},
    input::{Action, BoundKeys},
    scene::{ClientScene, retry},
    session::Session,
};
use bevy::{
    input_focus::InputFocus,
    input_focus::tab_navigation::{TabGroup, TabIndex},
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_game::{GameData, SceneCatalog};
use civic_ui::{self as ui, UiAssets};

#[derive(Component)]
pub(super) struct LoadingEntity;

#[derive(Component)]
pub(super) struct LoadingMessage;

#[derive(Component)]
pub(super) enum LoadingStep {
    Busy,
    Retry,
}

pub(super) fn setup(mut commands: Commands, assets: Res<UiAssets>, data: Option<Res<GameData>>) {
    commands.spawn((LoadingEntity, Camera2d));
    commands
        .spawn((
            LoadingEntity,
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(ui::PAPER),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: px(640),
                max_width: percent(90),
                ..default()
            })
            .with_children(|wrapper| {
                wrapper.spawn(ui::panel(&assets)).with_children(|panel| {
                    panel.spawn(ui::career::row()).with_children(|row| {
                        row.spawn((ui::spinner(), LoadingStep::Busy));
                        if let Some(data) = data.as_deref() {
                            row.spawn(ui::text(
                                destination(data),
                                assets.bold.clone(),
                                22.,
                                ui::INK,
                            ));
                        }
                    });
                    panel.spawn((
                        ui::text("Loading the area…", assets.regular.clone(), 16.0, ui::INK),
                        LoadingMessage,
                        Node {
                            max_width: px(600),
                            ..default()
                        },
                    ));
                    panel.spawn((
                        ui::button(&assets, "Retry loading", ui::ButtonStyle::Primary),
                        LoadingStep::Retry,
                        TabIndex(0),
                        observe(
                            |_: On<Activate>,
                             mut commands: Commands,
                             server: Res<AssetServer>,
                             assets: Res<ClientAssets>,
                             mut status: ResMut<AssetStatus>,
                             catalog: Res<SceneCatalog>,
                             mut scene: ResMut<ClientScene>,
                             mut session: ResMut<Session>| {
                                retry_loading(&server, &assets, &mut status);
                                if session.error.is_some() {
                                    session.retry = true;
                                }
                                if scene.error.is_some() {
                                    retry(&mut commands, &mut scene, &catalog);
                                }
                            },
                        ),
                    ));
                    panel.spawn((
                        ui::text_link(&assets, "Back to Menu"),
                        TabIndex(0),
                        observe(|_: On<Activate>, mut next: ResMut<NextState<Screen>>| {
                            next.set(Screen::Title)
                        }),
                    ));
                });
            });
        });
}

pub(super) fn update(
    status: Res<AssetStatus>,
    session: Res<Session>,
    scene: Res<ClientScene>,
    mut messages: Query<&mut Text, With<LoadingMessage>>,
    mut next: ResMut<NextState<Screen>>,
    keys: BoundKeys,
    mut steps: Query<(&LoadingStep, &mut Node)>,
) {
    if keys.just_pressed(Action::Back) {
        next.set(Screen::Title);
        return;
    }
    let failed = session.error.is_some()
        || scene.error.is_some()
        || matches!(*status, AssetStatus::Failed(_));
    for (step, mut node) in &mut steps {
        let mode = if matches!(step, LoadingStep::Retry) == failed {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != mode {
            node.display = mode;
        }
    }
    if let Some(error) = &session.error {
        for mut text in &mut messages {
            text.0 = error.clone();
        }
        return;
    }
    if let Some(error) = &scene.error {
        for mut text in &mut messages {
            text.0 = format!("Scene loading failed: {error}");
        }
        return;
    }
    match &*status {
        AssetStatus::Ready if session.ready && session.scene_ready && scene.ready => {
            next.set(Screen::Gameplay)
        }
        AssetStatus::Ready if session.ready => {
            for mut text in &mut messages {
                text.0 = "Loading the scene…".into();
            }
        }
        AssetStatus::Ready => {
            for mut text in &mut messages {
                text.0 = "Starting the game server…".into();
            }
        }
        AssetStatus::Failed(error) => {
            for mut text in &mut messages {
                text.0 = error.clone();
            }
        }
        AssetStatus::Loading => {
            for mut text in &mut messages {
                text.0 = "Loading the area…".into();
            }
        }
    }
}

pub(super) fn cleanup(
    mut commands: Commands,
    roots: Query<Entity, With<LoadingEntity>>,
    mut focus: ResMut<InputFocus>,
) {
    focus.clear();
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
