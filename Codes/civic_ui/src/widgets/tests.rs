mod dialog_tests {
    use super::super::dialog::*;
    use bevy::{
        input_focus::{FocusCause, InputFocus, tab_navigation::TabGroup},
        prelude::*,
    };

    #[test]
    fn dialog_focus_visibility_and_restore_follow_open_state() {
        let mut app = App::new();
        app.init_resource::<InputFocus>()
            .add_systems(Update, sync_dialogs);
        let previous = app.world_mut().spawn_empty().id();
        let dialog = app.world_mut().spawn(dialog()).id();
        let initial = app
            .world_mut()
            .spawn((DialogInitialFocus, ChildOf(dialog)))
            .id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(previous, FocusCause::Navigated);
        app.world_mut().get_mut::<DialogState>(dialog).unwrap().open = true;
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(initial));
        assert_eq!(
            *app.world().get::<Visibility>(dialog).unwrap(),
            Visibility::Inherited
        );
        assert!(app.world().get::<TabGroup>(dialog).unwrap().modal);
        app.world_mut().get_mut::<DialogState>(dialog).unwrap().open = false;
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(previous));
        assert_eq!(
            *app.world().get::<Visibility>(dialog).unwrap(),
            Visibility::Hidden
        );
    }
}

mod scroll_tests {
    use super::super::scroll::*;
    use bevy::input::keyboard::Key;
    use bevy::{
        input::{ButtonState, keyboard::KeyboardInput},
        input_focus::FocusedInput,
        prelude::*,
        ui::ScrollPosition,
        ui_widgets::{ControlOrientation, ScrollArea, Scrollbar, observe},
    };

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

    #[test]
    fn scrollbar_appears_only_when_content_overflows() {
        let mut app = App::new();
        app.add_systems(Update, sync_scrollbar_visibility);
        let viewport = app
            .world_mut()
            .spawn((
                ScrollArea,
                ComputedNode {
                    size: Vec2::new(100.0, 100.0),
                    content_size: Vec2::new(100.0, 80.0),
                    inverse_scale_factor: 1.0,
                    ..default()
                },
            ))
            .id();
        let bar = app
            .world_mut()
            .spawn((
                Scrollbar::new(viewport, ControlOrientation::Vertical, 24.0),
                AutoHideScrollbar,
                Node::default(),
            ))
            .id();
        app.update();
        assert_eq!(app.world().get::<Node>(bar).unwrap().display, Display::None);
        app.world_mut()
            .get_mut::<ComputedNode>(viewport)
            .unwrap()
            .content_size
            .y = 200.0;
        app.update();
        assert_eq!(app.world().get::<Node>(bar).unwrap().display, Display::Flex);
        app.world_mut()
            .get_mut::<ComputedNode>(viewport)
            .unwrap()
            .size
            .y = 240.0;
        app.update();
        assert_eq!(app.world().get::<Node>(bar).unwrap().display, Display::None);
    }
}

mod tooltip_tests {
    use super::super::tooltip::*;
    use crate::UiAssets;
    use bevy::input_focus::FocusCause;
    use bevy::{
        input_focus::InputFocus,
        picking::hover::Hovered,
        prelude::*,
        ui_widgets::popover::{Popover, PopoverSide},
    };

    #[test]
    fn tooltip_tracks_interaction_updates_and_removal() {
        let mut app = App::new();
        app.insert_resource(UiAssets::default())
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

        let drag = app.world_mut().spawn(SuppressTooltips).id();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );
        app.world_mut().despawn(drag);
        app.update();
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

mod tooltip_placement_tests {
    use super::super::tooltip_placement::*;
    use bevy::prelude::*;

