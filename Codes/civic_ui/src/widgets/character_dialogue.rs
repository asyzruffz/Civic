//! A dialogue panel for conversations and narration.
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{INK, UiAssets, WHITE, raised_shadow, surface, text};

use super::continue_button::continue_button;

/// The text currently displayed by a character dialogue panel.
/// Set `speaker` to `None` for an unnamed speaker or narration.
#[derive(Component, Clone, Debug)]
pub struct CharacterDialogue {
    pub speaker: Option<String>,
    pub message: String,
}

/// Emitted on the dialogue entity when its Continue button is activated.
#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct DialogueAdvance {
    pub entity: Entity,
}

#[derive(Component)]
pub(crate) struct SpeakerPlate;

#[derive(Component)]
pub(crate) struct SpeakerText;

#[derive(Component)]
pub(crate) struct DialogueText;

/// A raised dialogue panel with an optional speaker label and a Continue action.
/// Attach an observer for `DialogueAdvance` to supply conversation behavior.
/// Change `CharacterDialogue` to update the displayed speaker and message.
pub fn character_dialogue(
    assets: &UiAssets,
    speaker: Option<&str>,
    message: impl Into<String>,
) -> impl Bundle {
    let speaker = speaker.map(str::to_owned);
    let message = message.into();
    let speaker_visible = speaker.is_some();
    (
        CharacterDialogue {
            speaker: speaker.clone(),
            message: message.clone(),
        },
        Node {
            width: percent(100),
            max_width: px(820),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            ..default()
        },
        children![
            (
                SpeakerPlate,
                ZIndex(1),
                Node {
                    display: if speaker_visible {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    margin: UiRect {
                        left: px(24),
                        bottom: px(-10),
                        ..default()
                    },
                    padding: UiRect::axes(px(18), px(8)),
                    min_width: px(110),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                surface(assets.primary.clone(), 20.0),
                raised_shadow(2.0, 5.0),
                children![(
                    SpeakerText,
                    text(
                        speaker.unwrap_or_default(),
                        assets.bold.clone(),
                        14.0,
                        WHITE
                    )
                )],
            ),
            (
                Node {
                    width: percent(100),
                    min_height: px(152),
                    padding: UiRect {
                        left: px(26),
                        right: px(26),
                        top: px(26),
                        bottom: px(20)
                    },
                    flex_direction: FlexDirection::Column,
                    row_gap: px(16),
                    border_radius: BorderRadius::all(px(16)),
                    ..default()
                },
                surface(assets.raised.clone(), 20.0),
                raised_shadow(5.0, 12.0),
                children![
                    (
                        DialogueText,
                        text(message, assets.regular.clone(), 18.0, INK),
                        Node {
                            width: percent(100),
                            flex_grow: 1.0,
                            ..default()
                        }
                    ),
                    (
                        Node {
                            width: percent(100),
                            justify_content: JustifyContent::FlexEnd,
                            ..default()
                        },
                        children![(
                            continue_button(assets),
                            TabIndex(0),
                            observe(advance_dialogue),
                        )],
                    ),
                ],
            ),
        ],
    )
}

fn advance_dialogue(
    event: On<Activate>,
    parents: Query<&ChildOf>,
    dialogues: Query<(), With<CharacterDialogue>>,
    mut commands: Commands,
) {
    for ancestor in parents.iter_ancestors(event.entity) {
        if dialogues.contains(ancestor) {
            commands.trigger(DialogueAdvance { entity: ancestor });
            break;
        }
    }
}

pub(crate) fn sync_character_dialogue(
    dialogues: Query<(&CharacterDialogue, &Children), Changed<CharacterDialogue>>,
    children: Query<&Children>,
    mut plates: Query<&mut Node, With<SpeakerPlate>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<SpeakerText>>,
        Query<&mut Text, With<DialogueText>>,
    )>,
) {
    for (dialogue, descendants) in &dialogues {
        for child in descendants.iter() {
            if let Ok(mut plate) = plates.get_mut(child) {
                plate.display = if dialogue.speaker.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            for descendant in children.iter_descendants(child) {
                if let Ok(mut name) = texts.p0().get_mut(descendant) {
                    **name = dialogue.speaker.clone().unwrap_or_default();
                }
                if let Ok(mut message) = texts.p1().get_mut(descendant) {
                    **message = dialogue.message.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ui_widgets::Button;

    #[derive(Resource, Default)]
    struct AdvanceCount(usize);

    fn assets() -> UiAssets {
        UiAssets {
            regular: default(),
            medium: default(),
            semibold: default(),
            bold: default(),
            raised: default(),
            base: default(),
            inset: default(),
            inset_pill: default(),
            pressed: default(),
            field: default(),
            primary: default(),
            primary_pill: default(),
            primary_hover: default(),
            primary_pressed: default(),
            outline: default(),
            secondary_hover: default(),
            check: default(),
            chevron_right_light: default(),
            search: default(),
            calendar: default(),
            info: default(),
        }
    }

    #[test]
    fn dialogue_updates_speaker_and_message_and_emits_advance() {
        let mut app = App::new();
        app.init_resource::<AdvanceCount>()
            .add_systems(
                Update,
                (
                    sync_character_dialogue,
                    super::super::continue_button::sync_continue,
                ),
            )
            .add_observer(|_: On<DialogueAdvance>, mut count: ResMut<AdvanceCount>| count.0 += 1);
        let dialogue = app
            .world_mut()
            .spawn(character_dialogue(&assets(), Some("Mara"), "Hello"))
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
            Some("Continue dialogue")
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
}
