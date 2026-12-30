use crate::{
    atlas::{self, AtlasPlugin, MapSelection},
    flow::Screen,
    interface::fixtures::*,
    panels::{Control, Page, PanelNavigation},
    quests,
};
use bevy::{prelude::*, state::app::StatesPlugin};
use civic_game::{Doorway, Position};

#[test]
fn atlas_runs_without_quest_tracking() {
    let mut app = App::new();
    app.add_plugins(StatesPlugin).insert_state(Screen::Gameplay);
    app.add_plugins(AtlasPlugin);
    app.update();
    assert!(!app.world().contains_resource::<quests::Tracking>());
}

#[test]
fn atlas_selection_works_without_other_gameplay_features() {
    let mut app = standalone_fixture();
    app.add_plugins(AtlasPlugin);
    app.world_mut()
        .resource_mut::<PanelNavigation>()
        .navigate(Page::Map);
    let place = app.world_mut().spawn_empty().id();
    let button = app.world_mut().spawn(atlas::Choice::Place(place)).id();
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: button });
    app.update();
    assert_eq!(app.world().resource::<MapSelection>().0, Some(place));
    app.world_mut().resource_mut::<PanelNavigation>().close();
    app.update();
    assert_eq!(app.world().resource::<MapSelection>().0, None);
}

#[test]
fn map_and_contacts_keep_one_navigation_bar_and_track_real_entities() {
    let mut app = render_fixture();
    let door = app
        .world_mut()
        .spawn((
            Position(Vec3::ZERO),
            Doorway {
                name: "Learning House".into(),
                pair: "school".into(),
                exit: false,
            },
        ))
        .id();
    assert_eq!(press(&mut app, KeyCode::KeyM), Page::Map);
    let texts = labels(&mut app);
    assert_eq!(texts.iter().filter(|s| s.as_str() == "Map").count(), 1);
    assert!(!texts.iter().any(|s| s == "Close"));
    click(&mut app, super::Choice::TrackPlace(Some(door)));
    assert!(!app.world().resource::<PanelNavigation>().open());
    assert!(labels(&mut app).iter().any(|s| s == "Learning House"));
    click(&mut app, Control::Shortcut(Page::Community));
    assert!(labels(&mut app).iter().any(|s| s == "Contacts"));
}
