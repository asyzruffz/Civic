use super::*;
use bevy::ui_widgets::Button;

#[derive(Resource, Default)]
struct AdvanceCount(usize);

#[test]
fn dialogue_updates_speaker_and_message_and_emits_advance() {
    let mut app = App::new();
    app.init_resource::<AdvanceCount>()
        .add_systems(
            Update,
            (sync_character_dialogue, super::super::sync_dialogue_buttons),
        )
        .add_observer(|_: On<DialogueAdvance>, mut count: ResMut<AdvanceCount>| count.0 += 1);
    let dialogue = app
        .world_mut()
        .spawn(character_dialogue(
            &UiAssets::default(),
            Some("Mara"),
            "Hello",
        ))
        .id();
    app.update();
    let plate = app
        .world_mut()
        .query_filtered::<Entity, With<SpeakerPlate>>()
        .single(app.world())
        .unwrap();
    let name = app
        .world_mut()
        .query_filtered::<Entity, With<SpeakerText>>()
        .single(app.world())
        .unwrap();
    let message = app
        .world_mut()
        .query_filtered::<Entity, With<DialogueText>>()
        .single(app.world())
        .unwrap();
    let next = app
        .world_mut()
        .query_filtered::<Entity, With<Button>>()
        .single(app.world())
        .unwrap();
    assert_eq!(
        app.world().get::<Node>(plate).unwrap().display,
        Display::Flex
    );
    assert_eq!(app.world().get::<Text>(name).unwrap().0, "Mara");
    assert_eq!(app.world().get::<Text>(message).unwrap().0, "Hello");
    assert_eq!(
        app.world()
            .get::<bevy::a11y::AccessibilityNode>(next)
            .unwrap()
            .label(),
        Some("Continue")
    );

    {
        let mut state = app
            .world_mut()
            .get_mut::<CharacterDialogue>(dialogue)
            .unwrap();
        state.speaker = None;
        state.message = "Narration".into();
    }
    app.update();
    assert_eq!(
        app.world().get::<Node>(plate).unwrap().display,
        Display::None
    );
    assert_eq!(app.world().get::<Text>(message).unwrap().0, "Narration");

    app.world_mut()
        .get_mut::<CharacterDialogue>(dialogue)
        .unwrap()
        .speaker = Some("Jun".into());
    app.update();
    assert_eq!(
        app.world().get::<Node>(plate).unwrap().display,
        Display::Flex
    );
    assert_eq!(app.world().get::<Text>(name).unwrap().0, "Jun");

    app.world_mut().trigger(Activate { entity: next });
    app.update();
    assert_eq!(app.world().resource::<AdvanceCount>().0, 1);
}

#[test]
fn skipping_targets_only_its_own_dialogue() {
    let mut app = App::new();
    app.add_systems(Update, super::super::sync_dialogue_buttons);
    let assets = UiAssets::default();
    let panel = app
        .world_mut()
        .spawn(skippable_character_dialogue(&assets, None, "Story"))
        .id();
    app.world_mut()
        .spawn(character_dialogue(&assets, None, "Elsewhere"));
    app.add_observer(
        |event: On<DialogueSkip>, mut dialogues: Query<&mut CharacterDialogue>| {
            dialogues.get_mut(event.entity).unwrap().message = "Skipped".into();
        },
    );
    app.update();
    let skip = app
        .world_mut()
        .query::<(Entity, &bevy::a11y::AccessibilityNode)>()
        .iter(app.world())
        .find(|(_, node)| node.label() == Some("Skip dialogue"))
        .unwrap()
        .0;
    app.world_mut().trigger(Activate { entity: skip });
    app.update();
    assert_eq!(
        app.world().get::<CharacterDialogue>(panel).unwrap().message,
        "Skipped"
    );
}

#[test]
fn action_art_tracks_pointer_and_press_independently() {
    use bevy::{picking::hover::Hovered, ui::Pressed};
    let mut app = App::new();
    app.add_systems(Update, super::super::sync_dialogue_buttons);
    let mut images = Assets::<Image>::default();
    let mut assets = UiAssets::default();
    assets.dialogue.advance.hover = images.add(Image::default());
    assets.dialogue.skip.pressed = images.add(Image::default());
    let next = app.world_mut().spawn(continue_button(&assets)).id();
    let skip = app.world_mut().spawn(skip_button(&assets)).id();
    app.world_mut().entity_mut(next).insert(Hovered(true));
    app.world_mut()
        .entity_mut(skip)
        .insert((Hovered(true), Pressed));
    app.update();
    assert_eq!(
        app.world().get::<ImageNode>(next).unwrap().image,
        assets.dialogue.advance.hover
    );
    assert_eq!(
        app.world().get::<ImageNode>(skip).unwrap().image,
        assets.dialogue.skip.pressed
    );
    app.world_mut().entity_mut(next).insert(Hovered(false));
    app.world_mut().entity_mut(skip).remove::<Pressed>();
    app.update();
    assert_eq!(
        app.world().get::<ImageNode>(next).unwrap().image,
        assets.dialogue.advance.idle
    );
    assert_eq!(
        app.world().get::<ImageNode>(skip).unwrap().image,
        assets.dialogue.skip.hover
    );
}
