use super::*;
use crate::{
    flow::Screen,
    input::{GameplayInputBlocked, InputBlocker, KeyBindings},
};
use bevy::{input_focus::InputFocus, prelude::*, ui_widgets::observe, window::PrimaryWindow};
use civic_game::{Career, Profession};
use civic_ui::{CharacterDialogue, DialogueAdvance, DialogueSkip};

#[test]
fn panel_lifetime_controls_input_block() {
    let mut app = App::new();
    app.init_resource::<GameplayInputBlocked>()
        .insert_resource(State::new(Screen::Gameplay))
        .add_systems(Update, block_input);
    let panel = app.world_mut().spawn(InteractionPanel).id();
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Dialogue)
    );
    app.world_mut().despawn(panel);
    app.update();
    assert!(
        !app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Dialogue)
    );
}

#[test]
fn leaving_gameplay_cleans_up_dialogue_and_unblocks_input() {
    let mut app = App::new();
    app.init_resource::<GameplayInputBlocked>()
        .insert_resource(State::new(Screen::Gameplay))
        .add_systems(PreUpdate, block_input);
    let (panel, _) = spawn_test_dialogue(&mut app);
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Dialogue)
    );
    app.insert_resource(State::new(Screen::Title));
    app.update();
    assert!(
        !app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Dialogue)
    );
    assert!(app.world().get_entity(panel).is_err());
}

fn spawn_test_dialogue(app: &mut App) -> (Entity, Entity) {
    let panel = app.world_mut().spawn(InteractionPanel).id();
    let dialogue = app
        .world_mut()
        .spawn((
            CharacterDialogue {
                speaker: None,
                message: "first".into(),
            },
            DialoguePages {
                messages: vec!["first".into(), "second".into(), "third".into()],
                index: 0,
            },
            ChildOf(panel),
            observe(advance_dialogue),
            observe(skip_dialogue),
        ))
        .id();
    (panel, dialogue)
}

#[test]
fn continue_advances_and_skip_closes() {
    let mut app = App::new();
    let (panel, dialogue) = spawn_test_dialogue(&mut app);
    app.world_mut()
        .trigger(DialogueAdvance { entity: dialogue });
    assert_eq!(
        app.world()
            .get::<CharacterDialogue>(dialogue)
            .unwrap()
            .message,
        "second"
    );
    app.world_mut()
        .trigger(DialogueAdvance { entity: dialogue });
    assert_eq!(
        app.world()
            .get::<CharacterDialogue>(dialogue)
            .unwrap()
            .message,
        "third"
    );
    app.world_mut()
        .trigger(DialogueAdvance { entity: dialogue });
    app.world_mut().flush();
    assert!(app.world().get_entity(panel).is_err());
    let (panel, dialogue) = spawn_test_dialogue(&mut app);
    app.world_mut().trigger(DialogueSkip { entity: dialogue });
    app.world_mut().flush();
    assert!(app.world().get_entity(panel).is_err());
}

#[test]
fn space_advances_dialogue_and_respects_other_overlays() {
    let mut app = App::new();
    app.init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<InputFocus>()
        .add_systems(Update, keyboard_continue);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    let (_, dialogue) = spawn_test_dialogue(&mut app);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Console, true);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Space);
    app.update();
    assert_eq!(
        app.world()
            .get::<CharacterDialogue>(dialogue)
            .unwrap()
            .message,
        "first"
    );
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Console, false);
    app.update();
    assert_eq!(
        app.world()
            .get::<CharacterDialogue>(dialogue)
            .unwrap()
            .message,
        "second"
    );
}

#[test]
fn quest_offers_open_only_after_finishing_the_conversation() {
    use crate::career::OpenVisit;
    #[derive(Resource, Default)]
    struct Opened(Vec<String>);

    let mut app = App::new();
    app.init_resource::<Opened>().add_observer(
        |visit: On<OpenVisit>, mut opened: ResMut<Opened>| {
            opened.0.push(visit.key.clone());
        },
    );
    for skip in [true, false] {
        let (panel, dialogue) = spawn_test_dialogue(&mut app);
        app.world_mut().entity_mut(panel).insert(OpenVisit {
            key: "quest.mara".into(),
            offers: vec![Profession(0)],
            career: Box::new(Career::new(Profession(0))),
        });
        for _ in 0..2 {
            app.world_mut()
                .trigger(DialogueAdvance { entity: dialogue });
            app.world_mut().flush();
            assert!(app.world().resource::<Opened>().0.is_empty());
        }
        if skip {
            app.world_mut().trigger(DialogueSkip { entity: dialogue });
            app.world_mut().flush();
            assert!(app.world().resource::<Opened>().0.is_empty());
        } else {
            app.world_mut()
                .trigger(DialogueAdvance { entity: dialogue });
            app.world_mut().flush();
            assert_eq!(app.world().resource::<Opened>().0, ["quest.mara"]);
        }
    }
}
