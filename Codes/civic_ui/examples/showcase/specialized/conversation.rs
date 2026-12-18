use bevy::{prelude::*, ui_widgets::observe};
use civic_ui::{self as ui, CharacterDialogue, DialogueAdvance, DialogueSkip, UiAssets};

const NARRATION: [&str; 2] = [
    "From the courtyard, I can hear a guitarist tuning up. There’s still time to check the stage.",
    "A handwritten notice on the gate points musicians toward the arcade.",
];

const LINES: [(&str, &str); 3] = [
    (
        "Mara",
        "The vendors are here early. Can you keep the delivery lane clear while they unload?",
    ),
    (
        "Jun Nakamura",
        "I’ll take the west entrance. Send the musicians through the courtyard.",
    ),
    (
        "Alder Market Coordinator",
        "Both entrances are clear. We can open the arcade for the afternoon set.",
    ),
];

#[derive(Component, Default)]
struct Line(usize);

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn((
        ui::skippable_character_dialogue(assets, Some(LINES[0].0), LINES[0].1),
        Line::default(),
        observe(
            |event: On<DialogueAdvance>, mut panels: Query<(&mut Line, &mut CharacterDialogue)>| {
                if let Ok((mut line, mut dialogue)) = panels.get_mut(event.entity) {
                    line.0 = (line.0 + 1) % LINES.len();
                    show_line(&mut dialogue, line.0);
                }
            },
        ),
        observe(
            |event: On<DialogueSkip>, mut panels: Query<(&mut Line, &mut CharacterDialogue)>| {
                if let Ok((mut line, mut dialogue)) = panels.get_mut(event.entity) {
                    line.0 = LINES.len() - 1;
                    show_line(&mut dialogue, line.0);
                }
            },
        ),
    ));
    parent.spawn((
        ui::character_dialogue(assets, None, NARRATION[0]),
        Line::default(),
        observe(
            |event: On<DialogueAdvance>, mut panels: Query<(&mut Line, &mut CharacterDialogue)>| {
                if let Ok((mut line, mut dialogue)) = panels.get_mut(event.entity) {
                    line.0 = (line.0 + 1) % NARRATION.len();
                    dialogue.message = NARRATION[line.0].into();
                }
            },
        ),
    ));
}

fn show_line(dialogue: &mut CharacterDialogue, index: usize) {
    let (speaker, message) = LINES[index];
    dialogue.speaker = Some(speaker.into());
    dialogue.message = message.into();
}
