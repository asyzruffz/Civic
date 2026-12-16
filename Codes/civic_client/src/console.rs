//! Gameplay command console and local tuning commands.
mod commands;
mod view;

use crate::character::AnimationSpeedSettings;
use crate::{
    flow::Screen,
    input::{ControlSystems, GameplayInputBlocked},
};
use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    text::EditableText,
};
use civic_game::MovementSettings;

pub(crate) struct ConsolePlugin;

#[derive(Resource)]
struct Console {
    open: bool,
    debug: bool,
    previous_focus: Option<Entity>,
    output: String,
}

impl Default for Console {
    fn default() -> Self {
        Self {
            open: false,
            debug: cfg!(debug_assertions),
            previous_focus: None,
            output: "Type help for commands.".into(),
        }
    }
}

#[derive(Component)]
struct ConsoleRoot;

#[derive(Component)]
struct ConsoleInput;

#[derive(Component)]
struct ConsoleOutput;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ConsoleToggle;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Console>()
            .add_systems(Startup, view::setup)
            .add_systems(
                PreUpdate,
                toggle
                    .in_set(ConsoleToggle)
                    .after(bevy::input::InputSystems)
                    .before(ControlSystems::Sample),
            )
            .add_systems(Update, view::sync)
            .add_systems(PostUpdate, submit.after(bevy::text::EditableTextSystems));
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
    mut movement: ResMut<MovementSettings>,
    mut animation: ResMut<AnimationSpeedSettings>,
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
    let reply = commands::execute(&command, &mut console.debug, &mut movement, &mut animation);
    console.output = format!("> {command}\n{reply}");
    input.clear();
}
