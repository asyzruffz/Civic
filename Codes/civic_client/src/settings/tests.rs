//! Shared settings dialog for application and gameplay menus.

use super::*;

use crate::input::{GameplayInputBlocked, InputBlocker, KeyBindings};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{DialogState, UiAssets};

use civic_ui::SelectionItem;

#[test]
fn settings_buttons_switch_pages_and_back_closes_dialog() {
    let mut app = App::new();
    app.insert_resource(UiAssets::default())
        .init_resource::<SettingsMenu>()
        .init_resource::<controls::RebindState>()
        .init_resource::<crate::input::KeyBindings>()
        .add_systems(Startup, setup)
        .add_systems(Update, (sync_dialog, sync_pages));
    app.update();
    let opener = app.world_mut().spawn(observe(open)).id();
    app.world_mut().trigger(Activate { entity: opener });
    app.update();
    let mut dialog_query = app
        .world_mut()
        .query_filtered::<&DialogState, With<SettingsDialog>>();
    assert!(dialog_query.single(app.world()).unwrap().open);

    let mut tab_query = app.world_mut().query::<(Entity, &SelectionItem)>();
    let audio = tab_query
        .iter(app.world())
        .find(|(_, tab)| tab.0 == 4)
        .unwrap()
        .0;
    app.world_mut().trigger(Activate { entity: audio });
    app.update();
    let mut page_query = app
        .world_mut()
        .query::<(&SettingsPage, &Node, Option<&Children>)>();
    let pages: Vec<_> = page_query.iter(app.world()).collect();
    assert_eq!(pages.len(), CATEGORIES.len());
    for (page, node, children) in pages {
        assert_eq!(node.display == Display::Flex, page.0 == 4);
        if page.0 != 1 {
            assert!(children.is_none_or(Children::is_empty));
        }
    }
    let mut back_query = app
        .world_mut()
        .query_filtered::<Entity, With<SettingsBack>>();
    let back = back_query.single(app.world()).unwrap();
    app.world_mut().trigger(Activate { entity: back });
    app.update();
    assert!(!app.world().resource::<SettingsMenu>().open);
    assert!(!dialog_query.single(app.world()).unwrap().open);
}

#[test]
fn controls_list_scrolls_separately_from_its_footer() {
    use bevy::{
        ui::OverflowAxis,
        ui_widgets::{ScrollArea, Scrollbar},
    };

    let mut app = App::new();
    app.insert_resource(UiAssets::default())
        .add_systems(Startup, setup);
    app.update();
    let world = app.world_mut();
    let scroll = world
        .query_filtered::<Entity, With<controls::ControlScroll>>()
        .single(world)
        .unwrap();
    let footer = world
        .query_filtered::<Entity, With<controls::ControlFooter>>()
        .single(world)
        .unwrap();
    let message = world
        .query_filtered::<Entity, With<controls::BindingMessage>>()
        .single(world)
        .unwrap();
    let reset = world
        .query_filtered::<Entity, With<controls::ResetAllButton>>()
        .single(world)
        .unwrap();
    let viewport = world
        .query_filtered::<Entity, With<ScrollArea>>()
        .single(world)
        .unwrap();
    let scrollbar = world
        .query_filtered::<Entity, With<Scrollbar>>()
        .single(world)
        .unwrap();
    assert_eq!(
        world.get::<ChildOf>(footer).unwrap().parent(),
        world.get::<ChildOf>(scroll).unwrap().parent()
    );
    assert_eq!(world.get::<ChildOf>(message).unwrap().parent(), footer);
    assert_eq!(world.get::<ChildOf>(reset).unwrap().parent(), footer);
    assert_eq!(world.get::<ChildOf>(viewport).unwrap().parent(), scroll);
    assert_eq!(world.get::<ChildOf>(scrollbar).unwrap().parent(), scroll);
    assert_eq!(
        world.get::<Node>(viewport).unwrap().overflow.y,
        OverflowAxis::Scroll
    );
    assert_eq!(world.get::<Node>(footer).unwrap().flex_shrink, 0.0);
    assert_eq!(world.get::<Node>(scroll).unwrap().min_height, px(0));
}

#[test]
fn escape_closes_settings_and_releases_gameplay_input() {
    let mut app = App::new();
    app.init_resource::<KeyBindings>();
    app.insert_resource(SettingsMenu { open: true })
        .init_resource::<controls::RebindState>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, (close_on_back, block_input).chain());
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Settings)
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<SettingsMenu>().open);
    assert!(
        !app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Settings)
    );
}

#[test]
fn escape_cancels_rebinding_before_closing_settings() {
    let mut app = App::new();
    app.insert_resource(SettingsMenu { open: true })
        .init_resource::<controls::RebindState>()
        .init_resource::<crate::input::KeyBindings>()
        .init_resource::<storage::SettingsStorage>()
        .init_resource::<storage::GameSettings>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(
            Update,
            (close_on_back, controls::capture, block_input).chain(),
        );
    app.world_mut()
        .resource_mut::<controls::RebindState>()
        .pending = Some(crate::input::Action::Forward);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(app.world().resource::<SettingsMenu>().open);
    assert!(
        app.world()
            .resource::<controls::RebindState>()
            .pending
            .is_none()
    );
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Settings)
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Escape);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<SettingsMenu>().open);
}

#[test]
fn control_button_captures_key_and_persists_it() {
    use crate::input::{Action, KeyBindings};
    use storage::{GameSettings, SettingsStorage};

    let path = std::env::temp_dir()
        .join(format!("civic-rebind-test-{}", std::process::id()))
        .join("settings.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut app = App::new();
    app.insert_resource(UiAssets::default())
        .insert_resource(SettingsMenu { open: true })
        .insert_resource(SettingsStorage::at(path.clone()))
        .init_resource::<GameSettings>()
        .init_resource::<KeyBindings>()
        .init_resource::<controls::RebindState>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Startup, setup)
        .add_systems(Update, (controls::capture, controls::sync).chain());
    app.update();
    let mut query = app
        .world_mut()
        .query::<(Entity, &controls::BindingButton)>();
    let button = query
        .iter(app.world())
        .find(|(_, action)| action.0 == Action::Forward)
        .unwrap()
        .0;
    app.world_mut().trigger(Activate { entity: button });
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ArrowUp);
    app.update();
    let saved = SettingsStorage::at(path.clone()).load();
    assert_eq!(saved.controls.label(Action::Forward), "Up Arrow");
    assert_eq!(
        app.world().resource::<KeyBindings>().label(Action::Forward),
        "Up Arrow"
    );
    let mut reset_query = app.world_mut().query::<(Entity, &controls::ResetButton)>();
    let reset = reset_query
        .iter(app.world())
        .find(|(_, action)| action.0 == Action::Forward)
        .unwrap()
        .0;
    app.world_mut().trigger(Activate { entity: reset });
    assert_eq!(
        app.world().resource::<KeyBindings>().label(Action::Forward),
        "W"
    );
    assert_eq!(
        SettingsStorage::at(path.clone())
            .load()
            .controls
            .label(Action::Forward),
        "W"
    );
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(path.parent().unwrap()).unwrap();
}
