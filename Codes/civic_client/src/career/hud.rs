use super::{
    desk::{CareerRoot, Control, Desk, Page},
    view::{CareerPanel, View},
};
use crate::{
    camera::ControlledCamera, input::GameplayInputBlocked, interaction::PendingInteraction,
    session::Session,
};
use bevy::{
    math::FloatOrd,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_game::{Doorway, GameData, InteractionPoint, Position, Profession, QuestAnchor};
use civic_protocol::SessionOperation;
use civic_ui::{
    GameplayIcon as Icon,
    career::{CareerHud, MarkerLabel, position_marker, world_marker},
};

#[derive(Component)]
pub(super) struct Marker {
    target: Entity,
    priority: bool,
    reachable: bool,
}

pub(super) fn spawn(commands: &mut Commands, v: &View) {
    let c = v.career;
    let objective = if let Some(job) = &c.job {
        format!(
            "{}   •   {} / {}",
            v.data.name(c.work_target(v.data).unwrap()).unwrap(),
            job.done,
            job.required
        )
    } else if let Some(role) = guide(v.desk, v.data) {
        format!(
            "Talk to {}",
            v.data.name(&role.profile(v.data).contact).unwrap()
        )
    } else if let Some(story) = v.desk.tracked_story(v.data) {
        format!(
            "{}   •   {}/{}",
            story.brief(v.data).title,
            c.quests.handoffs(story).len(),
            story.brief(v.data).steps.len()
        )
    } else {
        format!("{:?}   •   {} credits", c.rank(v.data, c.active), c.credits)
    };
    v.spawn_hud(
        commands,
        CareerRoot,
        CareerHud {
            icon: v.icon(c.active),
            title: format!("{}   /   {} XP", c.active.profile(v.data).name, c.xp),
            objective,
            deadline: c.job.as_ref().map(|j| j.deadline),
            buttons: [
                ("Career", Control::Page(Page::Paths), false),
                ("Skills", Control::Page(Page::Skills), false),
                ("Bag", Control::Page(Page::Bag), false),
                ("Journal", Control::Page(Page::Journal), c.job.is_some()),
            ],
        },
    );
}

fn guide(desk: &Desk, data: &GameData) -> Option<Profession> {
    desk.suggested(data)
        .or_else(|| (desk.career.delivered(data.rules.starter) == 0).then_some(data.rules.starter))
}

fn interact(
    event: On<Activate>,
    markers: Query<&Marker>,
    mut session: ResMut<Session>,
    blocked: Res<GameplayInputBlocked>,
    mut pending: ResMut<PendingInteraction>,
) {
    if !blocked.is_blocked()
        && pending.0.is_none()
        && markers.get(event.entity).is_ok_and(|m| m.reachable)
    {
        pending.0 = Some(session.request(SessionOperation::Interact));
    }
}

pub(super) fn spawn_markers(
    mut commands: Commands,
    panel: CareerPanel,
    points: Query<(Entity, &InteractionPoint, Option<&QuestAnchor>)>,
    markers: Query<&Marker>,
) {
    let CareerPanel {
        desk,
        data,
        assets,
        blocked,
        interaction: pending,
    } = panel;
    if desk.open() || blocked.is_blocked() || pending.0.is_some() {
        return;
    }
    let career = &desk.career;
    let chosen = guide(&desk, &data);
    let package_station = career
        .inventory
        .held()
        .and_then(|item| item.kind.definition(&data))
        .filter(|d| !d.contents.is_empty())
        .map(|d| d.station.as_str());
    let next = career
        .work_target(&data)
        .or(package_station)
        .or_else(|| chosen.map(|r| r.profile(&data).contact.as_str()))
        .or_else(|| career.pickup(&data))
        .or_else(|| {
            data.uses_stations(career.active)
                .then(|| career.active.profile(&data).route[0].as_str())
        });
    for (entity, point, anchor) in &points {
        let key = point.dialogue.as_str();
        let pennant = career.job.as_ref().is_some_and(|j| {
            j.field.tool == Some(civic_game::Utility::Pennant)
                && (j.field.assist.active || j.field.assist.linked)
                && j.route(&data).last() == Some(&point.dialogue)
        });
        let alternate = career.job.as_ref().is_some_and(|j| {
            j.field.tool == Some(civic_game::Utility::Adapter)
                && j.done == 0
                && j.role.profile(&data).backup == key
        });
        let priority = next == Some(key) || pennant || alternate;
        let board = key == data.rules.board;
        if !priority
            && (career.job.is_some()
                || chosen.is_some()
                || !(board || (anchor.is_some() && data.contact(key).is_some())))
        {
            continue;
        }
        if markers.iter().any(|m| m.target == entity) {
            continue;
        }
        let symbol = if board {
            Icon::Journal
        } else if data.contact(key).is_some() {
            Icon::Chat
        } else {
            Icon::Objective
        };
        commands.spawn((
            CareerRoot,
            Marker {
                target: entity,
                priority,
                reachable: false,
            },
            world_marker(&assets, symbol, priority),
            observe(interact),
        ));
    }
}

/// Track targets by entity so live scene replacement cannot leave stale prompts.
pub(super) fn track(
    mut commands: Commands,
    mut markers: Query<(Entity, &mut Node, &mut Marker, &Children)>,
    mut labels: Query<&mut Text, With<MarkerLabel>>,
    cameras: Query<(&Camera, &GlobalTransform), With<ControlledCamera>>,
    points: Query<(&Position, &InteractionPoint)>,
    doors: Query<(&Position, &Doorway)>,
    (session, data): (Res<Session>, Res<GameData>),
) {
    let (Ok((camera, transform)), Some(origin)) = (cameras.single(), session.position()) else {
        return;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    let inside = |at: Vec3| {
        doors
            .iter()
            .find(|(p, d)| d.exit && at.distance(p.0) <= Doorway::ROOM_RADIUS)
    };
    let room = inside(origin);
    let nearest = points
        .iter()
        .filter(|(p, point)| {
            p.0.distance(origin) <= point.range
                && (point.dialogue == data.rules.board || data.name(&point.dialogue).is_some())
        })
        .min_by_key(|(p, _)| FloatOrd(p.0.distance_squared(origin)))
        .map(|(_, point)| point.dialogue.as_str());
    for (id, mut node, mut marker, children) in &mut markers {
        let Ok((pos, point)) = points.get(marker.target) else {
            commands.entity(id).despawn();
            continue;
        };
        let key = point.dialogue.as_str();
        let contact = data.contact(key).is_some();
        let destination = inside(pos.0);
        let (at, name, via_door) = if let Some((exit, d)) = room
            && destination.is_none_or(|(_, target)| target.pair != d.pair)
        {
            (exit.0, "Exit", true)
        } else if room.is_none()
            && let Some((_, target)) = destination
            && let Some((entry, d)) = doors.iter().find(|(_, d)| !d.exit && d.pair == target.pair)
        {
            (entry.0, d.name.as_str(), true)
        } else {
            (pos.0, data.name(key).unwrap_or("Job board"), false)
        };
        let working = !contact
            && data
                .site(key)
                .is_some_and(|s| s.task != civic_game::Task::Response);
        if (via_door && !marker.priority)
            || (working && !via_door && origin.distance(at) <= point.range)
        {
            node.display = Display::None;
            marker.reachable = false;
            continue;
        }
        let world = at + Vec3::Y * if contact && !via_door { 2.1 } else { 1.2 };
        let Some(pixel) = camera.world_to_viewport(transform, world).ok().or_else(|| {
            let delta = world - origin;
            marker.priority.then(|| {
                size / 2.
                    + Vec2::new(
                        transform.right().dot(delta),
                        -transform.forward().dot(delta),
                    ) * 1000.
            })
        }) else {
            node.display = Display::None;
            continue;
        };
        position_marker(&mut node, pixel, size, marker.priority);
        marker.reachable = if via_door {
            origin.distance(at) <= Doorway::RANGE
        } else {
            nearest == Some(key)
        };
        let label = if marker.reachable {
            if via_door {
                name.to_string()
            } else if contact {
                format!("Talk to {name}")
            } else {
                format!("Use {name}")
            }
        } else {
            format!("{name}   {:.0} m", origin.distance(at).ceil())
        };
        for child in children.iter() {
            if let Ok(mut text) = labels.get_mut(child)
                && text.0 != label
            {
                text.0.clone_from(&label);
            }
        }
    }
}
