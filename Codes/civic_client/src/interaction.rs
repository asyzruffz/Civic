use crate::{
    flow::Screen,
    input::{Action, ControlSystems, GameplayInputBlocked, KeyBindings},
    session::Session,
};
use bevy::prelude::*;
use civic_protocol::{SessionOperation, SessionResult};
use civic_ui::{
    CharacterDialogue, DialogueAdvance, DialogueSkip, UiAssets, skippable_character_dialogue,
};

pub(crate) struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, block_input.before(ControlSystems::Sample))
            .init_resource::<PendingInteraction>()
            .add_systems(OnExit(Screen::Sandbox), clear_pending)
            .add_systems(
                Update,
                (interact, receive_interaction, keyboard_continue).run_if(is_gameplay),
            );
    }
}

fn is_gameplay(screen: Res<State<Screen>>) -> bool {
    screen.get().is_gameplay()
}

#[derive(Component)]
struct InteractionPanel;

#[derive(Resource, Default)]
struct PendingInteraction(Option<u64>);

fn clear_pending(mut pending: ResMut<PendingInteraction>) {
    pending.0 = None;
}

#[derive(Component)]
struct DialoguePages {
    messages: Vec<String>,
    index: usize,
}

fn block_input(
    mut commands: Commands,
    screen: Res<State<Screen>>,
    panels: Query<Entity, With<InteractionPanel>>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    blocked.dialogue = screen.get().is_gameplay() && !panels.is_empty();
    if !screen.get().is_gameplay() {
        for panel in &panels {
            commands.entity(panel).despawn();
        }
    }
}

fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    blocked: Res<GameplayInputBlocked>,
    panels: Query<Entity, With<InteractionPanel>>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingInteraction>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    if blocked.pause_menu
        || blocked.console
        || blocked.settings
        || !windows.single().is_ok_and(|w| w.focused)
        || !bindings.just_pressed(Action::Interact, &keys)
        || !panels.is_empty()
        || pending.0.is_some()
    {
        return;
    }
    pending.0 = Some(session.request(SessionOperation::Interact));
}

fn receive_interaction(
    mut commands: Commands,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingInteraction>,
    assets: Res<UiAssets>,
) {
    let Some(id) = pending.0 else { return };
    let Some(reply) = session.take_reply(id) else {
        return;
    };
    pending.0 = None;
    match reply.result {
        SessionResult::Dialogue { speaker, messages } => {
            let Some(first) = messages.first() else {
                return;
            };
            focus.clear();
            commands.spawn((
                InteractionPanel,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(20),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![(
                    skippable_character_dialogue(&assets, speaker.as_deref(), first.clone()),
                    DialoguePages { messages, index: 0 },
                    bevy::ui_widgets::observe(advance_dialogue),
                    bevy::ui_widgets::observe(skip_dialogue)
                )],
            ));
        }
        _ => {}
    }
}

fn advance_dialogue(
    event: On<DialogueAdvance>,
    mut commands: Commands,
    parents: Query<&ChildOf>,
    panels: Query<(), With<InteractionPanel>>,
    mut dialogues: Query<(&mut CharacterDialogue, &mut DialoguePages)>,
) {
    let Ok((mut dialogue, mut pages)) = dialogues.get_mut(event.entity) else {
        return;
    };
    pages.index += 1;
    if let Some(message) = pages.messages.get(pages.index) {
        dialogue.message.clone_from(message);
    } else if let Ok(parent) = parents.get(event.entity) {
        if panels.contains(parent.parent()) {
            commands.entity(parent.parent()).despawn();
        }
    }
}

fn skip_dialogue(
    event: On<DialogueSkip>,
    mut commands: Commands,
    parents: Query<&ChildOf>,
    panels: Query<(), With<InteractionPanel>>,
    dialogues: Query<(), With<DialoguePages>>,
) {
    if dialogues.contains(event.entity) {
        if let Ok(parent) = parents.get(event.entity) {
            if panels.contains(parent.parent()) {
                commands.entity(parent.parent()).despawn();
            }
        }
    }
}

fn keyboard_continue(
    keys: Res<ButtonInput<KeyCode>>,
    blocked: Res<GameplayInputBlocked>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    focus: Res<bevy::input_focus::InputFocus>,
    buttons: Query<(), With<bevy::ui_widgets::Button>>,
    dialogues: Query<Entity, With<DialoguePages>>,
    mut commands: Commands,
) {
    if blocked.pause_menu
        || blocked.console
        || blocked.settings
        || !windows.single().is_ok_and(|window| window.focused)
        || !keys.just_pressed(KeyCode::Space)
        || focus.get().is_some_and(|entity| buttons.contains(entity))
    {
        return;
    }
    if let Ok(entity) = dialogues.single() {
        commands.trigger(DialogueAdvance { entity });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_lifetime_controls_input_block() {
        let mut app = App::new();
        app.init_resource::<GameplayInputBlocked>()
            .insert_resource(State::new(Screen::Sandbox))
            .add_systems(Update, block_input);
        let panel = app.world_mut().spawn(InteractionPanel).id();
        app.update();
        assert!(app.world().resource::<GameplayInputBlocked>().dialogue);
        app.world_mut().despawn(panel);
        app.update();
        assert!(!app.world().resource::<GameplayInputBlocked>().dialogue);
    }

    #[test]
    fn leaving_gameplay_cleans_up_dialogue_and_unblocks_input() {
        let mut app = App::new();
        app.init_resource::<GameplayInputBlocked>()
            .insert_resource(State::new(Screen::Sandbox))
            .add_systems(PreUpdate, block_input);
        let (panel, _) = spawn_test_dialogue(&mut app);
        app.update();
        assert!(app.world().resource::<GameplayInputBlocked>().dialogue);
        app.insert_resource(State::new(Screen::Title));
        app.update();
        assert!(!app.world().resource::<GameplayInputBlocked>().dialogue);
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
                bevy::ui_widgets::observe(advance_dialogue),
                bevy::ui_widgets::observe(skip_dialogue),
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
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<GameplayInputBlocked>()
            .init_resource::<bevy::input_focus::InputFocus>()
            .add_systems(Update, keyboard_continue);
        app.world_mut().spawn((
            Window {
                focused: true,
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        let (_, dialogue) = spawn_test_dialogue(&mut app);
        app.world_mut()
            .resource_mut::<GameplayInputBlocked>()
            .console = true;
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
            .console = false;
        app.update();
        assert_eq!(
            app.world()
                .get::<CharacterDialogue>(dialogue)
                .unwrap()
                .message,
            "second"
        );
    }
}
