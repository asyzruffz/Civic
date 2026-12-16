//! Attach a tooltip to any Bevy UI node by inserting [`Tooltip`].
use std::collections::HashSet;

use bevy::{
    input_focus::InputFocus,
    picking::{Pickable, hover::Hovered},
    prelude::*,
    text::LineBreak,
    ui::OverrideClip,
    ui_widgets::popover::{Popover, PopoverAlign, PopoverPlacement, PopoverSide},
};

use crate::{UiAssets, WHITE, raised_shadow, text};

/// Displays a short message near this UI node on hover or keyboard focus.
/// The bubble flips and shifts to fit the target camera's viewport.
///
/// Insert alongside a control, for example `(button(...), Tooltip::new("Help"))`.
/// Updating `message` updates the visible tooltip. Escape dismisses it until
/// hover and focus have both left the target. Add a `TabIndex` to controls that
/// should be reachable by keyboard.
#[derive(Component, Clone, Debug)]
#[require(Node, Hovered)]
pub struct Tooltip {
    pub message: String,
}

impl Tooltip {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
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

#[derive(Component)]
pub(crate) struct TooltipBubble;

/// Creates or updates the tooltip child while preserving the target's own children.
pub(crate) fn prepare_tooltips(
    mut commands: Commands,
    assets: Option<Res<UiAssets>>,
    targets: Query<(Entity, Ref<Tooltip>, Option<&Children>)>,
    bubbles: Query<&Children, With<TooltipBubble>>,
    mut labels: Query<&mut Text>,
) {
    let Some(assets) = assets else { return };
    for (target, tooltip, children) in &targets {
        let existing =
            children.and_then(|children| children.iter().find_map(|child| bubbles.get(child).ok()));
        if let Some(label_children) = existing {
            if tooltip.is_changed() {
                for child in label_children.iter() {
                    if let Ok(mut label) = labels.get_mut(child) {
                        **label = tooltip.message.clone();
                    }
                }
            }
        } else {
            commands.entity(target).with_children(|parent| {
                parent.spawn((
                    TooltipBubble,
                    Visibility::Hidden,
                    Pickable::IGNORE,
                    OverrideClip,
                    GlobalZIndex(100),
                    Popover {
                        positions: [
                            (PopoverSide::Top, PopoverAlign::Start),
                            (PopoverSide::Top, PopoverAlign::End),
                            (PopoverSide::Bottom, PopoverAlign::Start),
                            (PopoverSide::Bottom, PopoverAlign::End),
                            (PopoverSide::Right, PopoverAlign::Start),
                            (PopoverSide::Left, PopoverAlign::Start),
                        ]
                        .into_iter()
                        .map(|(side, align)| PopoverPlacement {
                            side,
                            align,
                            gap: 8.0,
                        })
                        .collect(),
                        // Let the viewport clamp add the margin after choosing a side,
                        // so a small horizontal shift does not force a side placement.
                        window_margin: 0.0,
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        max_width: px(220),
                        padding: UiRect::axes(px(10), px(6)),
                        border_radius: BorderRadius::all(px(6)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.21, 0.20, 0.18)),
                    raised_shadow(2.0, 5.0),
                    children![(
                        text(tooltip.message.clone(), assets.regular.clone(), 11.0, WHITE),
                        TextLayout::linebreak(LineBreak::WordOrCharacter),
                        Pickable::IGNORE,
                    )],
                ));
            });
        }
    }
}

/// Controls visibility and Escape dismissal without intercepting pointer input.
pub(crate) fn sync_tooltips(
    focus: Option<Res<InputFocus>>,
    keys: Res<ButtonInput<KeyCode>>,
    targets: Query<(Entity, &Hovered, Option<&Children>), With<Tooltip>>,
    descendants: Query<&Children>,
    mut bubbles: Query<&mut Visibility, With<TooltipBubble>>,
    mut dismissed: Local<HashSet<Entity>>,
) {
    let focused = focus.as_ref().and_then(|focus| focus.get());
    let mut active = HashSet::new();
    for (entity, hovered, children) in &targets {
        let is_focused = focused.is_some_and(|focused| {
            focused == entity
                || descendants
                    .iter_descendants(entity)
                    .any(|child| child == focused)
        });
        let is_active = hovered.get() || is_focused;
        if is_active {
            active.insert(entity);
        }
        if is_active && keys.just_pressed(KeyCode::Escape) {
            dismissed.insert(entity);
        }
        if let Some(children) = children {
            for child in children.iter() {
                if let Ok(mut visibility) = bubbles.get_mut(child) {
                    let desired = if is_active && !dismissed.contains(&entity) {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                    if *visibility != desired {
                        *visibility = desired;
                    }
                }
            }
        }
    }
    dismissed.retain(|entity| active.contains(entity));
}

/// Remove generated bubbles if the component is removed without despawning its target.
pub(crate) fn cleanup_tooltips(
    mut commands: Commands,
    mut removed: RemovedComponents<Tooltip>,
    targets: Query<&Children, Without<Tooltip>>,
    bubbles: Query<(), With<TooltipBubble>>,
) {
    for entity in removed.read() {
        if let Ok(children) = targets.get(entity) {
            for child in children.iter() {
                if bubbles.contains(child) {
                    commands.entity(child).despawn();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input_focus::FocusCause;

    fn assets() -> UiAssets {
        UiAssets {
            regular: default(),
            medium: default(),
            semibold: default(),
            bold: default(),
            raised: default(),
            base: default(),
            inset: default(),
            inset_pill: default(),
            pressed: default(),
            field: default(),
            primary: default(),
            primary_pill: default(),
            primary_hover: default(),
            primary_pressed: default(),
            outline: default(),
            secondary_hover: default(),
            check: default(),
            chevron_right_light: default(),
            search: default(),
            calendar: default(),
            info: default(),
        }
    }

    #[test]
    fn tooltip_tracks_interaction_updates_and_removal() {
        let mut app = App::new();
        app.insert_resource(assets())
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<InputFocus>()
            .add_systems(
                Update,
                (cleanup_tooltips, prepare_tooltips, sync_tooltips).chain(),
            );
        let target = app
            .world_mut()
            .spawn((Tooltip::new("First"), Hovered(true)))
            .id();
        app.update();
        let bubble = app.world().get::<Children>(target).unwrap()[0];
        let label = app.world().get::<Children>(bubble).unwrap()[0];
        let popover = app.world().get::<Popover>(bubble).unwrap();
        assert_eq!(popover.positions[0].side, PopoverSide::Top);
        assert!(
            popover
                .positions
                .iter()
                .any(|placement| placement.side == PopoverSide::Bottom)
        );
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Inherited
        );

        app.world_mut().get_mut::<Tooltip>(target).unwrap().message = "Updated".into();
        app.update();
        assert_eq!(app.world().get::<Text>(label).unwrap().0, "Updated");

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut().entity_mut(target).insert(Hovered(false));
        app.update();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(target, FocusCause::Navigated);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Inherited
        );

        app.world_mut().entity_mut(target).remove::<Tooltip>();
        app.update();
        assert!(app.world().get_entity(bubble).is_err());
    }
}
