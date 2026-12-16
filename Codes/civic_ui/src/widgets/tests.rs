use bevy::{prelude::*, ui::Checked as RadioChecked, ui_widgets::SliderValue};

use crate::{Checked, TableData, UiAssets};

use super::{
    radio_option::{RadioDot, sync_radio_options},
    slider::{SliderFill, SliderKnob, sync_sliders},
    switch::{SwitchColor, SwitchTrack, sync_switches},
    table::sync_tables,
};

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
fn separated_controls_keep_their_visual_state_in_sync() {
    let mut app = App::new();
    app.add_systems(Update, (sync_switches, sync_radio_options, sync_sliders));
    let assets = assets();
    let toggle = app
        .world_mut()
        .spawn(crate::switch(&assets, "Switch", true))
        .id();
    let radio = app
        .world_mut()
        .spawn(crate::radio_option(&assets, "Option", true))
        .id();
    let slider = app.world_mut().spawn(crate::slider(&assets, 0.75)).id();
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
    app.insert_resource(assets())
        .add_systems(Update, sync_tables);
    let table = app
        .world_mut()
        .spawn(crate::table(
            vec!["Name".into()],
            vec![vec!["First".into()]],
        ))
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
    let assets = assets();
    let pages = app.world_mut().spawn(crate::navigation_group(0)).id();
    let first = app
        .world_mut()
        .spawn((
            crate::pagination_item(&assets, "1", 0, true),
            ChildOf(pages),
        ))
        .id();
    let second = app
        .world_mut()
        .spawn((
            crate::pagination_item(&assets, "2", 1, false),
            ChildOf(pages),
        ))
        .id();
    let previous = app
        .world_mut()
        .spawn((
            crate::pagination_step(&assets, "PREV", -1, 2),
            ChildOf(pages),
        ))
        .id();
    let next = app
        .world_mut()
        .spawn((
            crate::pagination_step(&assets, "NEXT", 1, 2),
            ChildOf(pages),
        ))
        .id();
    let tabs = app.world_mut().spawn(crate::tabs_group(&assets, 0)).id();
    let tab = app
        .world_mut()
        .spawn((
            crate::navigation_item(&assets, "Second", 1, false),
            ChildOf(tabs),
        ))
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
