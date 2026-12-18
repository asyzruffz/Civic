//! A dialogue panel for conversations and narration.
use bevy::{
    prelude::*,
    text::LineBreak,
    ui_widgets::{Activate, observe},
};

use super::{continue_button, skip_button};
use crate::{INK, UiAssets, WHITE, gameplay::sliced, text};

/// Change either field to refresh the panel. Use None for narration.
#[derive(Component, Clone, Debug)]
pub struct CharacterDialogue {
    pub speaker: Option<String>,
    pub message: String,
}

#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct DialogueAdvance {
    pub entity: Entity,
}

#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct DialogueSkip {
    pub entity: Entity,
}

#[derive(Component)]
pub(crate) struct SpeakerPlate;

#[derive(Component)]
pub(crate) struct SpeakerText;

#[derive(Component)]
pub(crate) struct DialogueText;

/// A conversation or narration panel. Observe DialogueAdvance to supply the next line.
pub fn character_dialogue(
    assets: &UiAssets,
    speaker: Option<&str>,
    message: impl Into<String>,
) -> impl Bundle {
    dialogue(assets, speaker, message.into(), false)
}

/// Adds an independent fast-forward control that emits DialogueSkip on this panel.
pub fn skippable_character_dialogue(
    assets: &UiAssets,
    speaker: Option<&str>,
    message: impl Into<String>,
) -> impl Bundle {
    dialogue(assets, speaker, message.into(), true)
}

fn dialogue(
    assets: &UiAssets,
    speaker: Option<&str>,
    message: String,
    skippable: bool,
) -> impl Bundle {
    let skip = skippable.then(|| (skip_button(assets), observe(request_skip)));
    (
        CharacterDialogue {
            speaker: speaker.map(str::to_owned),
            message: message.clone(),
        },
        Node {
            width: percent(100),
            max_width: px(980),
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.,
            ..default()
        },
        children![
            (
                ZIndex(1),
                Node {
                    width: percent(100),
                    min_height: px(68),
                    margin: UiRect::bottom(px(-54)),
                    padding: UiRect::horizontal(percent(4)),
                    align_items: AlignItems::FlexEnd,
                    ..default()
                },
                Children::spawn((
                    Spawn(speaker_plate(assets, speaker)),
                    SpawnIter(skip.into_iter().map(|button| (
                        Node {
                            flex_shrink: 0.,
                            margin: UiRect::left(Val::Auto),
                            ..default()
                        },
                        children![button]
                    ))),
                )),
            ),
            (
                sliced(assets.dialogue.frame.clone(), BorderRect::axes(168., 106.)),
                Node {
                    width: percent(100),
                    min_height: px(216),
                    padding: UiRect {
                        left: percent(12),
                        right: percent(12),
                        top: px(59),
                        bottom: px(106),
                    },
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                children![
                    (
                        DialogueText,
                        text(message, assets.medium.clone(), 21., INK),
                        TextLayout::linebreak(LineBreak::WordOrCharacter),
                        Node {
                            width: percent(100),
                            ..default()
                        }
                    ),
                    (
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(36),
                            right: percent(5),
                            ..default()
                        },
                        children![(continue_button(assets), observe(advance_dialogue))],
                    ),
                ],
            ),
        ],
    )
}

fn speaker_plate(assets: &UiAssets, speaker: Option<&str>) -> impl Bundle {
    (
        SpeakerPlate,
        Node {
            display: if speaker.is_some() {
                Display::Flex
            } else {
                Display::None
            },
            min_width: px(182),
            min_height: px(72),
            padding: UiRect {
                left: px(40),
                right: px(90),
                top: px(17),
                bottom: px(24),
            },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        // Let the live label measure the plate independently of the image.
        children![
            (
                sliced(
                    assets.dialogue.speaker.clone(),
                    [54., 104., 32., 39.].into()
                ),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    left: px(0),
                    top: px(0),
                    ..default()
                }
            ),
            (
                SpeakerText,
                text(speaker.unwrap_or_default(), assets.bold.clone(), 20., WHITE),
                TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
            )
        ],
    )
}

fn advance_dialogue(
    event: On<Activate>,
    parents: Query<&ChildOf>,
    dialogues: Query<(), With<CharacterDialogue>>,
    mut commands: Commands,
) {
    if let Some(entity) = parents
        .iter_ancestors(event.entity)
        .find(|e| dialogues.contains(*e))
    {
        commands.trigger(DialogueAdvance { entity });
    }
}

fn request_skip(
    event: On<Activate>,
    parents: Query<&ChildOf>,
    dialogues: Query<(), With<CharacterDialogue>>,
    mut commands: Commands,
) {
    if let Some(entity) = parents
        .iter_ancestors(event.entity)
        .find(|e| dialogues.contains(*e))
    {
        commands.trigger(DialogueSkip { entity });
    }
}

pub(crate) fn sync_character_dialogue(
    dialogues: Query<(Entity, &CharacterDialogue), Changed<CharacterDialogue>>,
    children: Query<&Children>,
    mut plates: Query<&mut Node, With<SpeakerPlate>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<SpeakerText>>,
        Query<&mut Text, With<DialogueText>>,
    )>,
) {
    for (entity, dialogue) in &dialogues {
        for child in children.iter_descendants(entity) {
            if let Ok(mut plate) = plates.get_mut(child) {
                plate.display = if dialogue.speaker.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            if let Ok(mut name) = texts.p0().get_mut(child) {
                **name = dialogue.speaker.clone().unwrap_or_default();
            }
            if let Ok(mut message) = texts.p1().get_mut(child) {
                message.0.clone_from(&dialogue.message);
            }
        }
    }
}

#[cfg(test)]
#[path = "dialogue_tests.rs"]
mod tests;
