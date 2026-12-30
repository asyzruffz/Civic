use super::layout::PanelContext;
use crate::{
    atlas::Places,
    camera::ControlledCamera,
    input::GameplayInputBlocked,
    interaction::PendingInteraction,
    panels::{Control, Page, PanelRoot, View},
    quests::Tracking,
    session::Session,
    work::Hint,
};
use bevy::{
    math::FloatOrd,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_game::{Career, Doorway, GameData, InteractionPoint, Position, Profession, QuestAnchor};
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

pub(super) fn spawn(commands: &mut Commands, v: &View, places: &Places, tracking: &Tracking) {
    let c = v.career;
    let mut objective =
        if let Some(name) = tracking.destination().and_then(|e| places.name(v.data, e)) {
            name.to_owned()
        } else if let Some(role) = tracking.guide() {
            format!(
                "Talk to {}",
                v.data.name(&role.profile(v.data).contact).unwrap()
            )
        } else if let Some(job) = &c.job {
            format!(
                "{}   •   {}/{}",
                v.data.name(c.work_target(v.data).unwrap()).unwrap(),
                job.done,
                job.required
            )
        } else if let Some(role) = guide(v.career, v.data, tracking) {
            format!(
                "Talk to {}",
                v.data.name(&role.profile(v.data).contact).unwrap()
            )
        } else if let Some(story) = tracking.tracked_story(c, v.data) {
            format!(
                "{}   •   {}/{}",
                story.brief(v.data).title,
                c.quests.handoffs(story).len(),
                story.brief(v.data).steps.len()
            )
        } else {
            format!(
                "{:?}   •   {} practice",
                c.rank(v.data, c.active),
                c.practice(c.active)
            )
        };
    if let Some(item) = c.inventory.held().or_else(|| c.cargo()) {
        objective = format!("{}   •   {}", item.kind.name(v.data), objective);
    }
    v.spawn_hud(
        commands,
        PanelRoot,
        CareerHud {
            icon: v.icon(c.active),
            title: format!("{}   /   {} XP", c.active.profile(v.data).name, c.xp),
            objective,
            deadline: c.job.as_ref().map(|j| j.deadline),
            balance: format!("{} credits  •  {} rep", c.credits, c.reputation),
            buttons: [
                ("Career", v.icon(c.active), Page::Paths),
                ("Skills", Icon::Effect, Page::Skills),
                ("Bag", Icon::Inventory, Page::Bag),
                ("Journal", Icon::Journal, Page::Journal),
                ("Map", Icon::Map, Page::Map),
                ("People", Icon::Party, Page::Community),
            ]
            .map(|(label, icon, page)| {
                (
                    label,
                    icon,
                    Control::Shortcut(page),
                    v.panel_navigation.page == page
                        || (page == Page::Skills && v.panel_navigation.page == Page::Preparation),
                )
            }),
        },
    );
}

fn guide(career: &Career, data: &GameData, tracking: &Tracking) -> Option<Profession> {
    tracking
        .suggested(career, data)
        .or_else(|| (career.delivered(data.rules.starter) == 0).then_some(data.rules.starter))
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
    panel: PanelContext,
    tracking: Res<Tracking>,
    points: Query<(Entity, &InteractionPoint, Option<&QuestAnchor>)>,
    markers: Query<&Marker>,
) {
    let PanelContext {
        panel_navigation,
        state,
        data,
        assets,
        blocked,
        interaction: pending,
    } = panel;
    if panel_navigation.open() || blocked.is_blocked() || pending.0.is_some() {
        return;
    }
    let career = &state.career;
    let chosen = guide(career, &data, &tracking);
    if let Some(target) = tracking.destination() {
        if !markers.iter().any(|m| m.target == target) {
            commands.spawn((
                PanelRoot,
                Marker {
                    target,
                    priority: true,
                    reachable: false,
                },
                world_marker(&assets, Icon::Map, true),
                observe(interact),
            ));
        }
        return;
    }
    let package_station = career
        .inventory
        .held()
        .and_then(|item| item.kind.definition(&data))
        .filter(|d| !d.contents.is_empty())
        .map(|d| d.station.as_str());
    let next = tracking
        .guide()
        .map(|r| r.profile(&data).contact.as_str())
        .or_else(|| career.work_target(&data))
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
            PanelRoot,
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

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct MarkerContext<'w> {
    session: Res<'w, Session>,
    data: Res<'w, GameData>,
    settings: Option<Res<'w, crate::settings::GameSettings>>,
    bindings: Res<'w, crate::input::KeyBindings>,
}

/// Track targets by entity so live scene replacement cannot leave stale prompts.
pub(super) fn track(
    mut commands: Commands,
    mut markers: Query<(Entity, &mut Node, &mut Marker, &Children)>,
    mut labels: Query<&mut Text, With<MarkerLabel>>,
    cameras: Query<(&Camera, &GlobalTransform), With<ControlledCamera>>,
    points: Query<(&Position, &InteractionPoint)>,
    doors: Query<(&Position, &Doorway)>,
    context: MarkerContext,
) {
    let MarkerContext {
        session,
        data,
        settings,
        bindings,
    } = context;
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
    let prefs = settings.as_ref().map(|s| s.preferences).unwrap_or_default();
    for (id, mut node, mut marker, children) in &mut markers {
        if !prefs.nearby && !marker.priority {
            node.display = Display::None;
            marker.reachable = false;
            continue;
        }
        let (pos, key, place) = if let Ok((pos, point)) = points.get(marker.target) {
            (pos, point.dialogue.as_str(), None)
        } else if let Ok((pos, door)) = doors.get(marker.target) {
            (pos, "", Some(door.name.as_str()))
        } else {
            commands.entity(id).despawn();
            continue;
        };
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
            (
                pos.0,
                place.or_else(|| data.name(key)).unwrap_or("Job board"),
                place.is_some(),
            )
        };
        let working = !contact
            && data
                .site(key)
                .is_some_and(|s| s.task != civic_game::Task::Response);
        if (via_door && !marker.priority) || (working && !via_door && nearest == Some(key)) {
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
                format!(
                    "[{}] Talk to {name}",
                    bindings.label(crate::input::Action::Interact)
                )
            } else {
                format!(
                    "[{}] Use {name}",
                    bindings.label(crate::input::Action::Interact)
                )
            }
        } else if prefs.distances {
            format!("{name}   {:.0} m", origin.distance(at).ceil())
        } else {
            name.to_owned()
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

type PromptLabel<'a> = (
    &'a mut TextFont,
    &'a mut TextColor,
    Has<MarkerLabel>,
    Option<&'a ChildOf>,
);
type WorldPrompt = Or<(With<MarkerLabel>, With<Hint>)>;

pub(super) fn accessibility(
    settings: Option<Res<crate::settings::GameSettings>>,
    mut markers: Query<(&mut BackgroundColor, &Marker)>,
    mut prompts: Query<PromptLabel, WorldPrompt>,
) {
    let Some(settings) = settings else { return };
    let prefs = settings.preferences;
    for (mut background, marker) in &mut markers {
        background.set_if_neq(BackgroundColor(if prefs.contrast {
            Color::BLACK
        } else if marker.priority {
            civic_ui::TEAL
        } else {
            civic_ui::PAPER
        }));
    }
    for (mut font, mut color, label, parent) in &mut prompts {
        let size = bevy::text::FontSize::Px(if label {
            if prefs.large_prompts { 17. } else { 14. }
        } else if prefs.large_prompts {
            20.
        } else {
            16.
        });
        if font.font_size != size {
            font.font_size = size;
        }
        if label {
            let bright = prefs.contrast
                || parent
                    .and_then(|p| markers.get(p.parent()).ok())
                    .is_some_and(|(_, marker)| marker.priority);
            color.set_if_neq(TextColor(if bright { Color::WHITE } else { civic_ui::INK }));
        }
    }
}
