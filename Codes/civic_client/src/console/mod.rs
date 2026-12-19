//! Gameplay command console.
mod interface;
mod view;

pub(crate) use interface::ConsoleToggle;

use crate::character::AnimationSpeedSettings;
use crate::console::interface::{Console, ConsoleInput, ConsoleOutput, ConsoleRoot};
use crate::{
    flow::Screen,
    input::{ControlSystems, GameplayInputBlocked},
    session::Session,
};
use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    text::EditableText,
};
use civic_protocol::{SessionOperation, SessionResult};

pub(crate) struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Console>()
            .add_systems(Startup, view::setup)
            .add_systems(OnEnter(Screen::Sandbox), initialize)
            .add_systems(
                PreUpdate,
                toggle
                    .in_set(ConsoleToggle)
                    .after(bevy::input::InputSystems)
                    .before(ControlSystems::Sample),
            )
            .add_systems(Update, (view::sync, receive_replies))
            .add_systems(PostUpdate, submit.after(bevy::text::EditableTextSystems));
    }
}

fn initialize(mut console: ResMut<Console>, mut session: ResMut<Session>) {
    console.pending.clear();
    let id = session.request(SessionOperation::Console("status".into()));
    console.pending.push((id, None));
}

fn receive_replies(
    screen: Res<State<Screen>>,
    mut session: ResMut<Session>,
    mut console: ResMut<Console>,
    mut animation: ResMut<AnimationSpeedSettings>,
) {
    if !screen.get().is_gameplay() {
        console.pending.clear();
        return;
    }
    let pending = std::mem::take(&mut console.pending);
    for (id, command) in pending {
        let Some(reply) = session.take_reply(id) else {
            console.pending.push((id, command));
            continue;
        };
        if let SessionResult::Console {
            output,
            walk_reference,
            run_reference,
        } = reply.result
        {
            animation.walk_reference = walk_reference;
            animation.run_reference = run_reference;
            if let Some(command) = command {
                console.output = format!("> {command}\n{output}");
            }
        }
    }
}

fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    mut console: ResMut<Console>,
    mut blocked: ResMut<GameplayInputBlocked>,
    mut focus: ResMut<InputFocus>,
    mut inputs: Query<(Entity, &mut EditableText), With<ConsoleInput>>,
    entities: Query<()>,
) {
    let was_open = console.open;
    if !screen.get().is_gameplay() || blocked.pause_menu || blocked.settings {
        console.open = false;
    } else if was_open && keys.just_pressed(KeyCode::Escape) {
        console.open = false;
    } else if keys.just_pressed(KeyCode::Backquote) {
        console.open = !console.open;
    }
    blocked.console = console.open;
    if console.open != was_open
        && let Ok((_, mut input)) = inputs.single_mut()
    {
        input.clear();
        if console.open {
            console.previous_focus = focus.get();
            // The opening backquote must not enter the field; focus after input dispatch.
        } else if let Some(previous) = console
            .previous_focus
            .take()
            .filter(|entity| entities.contains(*entity))
        {
            focus.set(previous, FocusCause::Navigated);
        } else {
            focus.clear();
        }
    }
}

fn submit(
    keys: Res<ButtonInput<KeyCode>>,
    mut console: ResMut<Console>,
    focus: Res<InputFocus>,
    mut inputs: Query<(Entity, &mut EditableText), With<ConsoleInput>>,
    mut session: ResMut<Session>,
) {
    if !console.open || !keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        return;
    }
    let Ok((entity, mut input)) = inputs.single_mut() else {
        return;
    };
    if focus.get() != Some(entity) || input.is_composing() {
        return;
    }
    let command = input.value().to_string();
    let id = session.request(SessionOperation::Console(command.clone()));
    console.output = format!("> {command}\nWaiting for server…");
    console.pending.push((id, Some(command)));
    input.clear();
}
