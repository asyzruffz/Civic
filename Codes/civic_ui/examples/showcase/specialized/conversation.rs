use bevy::{prelude::*, ui_widgets::observe};
use civic_ui::{self as ui, CharacterDialogue, DialogueAdvance, DialogueSkip, UiAssets};

const LINES: [(Option<&str>, &str); 4] = [
    (
        Some("Mara"),
        "The vendors are here early. Can you keep the delivery lane clear while they unload?",
    ),
    (
        Some("Jun"),
        "I'll take the west entrance. Send the musicians through the courtyard.",
    ),
    (
        None,
        "The courtyard is quiet for now. There is still time to check the stage.",
    ),
    (
        Some("Mara"),
        "Thanks. Both entrances need to be checked before the arcade can open.",
    ),
];

#[derive(Component, Default)]
struct Line(usize);

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent
        .spawn(Node {
            width: percent(100),
            min_height: px(510),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|scene| {
            scene.spawn((
                ui::skippable_character_dialogue(assets, LINES[0].0, LINES[0].1),
                Line::default(),
                observe(
                    |event: On<DialogueAdvance>,
                     mut panels: Query<(&mut Line, &mut CharacterDialogue)>| {
                        if let Ok((mut line, mut dialogue)) = panels.get_mut(event.entity) {
                            line.0 = (line.0 + 1) % LINES.len();
                            show_line(&mut dialogue, line.0);
                        }
                    },
                ),
                observe(
                    |event: On<DialogueSkip>,
                     mut panels: Query<(&mut Line, &mut CharacterDialogue)>| {
                        if let Ok((mut line, mut dialogue)) = panels.get_mut(event.entity) {
                            line.0 = LINES.len() - 1;
                            show_line(&mut dialogue, line.0);
                        }
                    },
                ),
            ));
        });
}

fn show_line(dialogue: &mut CharacterDialogue, index: usize) {
    dialogue.speaker = LINES[index].0.map(str::to_owned);
    dialogue.message = LINES[index].1.into();
}
