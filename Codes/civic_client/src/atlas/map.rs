//! World destinations come from the live scene, including the separate indoor floors.
use super::actions::{self, MapSelection};
use crate::{
    flow::destination,
    panels::View,
    quests::{self, Tracking},
    session::Session,
};
use bevy::{
    ecs::system::SystemParam, input_focus::tab_navigation::TabIndex, math::FloatOrd, prelude::*,
    ui_widgets::Button,
};
use civic_game::{Doorway, GameData, InteractionPoint, Position};
use civic_ui::{self as ui, GameplayIcon as Icon, career::row};

#[derive(SystemParam)]
pub(crate) struct Places<'w, 's> {
    doors: Query<'w, 's, (Entity, &'static Position, &'static Doorway)>,
    points: Query<'w, 's, (Entity, &'static Position, &'static InteractionPoint)>,
    session: Option<Res<'w, Session>>,
}

impl Places<'_, '_> {
    pub fn name<'a>(&'a self, data: &'a GameData, e: Entity) -> Option<&'a str> {
        self.doors
            .get(e)
            .ok()
            .map(|(_, _, d)| d.name.as_str())
            .or_else(|| {
                self.points
                    .get(e)
                    .ok()
                    .and_then(|(_, _, p)| data.name(&p.dialogue))
            })
    }

    fn indoors(&self, pos: Vec3) -> Option<&Doorway> {
        self.doors
            .iter()
            .find(|(_, p, d)| d.exit && p.0.distance(pos) <= Doorway::ROOM_RADIUS)
            .map(|(_, _, d)| d)
    }

    fn outside(&self, pos: Vec3) -> Vec3 {
        self.indoors(pos)
            .and_then(|d| {
                self.doors
                    .iter()
                    .find(|(_, _, entry)| !entry.exit && entry.pair == d.pair)
            })
            .map_or(pos, |(_, p, _)| p.0)
    }

    pub fn address(&self, key: &str) -> Option<&str> {
        self.points
            .iter()
            .find(|(_, _, p)| p.dialogue == key)
            .map(|(_, pos, _)| {
                self.indoors(pos.0)
                    .map_or_else(|| district(pos.0), |d| d.name.as_str())
            })
    }
}

/// Arriving inside the selected building returns the marker to the current job.
pub(super) fn arrival(places: Places, tracking: Option<ResMut<Tracking>>) {
    let Some(mut tracking) = tracking else {
        return;
    };
    let Some(target) = tracking.destination() else {
        return;
    };
    let Some(feet) = places.session.as_ref().and_then(|s| s.position()) else {
        return;
    };
    let arrived = if let Ok((_, _, door)) = places.doors.get(target) {
        places
            .indoors(feet)
            .is_some_and(|exit| exit.pair == door.pair)
    } else {
        places.points.get(target).is_err()
    };
    if arrived {
        tracking.clear_waypoint();
    }
}

fn district(pos: Vec3) -> &'static str {
    if pos.x >= 106. {
        "Pinewater"
    } else if pos.x > 12. {
        "Eastbank"
    } else if pos.x >= -12. {
        "Canal"
    } else if pos.z < -40. {
        "Central Exchange"
    } else if pos.z > 12. {
        "Foundry Row"
    } else {
        "Alder Market"
    }
}

fn pin(at: Vec3, size: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent((at.x + 144.) / 344. * 100.),
        top: percent((at.z + 104.) / 208. * 100.),
        margin: UiRect::axes(px(-size * 0.5), px(-size * 0.5)),
        width: px(size),
        height: px(size),
        border_radius: BorderRadius::MAX,
        border: UiRect::all(px(2)),
        ..default()
    }
}

