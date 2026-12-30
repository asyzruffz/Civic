//! Render only confirmed custody and station state. A marker never owns the work.
use crate::session::GameplayState;
use crate::{character::LocallyControlled, flow::Screen};
use bevy::prelude::*;
use civic_game::{GameData, InteractionPoint, LocalId, Position, SceneRef, Task, VisualKey};

#[derive(Component)]
pub(super) struct WorkDisplay;

fn piece(commands: &mut Commands, parent: Entity, id: &str, position: Vec3) {
    commands.spawn((
        WorkDisplay,
        ChildOf(parent),
        Transform::from_translation(position),
        Visibility::default(),
        VisualKey(format!("models.work.items.{id}")),
    ));
}

type Station = (
    Entity,
    &'static InteractionPoint,
    &'static Position,
    Option<&'static Children>,
    Has<SceneRef>,
);

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct WorkScene<'w, 's> {
    actors: Query<'w, 's, Entity, With<LocallyControlled>>,
    points: Query<'w, 's, Station>,
    stock: Query<'w, 's, (&'static LocalId, &'static mut Visibility)>,
    displays: Query<'w, 's, Entity, With<WorkDisplay>>,
}

pub(super) fn display(
    mut commands: Commands,
    state: Res<GameplayState>,
    data: Res<GameData>,
    scene: WorkScene,
    mut previous: Local<Option<civic_game::Career>>,
) {
    let WorkScene {
        actors,
        points,
        mut stock,
        displays,
    } = scene;
    let job = &state.career.job;
    if previous.as_ref() == Some(&state.career) {
        return;
    }
    *previous = Some(state.career.clone());
    for id in &displays {
        commands.entity(id).try_despawn();
    }
    let held = state.career.inventory.held();
    let packed = state
        .career
        .cargo()
        .filter(|i| i.location == civic_game::Location::Bag && i.kind.size(&data).two_handed());
    if let Some(item) = held.or(packed)
        && let Some(def) = item.kind.definition(&data)
        && let Ok(player) = actors.single()
    {
        piece(
            &mut commands,
            player,
            &def.model,
            if held.is_none() {
                Vec3::new(0., 0.85, -0.44)
            } else if def.size.two_handed() {
                Vec3::new(0., 0.78, 0.58)
            } else {
                Vec3::new(0.48, 0.78, 0.43)
            },
        );
    }
    for (entity, point, at, children, device) in &points {
        let Some(site) = data
            .site(&point.dialogue)
            .filter(|s| s.task != Task::Response)
        else {
            continue;
        };
        if let Some(tray) = state.career.inventory.slot(civic_game::Location::Tray)
            && tray.source == site.key
        {
            piece(
                &mut commands,
                entity,
                &tray.kind.definition(&data).unwrap().model,
                Vec3::Y * 0.42,
            );
        }
        if let Some(stock) = state.career.inventory.items().find(|i| i.reserved > 0)
            && job
                .as_ref()
                .is_some_and(|j| j.destination(&data) == site.key)
        {
            piece(
                &mut commands,
                entity,
                &stock.kind.definition(&data).unwrap().model,
                Vec3::new(0.42, 0.4, 0.22),
            );
        }
        let finished = job
            .as_ref()
            .is_some_and(|j| j.route(&data)[..j.done as usize].contains(&site.key));
        if site.task == Task::Take
            && let Some(children) = children
        {
            for child in children.iter() {
                if let Ok((id, mut visibility)) = stock.get_mut(child)
                    && id.0 == "stock"
                {
                    *visibility = if finished {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                }
            }
        }
        if site.task == Task::Take {
            for courier in data.professions() {
                if let Some((_, route)) = &courier.profile(&data).dispatch
                    && site.key == route[0]
                    && state.career.waiting(courier) > 0
                {
                    piece(&mut commands, entity, &site.produces, Vec3::Y * 0.15);
                }
            }
        }
        let delivered = job.is_none()
            && state.career.report.as_ref().is_some_and(|r| {
                r.outcome == civic_game::Outcome::Full && r.last_site.as_ref() == Some(&site.key)
            });
        if (finished || delivered)
            && site.task == Task::Hand
            && !data.professions().any(|p| {
                p.profile(&data)
                    .dispatch
                    .as_ref()
                    .is_some_and(|(supplier, _)| {
                        supplier.profile(&data).route.last() == Some(&site.key)
                            && state.career.waiting(p) > 0
                    })
            })
        {
            piece(
                &mut commands,
                entity,
                &site.needs,
                Vec3::new(0., 0.83, 0.54),
            );
        }
        if (finished || delivered)
            && device
            && site.task == Task::Fit
            && site.produces.is_empty()
            && !site.needs.is_empty()
        {
            piece(&mut commands, entity, &site.needs, Vec3::Y * 0.36);
        }
        if !finished
            && !delivered
            && job
                .as_ref()
                .is_none_or(|j| site.key != j.destination(&data))
        {
            continue;
        }
        let origin = at.0 + Vec3::Y * if !device { 2.1 } else { 0.26 };
        let mut signal = |key: &str, x: f32, z: f32, w: f32, h: f32, d: f32| {
            commands.spawn((
                WorkDisplay,
                DespawnOnExit(Screen::Gameplay),
                VisualKey(format!("work.{key}")),
                Visibility::default(),
                Transform::from_translation(origin + Vec3::new(x, h / 2., z))
                    .with_scale(Vec3::new(w, h, d)),
            ));
        };
        if finished || delivered {
            signal("ready", 0., 0., 0.42, 0.13, 0.23);
            continue;
        }
        let Some(job) = job else { continue };
        let state = &job.field;
        let current = state.cursor;
        let goal = state.goal(site.task);
        use civic_game::Utility;
        if state.assist.active {
            match state.tool {
                Some(
                    Utility::Checklist
                    | Utility::Overlay
                    | Utility::Gauge
                    | Utility::Clock
                    | Utility::Cord,
                ) => {
                    for index in state.trail().into_iter().skip(1) {
                        let x = (f32::from(index % 3) - 1.) * 0.33;
                        let z = (f32::from(index / 3) - 1.) * 0.23;
                        signal("ready", x, z, 0.1, 0.09, 0.08);
                    }
                }
                Some(Utility::Lens) => {
                    for (offset, clue) in [(-0.58, current), (0.58, goal)] {
                        for cell in 0..9 {
                            let x = offset + (f32::from(cell % 3) - 1.) * 0.075;
                            let z = (f32::from(cell / 3) - 1.) * 0.075;
                            let color = if cell == clue {
                                "ready"
                            } else if cell == state.barrier() {
                                "blocked"
                            } else {
                                "empty"
                            };
                            signal(
                                color,
                                x,
                                z,
                                0.065,
                                if cell == clue { 0.18 } else { 0.05 },
                                0.065,
                            );
                        }
                    }
                }
                Some(Utility::Proposal) => {
                    let slot = state.assist.saved.unwrap_or(0);
                    signal(
                        "ready",
                        (f32::from(slot % 3) - 1.) * 0.33,
                        (f32::from(slot / 3) - 1.) * 0.23,
                        0.25,
                        0.04,
                        0.2,
                    );
                }
                Some(Utility::Clips) => {
                    signal(
                        "ready",
                        (f32::from(state.assist.saved.unwrap_or(0)) - 4.5) * 0.1,
                        -0.25,
                        0.1,
                        0.22,
                        0.08,
                    );
                }
                Some(Utility::Angle | Utility::Sightline | Utility::Scanner) => {
                    let (x, z) = [(0., -1.), (1., 0.), (0., 1.), (-1., 0.)][current as usize];
                    signal(
                        if goal == current { "ready" } else { "blocked" },
                        x * 0.52,
                        z * 0.38,
                        0.17,
                        0.28,
                        0.15,
                    );
                }
                Some(Utility::Cue) => signal(
                    "ready",
                    (f32::from(state.assist.saved.unwrap_or(0)) - 2.) * 0.2,
                    -0.2,
                    0.12,
                    0.26,
                    0.09,
                ),
                Some(Utility::Light) => signal("ready", 0., -0.18, 1.35, 0.22, 0.1),
                Some(Utility::Loop) => signal("ready", -0.3, -0.22, 0.35, 0.14, 0.12),
                _ => {}
            }
        }
        match site.task {
            Task::Pair => {
                signal("empty", -0.39, -0.06, 0.21, 0.06, 0.32);
                signal("piece", (current as f32 - 1.5) * 0.26, 0.04, 0.2, 0.1, 0.31);
                for (column, delta) in state.ledger().iter().enumerate() {
                    let color = match delta.signum() {
                        -1 => "goal",
                        1 => "blocked",
                        _ => "ready",
                    };
                    signal(
                        color,
                        (column as f32 - 1.5) * 0.26,
                        -0.27,
                        0.16,
                        0.04 + delta.abs() as f32 * 0.035,
                        0.07,
                    );
                }
            }
            Task::Route => {
                for (index, color, width) in [
                    (goal, "goal", 0.3),
                    (state.barrier(), "blocked", 0.27),
                    (current, "piece", 0.2),
                ] {
                    signal(
                        color,
                        (f32::from(index % 3) - 1.) * 0.33,
                        (f32::from(index / 3) - 1.) * 0.23,
                        width,
                        if color == "goal" { 0.05 } else { 0.22 },
                        0.19,
                    );
                }
            }
            Task::Fit => {
                for (index, color) in [(goal, "goal"), (current, "piece")] {
                    let (x, z) = [(0., -0.25), (0.38, 0.), (0., 0.25), (-0.38, 0.)][index as usize];
                    if color == "goal" {
                        signal(color, x, z, 0.24, 0.08, 0.19);
                    } else {
                        signal(color, x * 0.62, z * 0.62, 0.15, 0.28, 0.13);
                    }
                }
            }
            Task::Balance => {
                for i in 0..10 {
                    let color = if i == goal {
                        "goal"
                    } else if i <= current {
                        "piece"
                    } else {
                        "empty"
                    };
                    signal(
                        color,
                        (i as f32 - 4.5) * 0.1,
                        0.,
                        0.08,
                        if i == current { 0.3 } else { 0.09 },
                        0.39,
                    );
                }
            }
            Task::Play => {
                for i in 0..5 {
                    let color = if i < current {
                        "ready"
                    } else if i == current {
                        "goal"
                    } else {
                        "empty"
                    };
                    signal(
                        color,
                        (i as f32 - 2.) * 0.2,
                        0.,
                        0.155,
                        if i == current { 0.35 } else { 0.13 },
                        0.16,
                    );
                }
            }
            _ => {}
        }
    }
}
