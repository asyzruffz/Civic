use super::{
    SettingsMenu,
    storage::{GameSettings, SettingsStorage},
};
use crate::input::{Action, KeyBindings};
use bevy::{
    input_focus::{InputFocus, tab_navigation::TabIndex},
    prelude::*,
    ui_widgets::{Activate, ScrollIntoView, observe},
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

#[derive(Component)]
pub(super) struct ControlScroll;

#[derive(Component)]
pub(super) struct ControlFooter;

#[derive(Component)]
pub(super) struct ResetAllButton;

pub(super) fn setup(page: &mut ChildSpawnerCommands, assets: &UiAssets) {
    page.spawn(Node {
        width: percent(100),
        height: percent(100),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(16)),
        row_gap: px(6),
        ..default()
    })
    .with_children(|container| {
        let scroll = ui::scroll_area(container, assets, 0.0, |viewport| {
            viewport
                .spawn(Node {
                    width: percent(100),
                    padding: UiRect::right(px(8)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|list| {
                    for action in Action::REBINDABLE {
                        let section = match action {
                            Action::Forward => Some("Movement"),
                            Action::Interact => Some("Interaction"),
                            _ => None,
                        };
                        if let Some(title) = section {
                            list.spawn((
                                ui::text(title, assets.bold.clone(), 16.0, ui::INK),
                                Node {
                                    margin: UiRect::vertical(px(6)),
                                    ..default()
                                },
                            ));
                        }
                        binding_row(list, assets, action);
                    }
                });
        });
        // Let the shared scroll area fill the space above the fixed footer.
        container.commands().entity(scroll).insert((
            ControlScroll,
            Node {
                width: percent(100),
                padding: UiRect::all(px(0)),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(10),
                ..default()
            },
        ));
        container
            .spawn((
                ControlFooter,
                Node {
                    width: percent(100),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    ..default()
                },
            ))
            .with_children(|footer| {
                footer.spawn((
                    ui::text(
                        "Choose an action to change its key.",
                        assets.regular.clone(),
                        12.0,
                        ui::INK,
                    ),
                    Node {
                        flex_grow: 1.0,
                        min_width: px(0),
                        align_self: AlignSelf::FlexEnd,
                        ..default()
                    },
                    BindingMessage,
                ));
                footer.spawn((
                    ui::button(assets, "Reset all", ui::ButtonStyle::Secondary),
                    ResetAllButton,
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
    });
}

fn binding_row(list: &mut ChildSpawnerCommands, assets: &UiAssets, action: Action) {
    list.spawn(Node {
        width: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(10),
        flex_shrink: 0.0,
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
                     bindings: Res<KeyBindings>,
                     mut state: ResMut<RebindState>| {
                        if let Ok(button) = buttons.get(event.entity) {
                            state.pending = Some(button.0);
                            state.message = format!(
                                "Press a key, or {} to cancel.",
                                bindings.label(Action::Back)
                            );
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
    if bindings.just_pressed(Action::Back, &keys) {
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
        Err(message) => {
            state.message = format!(
                "{message} Choose another key or press {}.",
                bindings.label(Action::Back)
            )
        }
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
            if let Ok(mut text) = texts.get_mut(child)
                && text.0 != label
            {
                text.0 = label.clone();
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

type BindingControl = Or<(With<BindingButton>, With<ResetButton>)>;

pub(super) fn reveal_focused_binding(
    focus: Res<InputFocus>,
    buttons: Query<(), BindingControl>,
    mut commands: Commands,
) {
    if focus.is_changed()
        && let Some(entity) = focus.get().filter(|entity| buttons.contains(*entity))
    {
        commands.trigger(ScrollIntoView { entity });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input_focus::FocusCause;

    #[derive(Resource, Default)]
    struct Revealed(Vec<Entity>);

    #[test]
    fn focusing_a_binding_requests_that_it_be_scrolled_into_view() {
        let mut app = App::new();
        app.init_resource::<InputFocus>()
            .init_resource::<Revealed>()
            .add_observer(
                |event: On<ScrollIntoView>, mut revealed: ResMut<Revealed>| {
                    revealed.0.push(event.entity);
                },
            )
            .add_systems(Update, reveal_focused_binding);
        let button = app.world_mut().spawn(BindingButton(Action::Forward)).id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(button, FocusCause::Navigated);
        app.update();
        assert_eq!(app.world().resource::<Revealed>().0, vec![button]);
        app.update();
        assert_eq!(app.world().resource::<Revealed>().0, vec![button]);
    }
}
