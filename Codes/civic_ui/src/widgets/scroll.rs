//! Scrollable areas and vertical scrollbar styling.
use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    input_focus::{FocusedInput, tab_navigation::TabIndex},
    prelude::*,
    ui::{OverflowAxis, ScrollPosition},
    ui_widgets::{ControlOrientation, ScrollArea, Scrollbar, ScrollbarThumb, observe},
};

use crate::{UiAssets, WHITE, pill_surface, raised_shadow};

/// A vertical scrollbar targeting an entity with `ScrollArea` and scroll overflow.
pub fn vertical_scrollbar(assets: &UiAssets, target: Entity) -> impl Bundle {
    (
        Scrollbar::new(target, ControlOrientation::Vertical, 24.0),
        Node {
            width: px(14),
            height: percent(100),
            flex_shrink: 0.0,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        pill_surface(assets.inset_pill.clone()),
        children![(
            ScrollbarThumb {
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(WHITE),
            raised_shadow(2.0, 5.0),
        )],
    )
}

/// Creates a scrollable viewport and scrollbar, returning the outer entity.
/// Place it under a `TabGroup` for keyboard access.
pub fn scroll_area(
    parent: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    height: f32,
    spawn_content: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    parent
        .spawn(Node {
            width: percent(100),
            height: px(height.max(0.0)),
            column_gap: px(10),
            ..default()
        })
        .with_children(|area| {
            let viewport = area
                .spawn((
                    ScrollArea,
                    TabIndex(0),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        height: percent(100),
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow {
                            x: OverflowAxis::Clip,
                            y: OverflowAxis::Scroll,
                        },
                        ..default()
                    },
                    observe(scroll_on_key),
                ))
                .with_children(spawn_content)
                .id();
            area.spawn(vertical_scrollbar(assets, viewport));
        })
        .id()
}

fn scroll_on_key(
    mut event: On<FocusedInput<KeyboardInput>>,
    mut areas: Query<(&ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
) {
    if event.input.state != ButtonState::Pressed {
        return;
    }
    let Ok((node, mut position)) = areas.get_mut(event.focused_entity) else {
        return;
    };
    let visible = node.size().y * node.inverse_scale_factor;
    let content = node.content_size().y * node.inverse_scale_factor;
    let max = (content - visible).max(0.0);
    let next = match event.input.key_code {
        KeyCode::ArrowUp => position.y - 32.0,
        KeyCode::ArrowDown => position.y + 32.0,
        KeyCode::PageUp => position.y - visible,
        KeyCode::PageDown => position.y + visible,
        KeyCode::Home => 0.0,
        KeyCode::End => max,
        _ => return,
    };
    position.y = next.clamp(0.0, max);
    event.propagate(false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::keyboard::Key;

    #[test]
    fn keyboard_scrolling_respects_the_content_bounds() {
        let mut app = App::new();
        let window = app.world_mut().spawn_empty().id();
        let viewport = app
            .world_mut()
            .spawn((
                ScrollArea,
                ComputedNode {
                    size: Vec2::new(100.0, 100.0),
                    content_size: Vec2::new(100.0, 350.0),
                    inverse_scale_factor: 1.0,
                    ..default()
                },
                observe(scroll_on_key),
            ))
            .id();

        for (key_code, expected) in [
            (KeyCode::ArrowDown, 32.0),
            (KeyCode::PageDown, 132.0),
            (KeyCode::End, 250.0),
            (KeyCode::PageDown, 250.0),
            (KeyCode::Home, 0.0),
            (KeyCode::ArrowUp, 0.0),
        ] {
            app.world_mut().trigger(FocusedInput::new(
                viewport,
                KeyboardInput {
                    key_code,
                    logical_key: Key::Character("".into()),
                    state: ButtonState::Pressed,
                    text: None,
                    repeat: false,
                    window,
                },
                window,
            ));
            assert_eq!(
                app.world().get::<ScrollPosition>(viewport).unwrap().y,
                expected
            );
        }
    }
}
