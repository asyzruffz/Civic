use crate::{INK, UiAssets, icon, raised_shadow, surface, text};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

/// Boolean state of a checkbox. Read this component to use the selected value.
#[derive(Component)]
pub struct Checked(pub bool);

#[derive(Component)]
pub(crate) struct CheckMark;

/// A labeled checkbox with mouse and keyboard activation supplied by Bevy widgets.
pub fn checkbox(assets: &UiAssets, label: impl Into<String>, checked: bool) -> impl Bundle {
    (
        Button,
        Checked(checked),
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            min_height: px(30),
            ..default()
        },
        observe(|event: On<Activate>, mut checks: Query<&mut Checked>| {
            if let Ok(mut checked) = checks.get_mut(event.entity) {
                checked.0 = !checked.0;
            }
        }),
        children![
            (
                CheckMark,
                Node {
                    width: px(20),
                    height: px(20),
                    border_radius: BorderRadius::all(px(5)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                surface(
                    if checked {
                        assets.primary.clone()
                    } else {
                        assets.inset.clone()
                    },
                    20.0
                ),
                if checked {
                    raised_shadow(2.0, 4.0)
                } else {
                    BoxShadow::default()
                },
                children![(
                    icon(assets.check.clone(), 19.0),
                    if checked {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    }
                )]
            ),
            text(label, assets.regular.clone(), 14.0, INK)
        ],
    )
}

pub(crate) fn sync_checks(
    assets: Option<Res<UiAssets>>,
    checks: Query<(&Checked, &Children), Changed<Checked>>,
    mut marks: Query<(&mut ImageNode, &mut BoxShadow, &Children), With<CheckMark>>,
    mut visibility: Query<&mut Visibility>,
) {
    let Some(assets) = assets else { return };
    for (checked, children) in &checks {
        for child in children.iter() {
            if let Ok((mut image, mut shadow, descendants)) = marks.get_mut(child) {
                image.image = if checked.0 {
                    assets.primary.clone()
                } else {
                    assets.inset.clone()
                };
                *shadow = if checked.0 {
                    raised_shadow(2.0, 4.0)
                } else {
                    BoxShadow::default()
                };
                for descendant in descendants.iter() {
                    if let Ok(mut visible) = visibility.get_mut(descendant) {
                        *visible = if checked.0 {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };
                    }
                }
            }
        }
    }
}
