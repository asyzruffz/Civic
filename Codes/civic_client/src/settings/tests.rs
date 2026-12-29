//! Shared settings dialog for application and gameplay menus.
mod controls_tests {
    use super::super::controls::*;
    use crate::input::Action;
    use bevy::input_focus::FocusCause;
    use bevy::{input_focus::InputFocus, prelude::*, ui_widgets::ScrollIntoView};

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

mod storage_tests {
    use super::super::storage::*;
    use crate::input::Action;
    use bevy::prelude::KeyCode;
    use std::fs;
    use std::{env, process};

    #[test]
    fn default_file_is_next_to_the_executable() {
        let expected = env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("settings.json");
        assert_eq!(
            SettingsStorage::default().path.as_deref(),
            Some(expected.as_path())
        );
    }

    #[test]
    fn round_trip_preserves_other_settings_and_rejects_invalid_controls() {
        let dir = env::temp_dir().join(format!("civic-settings-test-{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, r#"{"graphics":{"quality":"high"}}"#).unwrap();
        let storage = SettingsStorage::at(path.clone());
        let mut settings = storage.load();
        settings
            .controls
            .bind(Action::Forward, KeyCode::ArrowUp)
            .unwrap();
        storage.save(&settings).unwrap();
        let loaded = read(&path).unwrap();
        assert_eq!(loaded.controls, settings.controls);
        assert_eq!(loaded.other["graphics"]["quality"], "high");
        fs::write(&path, b"not json").unwrap();
        assert!(read(&path).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

use super::*;
use crate::{
    input::Action,
    input::{GameplayInputBlocked, InputBlocker, KeyBindings},
};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{DialogState, SelectionItem, UiAssets};
use std::{env, fs, process};

#[test]
fn settings_buttons_switch_pages_and_back_closes_dialog() {
    let mut app = App::new();
    app.insert_resource(UiAssets::default())
        .init_resource::<SettingsMenu>()
        .init_resource::<controls::RebindState>()
        .init_resource::<KeyBindings>()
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
        assert!(children.is_some_and(|items| !items.is_empty()));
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
        .init_resource::<KeyBindings>()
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
        .pending = Some(Action::Forward);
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

    let path = env::temp_dir()
        .join(format!("civic-rebind-test-{}", process::id()))
        .join("settings.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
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
    fs::remove_file(&path).unwrap();
    fs::remove_dir(path.parent().unwrap()).unwrap();
}

#[test]
fn conflicting_shortcuts_can_be_swapped_without_overwriting_reserved_keys() {
    let keys = KeyBindings::default();
    let swap = keys.swap_candidate(Action::Bag, KeyCode::KeyM).unwrap();
    assert_eq!(keys.label(Action::Bag), "B");
    assert_eq!(swap.label(Action::Bag), "M");
    assert_eq!(swap.label(Action::Map), "B");
    assert!(keys.swap_candidate(Action::Map, KeyCode::Escape).is_none());
}

#[test]
fn preferences_apply_to_camera_and_persist_when_settings_close() {
    use crate::camera::{ControlledCamera, OrbitCamera};
    use bevy::ui_widgets::SliderValue;
    let path = env::temp_dir().join(format!("civic-preferences-{}.json", process::id()));
    let mut app = App::new();
    app.insert_resource(SettingsMenu { open: true })
        .insert_resource(storage::SettingsStorage::at(path.clone()))
        .init_resource::<storage::GameSettings>()
        .insert_resource(UiAssets::default())
        .add_systems(Startup, setup)
        .add_systems(Update, (preferences::update, preferences::apply).chain());
    let camera = app
        .world_mut()
        .spawn((ControlledCamera, OrbitCamera::new(Entity::PLACEHOLDER)))
        .id();
    app.update();
    let world = app.world_mut();
    let zoom = world
        .query::<(Entity, &preferences::Level)>()
        .iter(world)
        .find(|(_, v)| matches!(v, preferences::Level::Zoom))
        .unwrap()
        .0;
    world.entity_mut(zoom).insert(SliderValue(1.));
    for (kind, mut toggle) in world
        .query::<(&preferences::Toggle, &mut civic_ui::Checked)>()
        .iter_mut(world)
    {
        if matches!(kind, preferences::Toggle::Large) {
            toggle.0 = true;
        }
    }
    app.update();
    assert_eq!(
        app.world().get::<OrbitCamera>(camera).unwrap().distance,
        16.
    );
    app.world_mut().resource_mut::<SettingsMenu>().open = false;
    app.update();
    assert!(storage::read(&path).unwrap().preferences.large_prompts);
    fs::remove_file(path).unwrap();
}
