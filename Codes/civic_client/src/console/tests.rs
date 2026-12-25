use super::{view::*, *};
use bevy::window::WindowResolution;
use bevy::{
    input_focus::InputFocus, prelude::*, ui::ScrollPosition, ui_widgets::ScrollArea,
    window::PrimaryWindow,
};

#[test]
fn output_grows_to_fit_and_tracks_available_window_height() {
    let mut app = App::new();
    app.add_systems(Update, fit_output);
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(800, 600),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let output = app
        .world_mut()
        .spawn((
            ConsoleOutput,
            ComputedNode {
                size: Vec2::new(600.0, 80.0),
                inverse_scale_factor: 1.0,
                ..default()
            },
        ))
        .id();
    let area = app
        .world_mut()
        .spawn((ConsoleOutputArea, Node::default()))
        .id();
    app.update();
    assert_eq!(app.world().get::<Node>(area).unwrap().height, px(100));
    app.world_mut()
        .get_mut::<ComputedNode>(output)
        .unwrap()
        .size
        .y = 900.0;
    app.update();
    assert_eq!(
        app.world().get::<Node>(area).unwrap().height,
        px(600.0 - CONSOLE_VERTICAL_SPACE)
    );
    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .resolution
        .set(800.0, 400.0);
    app.update();
    assert_eq!(
        app.world().get::<Node>(area).unwrap().height,
        px(400.0 - CONSOLE_VERTICAL_SPACE)
    );
    app.world_mut()
        .get_mut::<ComputedNode>(output)
        .unwrap()
        .inverse_scale_factor = 0.5;
    app.update();
    assert_eq!(
        app.world().get::<Node>(area).unwrap().height,
        px(200.0 - CONSOLE_VERTICAL_SPACE)
    );
    app.world_mut()
        .get_mut::<ComputedNode>(output)
        .unwrap()
        .size
        .y = 20.0;
    app.update();
    assert_eq!(
        app.world().get::<Node>(area).unwrap().height,
        px(MIN_OUTPUT_HEIGHT)
    );
}

#[test]
fn new_response_resets_scroll_without_resetting_it_for_other_console_changes() {
    let mut app = App::new();
    app.init_resource::<Console>()
        .init_resource::<InputFocus>()
        .add_systems(Update, sync_output);
    let area = app.world_mut().spawn(ConsoleScrollArea).id();
    let viewport = app
        .world_mut()
        .spawn((
            ScrollArea,
            ScrollPosition(Vec2::new(0.0, 100.0)),
            ChildOf(area),
        ))
        .id();
    let text = app
        .world_mut()
        .spawn((ConsoleOutput, Text::new("Old response"), ChildOf(viewport)))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Text>(text).unwrap().0,
        "Type help for commands."
    );
    assert_eq!(app.world().get::<ScrollPosition>(viewport).unwrap().y, 0.0);
    app.world_mut()
        .get_mut::<ScrollPosition>(viewport)
        .unwrap()
        .y = 75.0;
    app.world_mut().resource_mut::<Console>().open = true;
    app.update();
    assert_eq!(app.world().get::<ScrollPosition>(viewport).unwrap().y, 75.0);
}