pub(crate) fn map(
    v: &View,
    parent: &mut ChildSpawnerCommands,
    places: &Places,
    tracking: &Tracking,
    selection: &MapSelection,
) {
    let feet = places.session.as_ref().and_then(|s| s.position());
    let here = feet.map(|p| places.outside(p));
    let mut sites: Vec<_> = places
        .doors
        .iter()
        .filter(|(_, _, d)| !d.exit && !d.name.ends_with(|ch: char| ch.is_ascii_digit()))
        .map(|(e, p, d)| (e, p.0, d.name.as_str()))
        .collect();
    sites.extend(places.points.iter().filter_map(|(e, p, point)| {
        let site = v.data.site(&point.dialogue)?;
        (p.0.x >= 106. && places.indoors(p.0).is_none()).then_some((e, p.0, site.name.as_str()))
    }));
    sites.sort_by_key(|(_, p, name)| (FloatOrd(here.map_or(0., |h| h.distance(*p))), *name));
    let objective = tracking
        .guide()
        .map(|r| r.profile(v.data).contact.as_str())
        .or_else(|| v.career.work_target(v.data))
        .or_else(|| {
            tracking
                .suggested(v.career, v.data)
                .map(|r| r.profile(v.data).contact.as_str())
        });
    let stop = objective
        .and_then(|key| places.points.iter().find(|(_, _, p)| p.dialogue == key))
        .map(|(_, pos, _)| places.outside(pos.0));
    let selected = sites
        .iter()
        .find(|(e, _, _)| Some(*e) == selection.0.or(tracking.destination()))
        .or_else(|| sites.iter().find(|(_, pos, _)| Some(*pos) == stop))
        .or_else(|| sites.first());
    v.panel(parent, 60., |p| {
        v.heading(p, Icon::Map, destination(v.data));
        if let Some(pos) = here {
            let room = feet.and_then(|at| places.indoors(at));
            v.accent(
                p,
                format!(
                    "You   /   {}",
                    room.map_or_else(|| district(pos), |d| d.name.as_str())
                ),
            );
        }
        p.spawn((
            ImageNode::new(v.assets.artwork("atlas")),
            Node {
                width: percent(100),
                aspect_ratio: Some(344. / 208.),
                flex_shrink: 0.,
                ..default()
            },
        ))
        .with_children(|map| {
            for (e, pos, name) in &sites {
                let selected = selected.is_some_and(|s| s.0 == *e);
                map.spawn((
                    Button,
                    TabIndex(0),
                    actions::Choice::Place(*e),
                    ui::Tooltip::new(*name),
                    pin(*pos, if selected { 22. } else { 13. }),
                    BorderColor::all(ui::WHITE),
                    BackgroundColor(if selected { ui::TEAL } else { ui::INK }),
                ));
            }
            if let Some(pos) = here {
                map.spawn((
                    pin(pos, 12.),
                    BorderColor::all(ui::WHITE),
                    BackgroundColor(Color::srgb(0.97, 0.43, 0.12)),
                    Pickable::IGNORE,
                ));
            }
        });
        p.spawn(row()).with_children(|r| {
            r.spawn(ui::badge(v.assets, "You", Color::srgb(0.72, 0.29, 0.055)));
            r.spawn(ui::badge(v.assets, "Selected", ui::TEAL));
            r.spawn(ui::badge(v.assets, "Landmark", ui::INK));
        });
        if let Some(report) = &v.career.report
            && let Some(site) = report.last_site.as_deref().and_then(|k| v.data.site(k))
        {
            let role = report.role.profile(v.data);
            let work = if report.routine {
                &role.name
            } else if report.placement {
                &role.placement
            } else {
                &role.job
            };
            p.spawn(ui::list_item(
                v.assets,
                format!("{}   /   {work}", site.name),
                &site.result,
            ));
        }
    });
    v.panel(parent, 40., |p| {
        let Some(&(target, at, name)) = selected else {
            p.spawn(ui::empty_state(
                v.assets,
                "City map",
                "Waiting for location data.",
            ));
            return;
        };
        v.heading(p, Icon::Objective, name);
        if let Some(pos) = here {
            v.accent(
                p,
                format!("{}   •   {:.0} m", district(at), pos.distance(at)),
            );
            if let Some(room) = feet.and_then(|f| places.indoors(f)) {
                v.note(
                    p,
                    if room.name == name {
                        "Inside".to_string()
                    } else {
                        format!("Via {} exit", room.name)
                    },
                );
            }
        }
        for role in v.data.professions() {
            let profile = role.profile(v.data);
            if places.address(&profile.contact) == Some(name)
                && let Some(contact) = v.data.name(&profile.contact)
            {
                v.body(p, contact);
            }
        }
        if Some(at) == stop
            && let Some(label) = objective.and_then(|key| v.data.name(key))
        {
            v.accent(p, format!("Objective   •   {label}"));
        }
        let tracked = tracking.destination() == Some(target);
        v.button(
            p,
            if tracked {
                "Stop tracking"
            } else {
                "Track location"
            },
            actions::Choice::TrackPlace((!tracked).then_some(target)),
            !tracked,
        );
        v.heading(p, Icon::Map, "Landmarks");
        for &(e, pos, name) in &sites {
            v.choice(
                p,
                name,
                district(pos),
                actions::Choice::Place(e),
                e == target,
            );
        }
    });
}

pub(crate) fn people(v: &View, parent: &mut ChildSpawnerCommands, places: &Places) {
    v.panel(parent, 55., |p| {
        v.heading(p, Icon::Chat, "Contacts");
        for role in v
            .data
            .professions()
            .filter(|r| v.career.unlocked(*r) || v.career.eligible(v.data, *r).is_ok())
        {
            let profile = role.profile(v.data);
            let Some(name) = v.data.name(&profile.contact) else {
                continue;
            };
            p.spawn(ui::panel(v.assets)).with_children(|card| {
                card.spawn(row()).with_children(|r| {
                    let icon = if v.career.unlocked(role) {
                        v.icon(role)
                    } else {
                        Icon::Chat
                    };
                    r.spawn(icon.image(v.assets, 24.));
                    v.accent(r, name);
                    if let Some(address) = places.address(&profile.contact) {
                        v.note(r, address);
                    }
                });
                v.body(
                    card,
                    if v.career.delivered(role) > 0 {
                        &profile.job
                    } else {
                        &profile.placement
                    },
                );
                v.link(card, format!("Find {name}"), quests::Choice::Guide(role));
            });
        }
    });
    v.panel(parent, 45., |p| {
        v.heading(p, Icon::Party, "Party");
        p.spawn(row()).with_children(|r| {
            r.spawn(v.icon(v.career.active).image(v.assets, 32.));
            v.body(r, v.career.active.profile(v.data).name.as_str());
            r.spawn(ui::badge(v.assets, "You", ui::TEAL));
        });
        if let Some(job) = &v.career.job {
            let role = job.role.profile(v.data);
            v.accent(
                p,
                if job.field.routine {
                    "Personal practice"
                } else if v.career.delivered(job.role) > 0 {
                    &role.job
                } else {
                    &role.placement
                },
            );
            p.spawn(ui::progress(
                v.assets,
                job.done as f32 / job.required.max(1) as f32,
            ));
        }
        v.note(p, "Solo session");
        v.heading(p, Icon::Company, "Company");
        v.note(p, "No company membership");
    });
}
