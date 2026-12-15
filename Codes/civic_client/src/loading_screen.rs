use crate::{
    assets::{AssetStatus, ClientAssets, retry_loading},
    flow::Screen,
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
                        ui::text(
                            "Loading character and animations…",
                            assets.regular.clone(),
                            16.0,
                            ui::INK,
                        ),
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
                             mut status: ResMut<AssetStatus>| {
                                retry_loading(&server, &assets, &mut status);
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
    mut messages: Query<&mut Text, With<LoadingMessage>>,
    mut next: ResMut<NextState<Screen>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Screen::Title);
        return;
    }
    match &*status {
        AssetStatus::Ready => next.set(Screen::Sandbox),
        AssetStatus::Failed(error) => {
            for mut text in &mut messages {
                text.0 = error.clone();
            }
        }
        AssetStatus::Loading => {
            for mut text in &mut messages {
                text.0 = "Loading character and animations…".into();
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
