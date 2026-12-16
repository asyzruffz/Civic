use crate::TEAL;
use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Spinner;

/// A rotating loading indicator.
pub fn spinner() -> impl Bundle {
    (
        Spinner,
        Node {
            width: px(22),
            height: px(22),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BorderColor {
            top: TEAL,
            right: TEAL,
            bottom: Color::srgba(0.05, 0.38, 0.37, 0.2),
            left: Color::srgba(0.05, 0.38, 0.37, 0.2),
        },
    )
}

pub(crate) fn sync_spinners(time: Res<Time>, mut spinners: Query<&mut UiTransform, With<Spinner>>) {
    for mut transform in &mut spinners {
        transform.rotation = Rot2::radians(time.elapsed_secs() * 4.0);
    }
}
