use super::{
    SettingsMenu,
    storage::{GameSettings, SettingsStorage},
};
use crate::input::{Action, KeyBindings};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, UiAssets};

#[derive(Resource, Default)]
pub(super) struct RebindState {
    pub pending: Option<Action>,
    message: String,
}

#[derive(Component)]
pub(super) struct BindingButton(pub Action);

#[derive(Component)]
pub(super) struct ResetButton(pub Action);

#[derive(Component)]
pub(super) struct BindingMessage;

pub(super) fn setup(page: &mut ChildSpawnerCommands, assets: &UiAssets) {
    page.spawn(Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(16)),
        row_gap: px(6),
        ..default()
    })
    .with_children(|list| {
        list.spawn(ui::text("Movement", assets.bold.clone(), 16.0, ui::INK));
        for action in Action::ALL {
            list.spawn(Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    ui::text(action.label(), assets.medium.clone(), 14.0, ui::INK),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
                row.spawn(ui::button(assets, "", ui::ButtonStyle::Secondary))
                    .insert((
                        Node {
                            width: px(190),
                            min_width: px(145),
                            height: px(40),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BindingButton(action),
                        TabIndex(0),
                        observe(
                            |event: On<Activate>,
                             buttons: Query<&BindingButton>,
                             mut state: ResMut<RebindState>| {
                                if let Ok(button) = buttons.get(event.entity) {
                                    state.pending = Some(button.0);
                                    state.message = "Press a key, or Escape to cancel.".into();
                                }
                            },
                        ),
                    ));
                row.spawn(ui::button(assets, "Reset", ui::ButtonStyle::Secondary))
                    .insert((
                        Node {
                            width: px(90),
                            min_width: px(90),
                            height: px(40),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        ResetButton(action),
                        TabIndex(0),
                        observe(
                            |event: On<Activate>,
                             buttons: Query<&ResetButton>,
                             mut bindings: ResMut<KeyBindings>,
                             mut settings: ResMut<GameSettings>,
                             storage: Res<SettingsStorage>,
                             mut state: ResMut<RebindState>| {
                                if let Ok(button) = buttons.get(event.entity) {
                                    state.pending = None;
                                    state.message = match bindings.reset(button.0) {
                                        Ok(()) => save_message(
                                            &storage,
                                            &mut settings,
                                            &bindings,
                                            "Control reset.",
                                        ),
                                        Err(message) => message,
                                    };
                                }
                            },
                        ),
                    ));
            });
        }
        list.spawn(Node {
            width: percent(100),
            justify_content: JustifyContent::FlexEnd,
            ..default()
        })
        .with_children(|footer| {
            footer.spawn((
                ui::button(assets, "Reset all", ui::ButtonStyle::Secondary),
                TabIndex(0),
                observe(
                    |_: On<Activate>,
                     mut bindings: ResMut<KeyBindings>,
                     mut settings: ResMut<GameSettings>,
                     storage: Res<SettingsStorage>,
                     mut state: ResMut<RebindState>| {
                        *bindings = KeyBindings::default();
                        state.pending = None;
                        state.message =
                            save_message(&storage, &mut settings, &bindings, "Controls reset.");
                    },
                ),
            ));
        });
        list.spawn((
            ui::text(
                "Choose an action to change its key.",
                assets.regular.clone(),
                12.0,
                ui::INK,
            ),
            BindingMessage,
        ));
    });
}

fn save_message(
    storage: &SettingsStorage,
    settings: &mut GameSettings,
    bindings: &KeyBindings,
    success: &str,
) -> String {
    settings.controls = bindings.clone();
    match storage.save(settings) {
        Ok(()) => success.into(),
        Err(error) => {
            warn!("Could not save settings: {error}");
            "Controls changed, but could not be saved.".into()
        }
    }
}

pub(super) fn capture(
    keys: Res<ButtonInput<KeyCode>>,
    menu: Res<SettingsMenu>,
    mut state: ResMut<RebindState>,
    mut bindings: ResMut<KeyBindings>,
    mut settings: ResMut<GameSettings>,
    storage: Res<SettingsStorage>,
) {
    if !menu.open {
        state.pending = None;
        return;
    }
    let Some(action) = state.pending else { return };
    if keys.just_pressed(KeyCode::Escape) {
        state.pending = None;
        state.message = "Key change canceled.".into();
        return;
    }
    let Some(key) = keys.get_just_pressed().copied().min() else {
        return;
    };
    match bindings.bind(action, key) {
        Ok(()) => {
            state.pending = None;
            state.message = save_message(&storage, &mut settings, &bindings, "Control saved.");
        }
        Err(message) => state.message = format!("{message} Choose another key or press Escape."),
    }
}

pub(super) fn sync(
    bindings: Res<KeyBindings>,
    state: Res<RebindState>,
    buttons: Query<(&BindingButton, &Children)>,
    mut texts: Query<&mut Text, Without<BindingMessage>>,
    mut messages: Query<&mut Text, With<BindingMessage>>,
) {
    for (button, children) in &buttons {
        let label = if state.pending == Some(button.0) {
            "Press a key...".into()
        } else {
            bindings.label(button.0)
        };
        for child in children.iter() {
            if let Ok(mut text) = texts.get_mut(child) {
                if text.0 != label {
                    text.0 = label.clone();
                }
            }
        }
    }
    for mut text in &mut messages {
        let message = if state.message.is_empty() {
            "Choose an action to change its key."
        } else {
            &state.message
        };
        if text.0 != message {
            text.0 = message.to_owned();
        }
    }
}
