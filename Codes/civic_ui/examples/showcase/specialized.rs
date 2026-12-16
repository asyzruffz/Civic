//! Game-specific UI examples.
use bevy::{prelude::*, ui_widgets::observe};
use civic_ui::{self as ui, CharacterDialogue, DialogueAdvance, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(ui::text("Game UI", assets.bold.clone(), 30.0, ui::INK));
    parent.spawn(ui::text(
        "Character dialogue",
        assets.semibold.clone(),
        17.0,
        ui::INK,
    ));
    parent.spawn((
        ui::character_dialogue(
            assets,
            Some("Mara"),
            "The market is almost ready. Could you help me make sure the stalls are in place?",
        ),
        observe(|event: On<DialogueAdvance>, mut dialogues: Query<&mut CharacterDialogue>| {
            if let Ok(mut dialogue) = dialogues.get_mut(event.entity) {
                dialogue.message = if dialogue.message.starts_with("The market") {
                    "Thanks! Once the tables are set, the vendors can begin unloading.".into()
                } else {
                    "The market is almost ready. Could you help me make sure the stalls are in place?".into()
                };
            }
        }),
    ));
    parent.spawn((
        ui::character_dialogue(
            assets,
            None,
            "The streets are quiet for now. There is still time to prepare for the day ahead.",
        ),
        observe(|event: On<DialogueAdvance>, mut dialogues: Query<&mut CharacterDialogue>| {
            if let Ok(mut dialogue) = dialogues.get_mut(event.entity) {
                dialogue.message = if dialogue.message.starts_with("The streets") {
                    "A notice on the board points toward the market.".into()
                } else {
                    "The streets are quiet for now. There is still time to prepare for the day ahead.".into()
                };
            }
        }),
    ));
}
