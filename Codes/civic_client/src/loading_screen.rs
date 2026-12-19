use crate::{
    assets::{AssetStatus, ClientAssets, retry_loading},
    flow::Screen,
    session::Session,
};
use bevy::{
    input_focus::tab_navigation::{TabGroup, TabIndex},
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, UiAssets};

pub(crate) struct LoadingScreenPlugin;

#[derive(Component)]
struct LoadingEntity;

#[derive(Component)]
struct LoadingMessage;

impl Plugin for LoadingScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Loading), setup)
            .add_systems(Update, update.run_if(in_state(Screen::Loading)))
            .add_systems(OnExit(Screen::Loading), cleanup);
    }
}

fn setup(mut commands: Commands, assets: Res<UiAssets>) {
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
                    panel.spawn((
                        ui::text("Loading the market…", assets.regular.clone(), 16.0, ui::INK),
                        LoadingMessage,
                        Node {
                            max_width: px(600),
                            ..default()
                        },
                    ));
                    panel.spawn((
                        ui::button(&assets, "Retry loading", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(
                            |_: On<Activate>,
                             server: Res<AssetServer>,
                             assets: Res<ClientAssets>,
                             mut status: ResMut<AssetStatus>,
                             mut session: ResMut<Session>| {
                                retry_loading(&server, &assets, &mut status);
                                if session.error.is_some() {
                                    session.retry = true;
                                }
                            },
                        ),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Back to title", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(|_: On<Activate>, mut next: ResMut<NextState<Screen>>| {
                            next.set(Screen::Title)
                        }),
                    ));
                });
            });
        });
}

fn update(
    status: Res<AssetStatus>,
    session: Res<Session>,
    mut messages: Query<&mut Text, With<LoadingMessage>>,
    mut next: ResMut<NextState<Screen>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Screen::Title);
        return;
    }
    if let Some(error) = &session.error {
        for mut text in &mut messages {
            text.0 = error.clone();
        }
        return;
    }
    match &*status {
        AssetStatus::Ready if session.ready => next.set(Screen::Sandbox),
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
                text.0 = "Loading the market…".into();
            }
        }
    }
}

fn cleanup(
    mut commands: Commands,
    roots: Query<Entity, With<LoadingEntity>>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
) {
    focus.clear();
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
