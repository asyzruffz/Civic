use crate::{INK, UiAssets, pill_surface, text};
use bevy::{prelude::*, ui::Checked as RadioChecked, ui_widgets::RadioButton};

#[derive(Component)]
pub(crate) struct RadioDot;

#[derive(Component)]
pub(crate) struct InitialRadio(bool);

pub fn radio_option(assets: &UiAssets, label: impl Into<String>, selected: bool) -> impl Bundle {
    (
        RadioButton,
        Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            min_height: px(26),
            ..default()
        },
        children![
            (
                Node {
                    width: px(18),
                    height: px(18),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                pill_surface(assets.inset_pill.clone()),
                children![(
                    RadioDot,
                    Node {
                        width: px(10),
                        height: px(10),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    pill_surface(assets.primary_pill.clone()),
                    if selected {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    }
                )]
            ),
            text(label, assets.regular.clone(), 13.0, INK)
        ],
        InitialRadio(selected),
    )
}

pub(crate) fn sync_radio_options(
    mut commands: Commands,
    initial_radios: Query<(Entity, &InitialRadio), Added<InitialRadio>>,
    radios: Query<(Entity, Has<RadioChecked>), With<RadioButton>>,
    children: Query<&Children>,
    mut dots: Query<&mut Visibility, With<RadioDot>>,
) {
    for (entity, selected) in &initial_radios {
        if selected.0 {
            commands.entity(entity).insert(RadioChecked);
        }
    }
    for (radio, checked) in &radios {
        for child in children.iter_descendants(radio) {
            if let Ok(mut color) = dots.get_mut(child) {
                *color = if checked {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}
