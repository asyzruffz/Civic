use crate::{
    career::WorkFocus,
    flow::Screen,
    input::{Action, GameplayInputBlocked, KeyBindings},
    session::Session,
};
use bevy::{math::FloatOrd, prelude::*};
use civic_game::{Doorway, Position};
use civic_ui::{self as ui, UiAssets};

#[derive(Component)]
pub(super) struct DoorHint;

pub(super) fn prompt(
    assets: Res<UiAssets>,
    mut commands: Commands,
    session: Res<Session>,
    (blocked, bindings): (Res<GameplayInputBlocked>, Res<KeyBindings>),
    work: Option<Res<WorkFocus>>,
    doors: Query<(&Doorway, &Position)>,
    mut hints: Query<(Entity, &mut Text), With<DoorHint>>,
) {
    let nearest = session
        .position()
        .filter(|_| {
            !blocked.is_blocked()
                && work
                    .as_ref()
                    .is_none_or(|f| !f.active && f.preview.is_none())
        })
        .and_then(|origin| {
            doors
                .iter()
                .map(|(door, p)| (door, p.0.distance(origin)))
                .filter(|(door, distance)| {
                    *distance <= if door.exit { Doorway::ROOM_RADIUS } else { 7. }
                })
                .min_by_key(|(_, distance)| FloatOrd(*distance))
        });
    let Some((door, distance)) = nearest else {
        for (entity, _) in &mut hints {
            commands.entity(entity).despawn();
        }
        return;
    };
    let label = if distance <= Doorway::RANGE {
        let action = if door.exit { "Leave" } else { "Enter" };
        format!(
            "[{}]  {action} {}",
            bindings.label(Action::Interact),
            door.name
        )
    } else if door.exit {
        format!("{}    •    Exit {:.0} m", door.name, distance.ceil())
    } else {
        format!("{}    •    {:.0} m", door.name, distance.ceil())
    };
    if let Ok((_, mut hint)) = hints.single_mut() {
        if hint.0 != label {
            hint.0 = label;
        }
        return;
    }
    commands.spawn((
        DoorHint,
        DespawnOnExit(Screen::Gameplay),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(90),
            left: percent(50),
            padding: UiRect::axes(px(16), px(9)),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50., 0.)),
        BackgroundColor(Color::srgba(0.06, 0.14, 0.18, 0.93)),
        ui::text(label, assets.semibold.clone(), 17., Color::WHITE),
    ));
}
