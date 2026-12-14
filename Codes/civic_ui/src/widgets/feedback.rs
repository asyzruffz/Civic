use crate::{
    ButtonStyle, INK, MUTED, TEAL, UiAssets, WHITE, button, icon, raised_shadow, surface, text,
};
use bevy::{
    input_focus::{
        FocusCause, InputFocus,
        tab_navigation::{TabGroup, TabIndex},
    },
    prelude::*,
    ui_widgets::{Activate, observe},
};

#[derive(Component, Default)]
pub struct ModalState {
    pub open: bool,
    /// Last decision; clear this before reopening.
    pub result: Option<bool>,
}

#[derive(Component, Default)]
pub(crate) struct ModalFocus {
    was_open: bool,
    previous: Option<Entity>,
}

#[derive(Component)]
pub(crate) struct ModalInitialFocus;

/// Full-window confirmation layer. Change `ModalState::open` to show it and read `result`.
/// Focus moves to Cancel on opening and returns to the prior control on closing.
pub fn confirmation_modal(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    (ModalState::default(), ModalFocus::default(), TabGroup::default(), Visibility::Hidden, GlobalZIndex(100), Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: percent(100), height: percent(100), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, BackgroundColor(Color::srgba(0.12,0.16,0.14,0.45)), children![
        (Node { width: px(360), padding: UiRect::all(px(22)), flex_direction: FlexDirection::Column, row_gap: px(14), border_radius: BorderRadius::all(px(16)), ..default() }, surface(assets.raised.clone(), 20.0), raised_shadow(7.0, 15.0), children![
            text(title,assets.bold.clone(),20.0,INK), text(detail,assets.regular.clone(),14.0,MUTED),
            (Node { column_gap: px(8), justify_content: JustifyContent::FlexEnd, ..default() }, children![
                (button(assets,"Cancel",ButtonStyle::Secondary), ModalInitialFocus, TabIndex(0), observe(|event: On<Activate>, parents: Query<&ChildOf>, mut modals: Query<&mut ModalState>| { resolve_modal(event.entity, false, &parents, &mut modals); })),
                (button(assets,"Confirm",ButtonStyle::Primary), TabIndex(0), observe(|event: On<Activate>, parents: Query<&ChildOf>, mut modals: Query<&mut ModalState>| { resolve_modal(event.entity, true, &parents, &mut modals); }))
            ])
        ])
    ])
}

fn resolve_modal(
    entity: Entity,
    value: bool,
    parents: &Query<&ChildOf>,
    modals: &mut Query<&mut ModalState>,
) {
    let mut current = entity;
    while let Ok(parent) = parents.get(current) {
        current = parent.parent();
        if let Ok(mut state) = modals.get_mut(current) {
            state.result = Some(value);
            state.open = false;
            break;
        }
    }
}

pub(crate) fn close_modal_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<InputFocus>,
    children: Query<&Children>,
    initial_focus: Query<(), With<ModalInitialFocus>>,
    mut modals: Query<(Entity, &mut ModalState, &mut ModalFocus, &mut Visibility)>,
) {
    for (entity, mut state, mut modal_focus, mut visible) in &mut modals {
        if state.open && keys.just_pressed(KeyCode::Escape) {
            state.open = false;
            state.result = Some(false);
        }
        *visible = if state.open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if state.open && !modal_focus.was_open {
            modal_focus.previous = focus.get();
            if let Some(target) = children
                .iter_descendants(entity)
                .find(|child| initial_focus.contains(*child))
            {
                focus.set(target, FocusCause::Navigated);
            }
        } else if !state.open && modal_focus.was_open {
            if let Some(previous) = modal_focus.previous.take() {
                focus.set(previous, FocusCause::Navigated);
            } else {
                focus.clear();
            }
        }
        modal_focus.was_open = state.open;
    }
}

#[derive(Component)]
pub(crate) struct Spinner;

/// A rotating loading indicator.
pub fn spinner() -> impl Bundle {
    (
        Spinner,
        Node {
            width: px(22),
            height: px(22),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BorderColor {
            top: TEAL,
            right: TEAL,
            bottom: Color::srgba(0.05, 0.38, 0.37, 0.2),
            left: Color::srgba(0.05, 0.38, 0.37, 0.2),
        },
    )
}

pub(crate) fn animate_spinners(
    time: Res<Time>,
    mut spinners: Query<&mut UiTransform, With<Spinner>>,
) {
    for mut transform in &mut spinners {
        transform.rotation = Rot2::radians(time.elapsed_secs() * 4.0);
    }
}

pub fn tooltip(assets: &UiAssets, message: impl Into<String>) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(10), px(6)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.21, 0.20, 0.18)),
        raised_shadow(2.0, 5.0),
        children![text(message, assets.regular.clone(), 11.0, WHITE)],
    )
}

pub fn empty_state(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    (
        Node {
            width: percent(100),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            padding: UiRect::all(px(8)),
            ..default()
        },
        children![
            icon(assets.search.clone(), 36.0),
            text(title, assets.semibold.clone(), 14.0, INK),
            text(detail, assets.regular.clone(), 11.0, MUTED)
        ],
    )
}

/// Toast uses the same status presentation as an alert and can be stacked by the caller.
pub fn toast(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    crate::alert(assets, title, detail, false)
}
