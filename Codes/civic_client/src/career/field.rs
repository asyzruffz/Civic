//! In-world station controls. The server resolves each press against the
//! current route and the authoritative character position.
use super::desk::Desk;
use crate::{
    input::{Action, BoundKeys, GameplayInputBlocked, PlayerInput},
    interaction::PendingInteraction,
    session::Session,
};
use bevy::{math::FloatOrd, prelude::*, window::PrimaryWindow};
use civic_game::{CareerAction, GameData, InteractionPoint, Position, SceneRef, Stroke, Task};

#[derive(Resource, Default)]
pub(crate) struct WorkFocus {
    pub handled: bool,
    pub site: Option<String>,
    pub active: bool,
    pub preview: Option<String>,
}

pub(super) const KEYS: [(Action, Stroke); 4] = [
    (Action::Left, Stroke::Left),
    (Action::Forward, Stroke::Up),
    (Action::Right, Stroke::Right),
    (Action::Backward, Stroke::Down),
];

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct WorkInput<'w, 's> {
    keys: BoundKeys<'w>,
    movement: ResMut<'w, PlayerInput>,
    blocked: Res<'w, GameplayInputBlocked>,
    interaction: Res<'w, PendingInteraction>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

pub(super) fn operate(
    mut focus: ResMut<WorkFocus>,
    mut desk: ResMut<Desk>,
    mut session: ResMut<Session>,
    data: Res<GameData>,
    input: WorkInput,
    mut cameras: Query<&mut crate::camera::OrbitCamera, With<crate::camera::ControlledCamera>>,
    points: Query<(&Position, &InteractionPoint, Has<SceneRef>)>,
) {
    let WorkInput {
        keys,
        mut movement,
        blocked,
        interaction,
        windows,
    } = input;
    let preview = focus.preview.take();
    *focus = WorkFocus::default();
    for mut camera in &mut cameras {
        camera.closeup = None;
    }
    let Some(origin) = session.position() else {
        return;
    };
    if desk.open() || blocked.is_blocked() || !windows.single().is_ok_and(|w| w.focused) {
        return;
    }
    let career = &desk.career;
    let pickup = career.pickup(&data).filter(|_| career.job.is_none());
    let backup = career
        .job
        .as_ref()
        .filter(|j| j.done == 0 && j.field.tool == Some(civic_game::Utility::Adapter))
        .map(|j| j.role.profile(&data).backup.as_str());
    let target = match &career.job {
        Some(_) => career.work_target(&data).unwrap(),
        None => &career.active.profile(&data).route[0],
    };
    let nearby = points
        .iter()
        .filter(|(p, point, _)| origin.distance(p.0) <= point.range);
    // Continue doubles as a read-only station cycle outside conversations.
    if !keys.pressed(Action::Interact) && movement.movement == Vec3::ZERO && career.job.is_none() {
        let mut sites: Vec<_> = nearby
            .clone()
            .filter_map(|(_, p, _)| {
                data.site(&p.dialogue)
                    .filter(|s| s.task != Task::Response)
                    .map(|s| &s.key)
            })
            .collect();
        sites.sort();
        let index = sites.iter().position(|k| Some(*k) == preview.as_ref());
        if keys.just_pressed(Action::Continue) {
            focus.preview = sites.get(index.map_or(0, |i| i + 1)).copied().cloned();
        } else if index.is_some() {
            focus.preview = preview;
        }
    }
    let Some((at, point, device)) = nearby.min_by_key(|(p, point, _)| {
        (
            career.job.is_some()
                && point.dialogue != target
                && pickup != Some(&point.dialogue)
                && backup != Some(&point.dialogue),
            FloatOrd(origin.distance_squared(p.0)),
        )
    }) else {
        return;
    };
    let Some(site) = data
        .site(&point.dialogue)
        .filter(|s| s.task != Task::Response)
    else {
        return;
    };
    let alternate = backup == Some(site.key.as_str());
    if data.contact(&site.key).is_some()
        && !career
            .job
            .as_ref()
            .is_some_and(|j| j.station(&data).is_some_and(|s| s.key == site.key))
    {
        return;
    }
    focus.site = Some(site.key.clone());
    focus.active = target == site.key || pickup == Some(&site.key) || alternate;
    let utility = keys.just_pressed(Action::Continue)
        && career.job.is_some()
        && career.inventory.slot(civic_game::Location::Tray).is_none();
    if !focus.active || (!keys.pressed(Action::Interact) && !utility) {
        return;
    }
    focus.handled = true;
    movement.movement = Vec3::ZERO;
    if career.job.is_some() && site.task.manual() {
        let height = if !device { 1.85 } else { 0.2 };
        for mut camera in &mut cameras {
            camera.closeup = Some(at.0 + Vec3::Y * height);
        }
    }
    if desk.pending.is_some() || interaction.0.is_some() {
        return;
    }
    let action = if career.inventory.slot(civic_game::Location::Tray).is_some() {
        if !keys.just_pressed(Action::Interact) {
            return;
        }
        CareerAction::Bag {
            revision: career.inventory.revision(),
            action: civic_game::BagAction::CollectTray,
        }
    } else if let Some(job) = &career.job {
        let use_tool = utility
            && job.field.tool != Some(civic_game::Utility::Adapter)
            && job.field.utility_at(job.done, site.task).is_some();
        let input = if use_tool || (alternate && (utility || keys.just_pressed(Action::Interact))) {
            Stroke::Utility
        } else if alternate {
            return;
        } else if site.task.manual() {
            let Some((_, stroke)) = KEYS.iter().find(|(key, _)| keys.just_pressed(*key)) else {
                return;
            };
            *stroke
        } else if keys.just_pressed(Action::Interact) {
            Stroke::Use
        } else {
            return;
        };
        CareerAction::Operate {
            step: job.done,
            input,
        }
    } else if keys.just_pressed(Action::Interact) {
        if pickup == Some(&site.key) {
            CareerAction::Collect
        } else {
            CareerAction::Practice
        }
    } else {
        return;
    };
    desk.submit(&mut session, action);
}