    #[test]
    fn clamps_edges_and_corners_without_moving_in_bounds_rectangles() {
        let bounds = Rect::from_corners(Vec2::splat(8.0), Vec2::new(312.0, 192.0));
        for rect in [
            Rect::from_corners(Vec2::new(-30.0, -25.0), Vec2::new(80.0, 10.0)),
            Rect::from_corners(Vec2::new(280.0, -10.0), Vec2::new(390.0, 25.0)),
            Rect::from_corners(Vec2::new(-20.0, 170.0), Vec2::new(90.0, 205.0)),
            Rect::from_corners(Vec2::new(280.0, 175.0), Vec2::new(390.0, 210.0)),
            Rect::from_corners(Vec2::new(90.0, 70.0), Vec2::new(200.0, 105.0)),
        ] {
            let shift = viewport_shift(rect, bounds);
            let adjusted = Rect {
                min: rect.min + shift,
                max: rect.max + shift,
            };
            assert!(adjusted.min.cmpge(bounds.min).all());
            assert!(adjusted.max.cmple(bounds.max).all());
            if bounds.contains(rect.min) && bounds.contains(rect.max) {
                assert_eq!(shift, Vec2::ZERO);
            }
        }
    }

    #[test]
    fn oversized_rect_aligns_to_the_available_origin() {
        let bounds = Rect::from_corners(Vec2::splat(8.0), Vec2::new(42.0, 32.0));
        let rect = Rect::from_corners(Vec2::new(-20.0, 0.0), Vec2::new(100.0, 60.0));
        assert_eq!(rect.min + viewport_shift(rect, bounds), bounds.min);
    }
}

use super::{
    radio_option::{RadioDot, sync_radio_options},
    slider::{SliderFill, SliderKnob, sync_sliders},
    switch::{SwitchColor, SwitchTrack, sync_switches},
    table::sync_tables,
};
use crate::{
    Checked, TableData, UiAssets, navigation_group, navigation_item, pagination_item,
    pagination_step, radio_option, slider, switch, table, tabs_group,
};
use bevy::{prelude::*, ui::Checked as RadioChecked, ui_widgets::SliderValue};

#[test]
fn separated_controls_keep_their_visual_state_in_sync() {
    let mut app = App::new();
    app.add_systems(Update, (sync_switches, sync_radio_options, sync_sliders));
    let assets = UiAssets::default();
    let toggle = app.world_mut().spawn(switch(&assets, "Switch", true)).id();
    let radio = app
        .world_mut()
        .spawn(radio_option(&assets, "Option", true))
        .id();
    let slider = app.world_mut().spawn(slider(&assets, 0.75)).id();
    app.update();
    app.update();

    let track = app
        .world_mut()
        .query_filtered::<Entity, With<SwitchTrack>>()
        .single(app.world())
        .unwrap();
    let track_color = app
        .world_mut()
        .query_filtered::<Entity, With<SwitchColor>>()
        .single(app.world())
        .unwrap();
    let radio_dot = app
        .world_mut()
        .query_filtered::<Entity, With<RadioDot>>()
        .single(app.world())
        .unwrap();
    let fill = app
        .world_mut()
        .query_filtered::<Entity, With<SliderFill>>()
        .single(app.world())
        .unwrap();
    let knob = app
        .world_mut()
        .query_filtered::<Entity, With<SliderKnob>>()
        .single(app.world())
        .unwrap();

    assert!(app.world().get::<RadioChecked>(radio).is_some());
    assert_eq!(
        *app.world().get::<Visibility>(radio_dot).unwrap(),
        Visibility::Inherited
    );
    assert_eq!(
        app.world().get::<Node>(track).unwrap().justify_content,
        JustifyContent::FlexEnd
    );
    assert_eq!(
        *app.world().get::<Visibility>(track_color).unwrap(),
        Visibility::Inherited
    );
    assert_eq!(app.world().get::<Node>(fill).unwrap().width, percent(75));
    assert_eq!(app.world().get::<Node>(knob).unwrap().left, percent(75));

    app.world_mut().get_mut::<Checked>(toggle).unwrap().0 = false;
    app.world_mut().entity_mut(radio).remove::<RadioChecked>();
    app.world_mut().entity_mut(slider).insert(SliderValue(0.25));
    app.update();

    assert_eq!(
        app.world().get::<Node>(track).unwrap().justify_content,
        JustifyContent::FlexStart
    );
    assert_eq!(
        *app.world().get::<Visibility>(track_color).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        *app.world().get::<Visibility>(radio_dot).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(app.world().get::<Node>(fill).unwrap().width, percent(25));
    assert_eq!(app.world().get::<Node>(knob).unwrap().left, percent(25));
}

#[test]
fn table_rebuilds_after_its_data_changes() {
    let mut app = App::new();
    app.insert_resource(UiAssets::default())
        .add_systems(Update, sync_tables);
    let table = app
        .world_mut()
        .spawn(table(vec!["Name".into()], vec![vec!["First".into()]]))
        .id();
    app.update();
    assert_eq!(table_text(&app, table), vec!["Name", "First"]);
    app.world_mut().get_mut::<TableData>(table).unwrap().rows =
        vec![vec!["Updated".into()], vec!["Second".into()]];
    app.update();
    assert_eq!(table_text(&app, table), vec!["Name", "Updated", "Second"]);
}

fn table_text(app: &App, table: Entity) -> Vec<String> {
    let world = app.world();
    world
        .get::<Children>(table)
        .unwrap()
        .iter()
        .flat_map(|row| {
            world
                .get::<Children>(row)
                .unwrap()
                .iter()
                .map(|cell| world.get::<Text>(cell).unwrap().0.clone())
        })
        .collect()
}

#[test]
fn navigation_groups_remain_independent_and_clamp_pagination() {
    use super::navigation::sync_navigation;
    use crate::{GroupSelection, TEAL};
    use bevy::ui_widgets::Activate;

    let mut app = App::new();
    app.add_systems(Update, sync_navigation);
    let assets = UiAssets::default();
    let pages = app.world_mut().spawn(navigation_group(0)).id();
    let first = app
        .world_mut()
        .spawn((pagination_item(&assets, "1", 0, true), ChildOf(pages)))
        .id();
    let second = app
        .world_mut()
        .spawn((pagination_item(&assets, "2", 1, false), ChildOf(pages)))
        .id();
    let previous = app
        .world_mut()
        .spawn((pagination_step(&assets, "PREV", -1, 2), ChildOf(pages)))
        .id();
    let next = app
        .world_mut()
        .spawn((pagination_step(&assets, "NEXT", 1, 2), ChildOf(pages)))
        .id();
    let tabs = app.world_mut().spawn(tabs_group(&assets, 0)).id();
    let tab = app
        .world_mut()
        .spawn((navigation_item(&assets, "Second", 1, false), ChildOf(tabs)))
        .id();
    app.update();

    app.world_mut().trigger(Activate { entity: second });
    app.update();
    assert_eq!(app.world().get::<GroupSelection>(pages).unwrap().0, 1);
    assert_eq!(app.world().get::<GroupSelection>(tabs).unwrap().0, 0);
    assert_eq!(
        app.world().get::<BackgroundColor>(first).unwrap().0,
        Color::NONE
    );
    assert_eq!(app.world().get::<BackgroundColor>(second).unwrap().0, TEAL);

    app.world_mut().trigger(Activate { entity: next });
    app.update();
    assert_eq!(app.world().get::<GroupSelection>(pages).unwrap().0, 1);
    app.world_mut().trigger(Activate { entity: previous });
    app.update();
    app.world_mut().trigger(Activate { entity: previous });
    app.update();
    assert_eq!(app.world().get::<GroupSelection>(pages).unwrap().0, 0);

    app.world_mut().trigger(Activate { entity: tab });
    app.update();
    assert_eq!(app.world().get::<GroupSelection>(tabs).unwrap().0, 1);
    assert_eq!(app.world().get::<GroupSelection>(pages).unwrap().0, 0);
}
