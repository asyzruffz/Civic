//! Text equivalents for the physical devices and the last confirmed change.
use super::{
    desk::Desk,
    field::{KEYS, WorkFocus},
};
use crate::{
    flow::Screen,
    input::{Action, GameplayInputBlocked, KeyBindings},
};
use bevy::prelude::*;
use civic_game::{FieldWork, GameData, Stroke, Task};
use civic_ui::UiAssets;

fn guidance(task: Task, work: &FieldWork, bindings: &KeyBindings) -> String {
    let [l, u, r, d] = KEYS.map(|(key, _)| bindings.label(key));
    let action = bindings.label(Action::Interact);
    let goal = work.goal(task);
    let current = work.cursor;
    let tip = match task {
        Task::Play => {
            let notes = work.phrase().map(|s| match s {
                Stroke::Left => &l,
                Stroke::Up => &u,
                Stroke::Right => &r,
                _ => &d,
            });
            let sequence = notes
                .iter()
                .enumerate()
                .map(|(i, k)| {
                    if i == current as usize {
                        format!("[{k}]")
                    } else {
                        k.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("  ");
            format!("Echo   {sequence}    {current}/5")
        }
        Task::Pair => {
            let [a, b, c, diff] = work.ledger();
            format!(
                "{l} / {r} slide slip   •   Line {}   •   Differences  [{a:+}  {b:+}  {c:+}  {diff:+}]   •   {u} file at zero",
                current + 1
            )
        }
        Task::Balance => {
            format!("Level {current} / {goal}     {l} −1    {r} +1    {u} +3    {d} −3")
        }
        Task::Fit => {
            let sides = ["top", "right", "bottom", "left"];
            format!(
                "{l} / {r} rotate  •  {} → {}  •  {u} fit",
                sides[current as usize], sides[goal as usize]
            )
        }
        Task::Route => format!(
            "{l} {u} {r} {d} move   •   Tile {} → {}   •   Avoid {}   (1–9, row by row)",
            current + 1,
            goal + 1,
            work.barrier() + 1
        ),
        Task::Take => return format!("[{action}]    Pick up"),
        Task::Hand => return format!("[{action}]    Hand over"),
        Task::Meet => return format!("[{action}]    Talk"),
        Task::Response => return String::new(),
    };
    format!("Hold {action}    •    {tip}")
}

#[derive(Component)]
pub(super) struct Hint;

#[derive(Default)]
pub(super) struct Feedback {
    previous: Option<(String, u8, u8, u32, u32)>,
    line: String,
    until: f32,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct HintContext<'w> {
    desk: Res<'w, Desk>,
    data: Res<'w, GameData>,
    focus: Res<'w, WorkFocus>,
    keys: Res<'w, KeyBindings>,
    blocked: Res<'w, GameplayInputBlocked>,
}

pub(super) fn hint(
    mut commands: Commands,
    context: HintContext,
    assets: Res<UiAssets>,
    time: Res<Time>,
    mut last: Local<Feedback>,
    mut labels: Query<(Entity, &mut Text), With<Hint>>,
) {
    let HintContext {
        desk,
        data,
        focus,
        keys,
        blocked,
    } = context;
    let career = &desk.career;
    let now = time.elapsed_secs();
    let job = career.job.as_ref();
    let state = job.map(|j| {
        (
            j.destination(&data).to_owned(),
            j.done,
            j.field.errors,
            career.practice(j.role),
            career.xp,
        )
    });
    if state != last.previous {
        if let Some((key, step, errors, practice, xp)) = last.previous.take() {
            let another = job.is_some_and(|j| j.field.dispatch && career.xp > xp);
            let completed =
                another || job.is_some_and(|j| j.done > step) || (job.is_none() && career.xp > xp);
            if completed && let Some(site) = data.site(&key) {
                last.line = site.result.clone();
                let role = job.map_or(career.active, |j| j.role);
                let gained = career.practice(role).saturating_sub(practice);
                if gained > 0 {
                    last.line.push_str(&format!("    +{gained} practice"));
                }
                if another || job.is_none_or(|j| j.done == j.required) {
                    last.line
                        .push_str(&format!("    +{} XP", FieldWork::RESULT_XP));
                }
                last.until = now + 3.;
            } else if job.is_some_and(|j| j.field.errors > errors) {
                last.line = match data.site(&key).map(|s| s.task) {
                    Some(Task::Play) => "Missed the cue. Start the phrase again.",
                    Some(Task::Route) => "Blocked. Try a different direction.",
                    Some(Task::Pair) => {
                        "Two lines still disagree. Slide the slip to the short line."
                    }
                    Some(Task::Fit) => "The tabs are misaligned. Rotate before fitting.",
                    _ => "Outside the scale. Adjust back toward the target.",
                }
                .into();
                last.until = now + 1.4;
            }
        }
        last.previous = state;
    }
    let mut lines = Vec::new();
    if let Some(message) = &desk.error {
        lines.push(message.clone());
    } else if now < last.until && !last.line.is_empty() {
        lines.push(last.line.clone());
    }
    let cycle = keys.label(Action::Continue);
    if let Some(site) = focus.preview.as_ref().and_then(|key| data.site(key)) {
        if let Some(role) = data.professions().find(|r| {
            let p = r.profile(&data);
            p.route.contains(&site.key)
                || p.dispatch
                    .as_ref()
                    .is_some_and(|(_, route)| route.contains(&site.key))
        }) {
            let profile = role.profile(&data);
            lines.push(format!(
                "{}   •   {}   •   {}   •   [{cycle}] Next",
                site.name, profile.name, profile.kit
            ));
            lines.push(site.instruction.clone());
            lines.push(format!("Result   •   {}", site.result));
            if let Some(goods) = data.item(&site.produces) {
                let free = career
                    .inventory
                    .space(&data, civic_game::Location::Bag)
                    .free();
                let kind = if goods.sealed { "Sealed" } else { "Ready" };
                let source = if profile
                    .dispatch
                    .as_ref()
                    .is_some_and(|(_, route)| route[0] == site.key)
                {
                    "Entrusted"
                } else {
                    "Station"
                };
                lines.push(format!(
                    "{source}   •   {}   •   {kind}   •   {} spaces   •   {free} free",
                    goods.name,
                    goods.size.spaces()
                ));
            }
        }
    } else if let Some(site) = focus.site.as_ref().and_then(|key| data.site(key)) {
        let e = keys.label(Action::Interact);
        if focus.active
            && let Some(item) = career.inventory.slot(civic_game::Location::Tray)
        {
            lines.push(format!(
                "[{e}] Collect {} from tray   •   {} spaces",
                item.kind.name(&data),
                item.spaces(&data)
            ));
        } else if focus.active
            && let Some(job) = job
        {
            let alternate = job.role.profile(&data).backup == site.key;
            let site = job.station(&data).unwrap_or(site);
            if alternate {
                lines.push(format!("[{e}] Print a test slip here with the adapter"));
            } else {
                lines.push(site.instruction.clone());
                lines.push(guidance(site.task, &job.field, &keys));
                if let Some(hint) = super::utility::hint(job, &data, &keys) {
                    lines.push(hint);
                }
            }
            let recovered = job.field.tool == Some(civic_game::Utility::Release)
                && job.field.assist.linked
                && job.done + 1 == job.required;
            let space = career.inventory.space(&data, civic_game::Location::Bag);
            let returned = career
                .inventory
                .items()
                .find(|i| !recovered && i.reserved > 0 && i.available() == 0)
                .map_or(0, |i| i.spaces(&data));
            let input = career.cargo().map_or(0, |i| i.spaces(&data)) + returned;
            let output = data.item(&site.produces);
            let size = if career.inventory.using_tray() {
                0
            } else {
                output.map_or(0, |d| d.size.spaces())
            };
            let destination = if career.inventory.using_tray() {
                "Tray"
            } else {
                "Bag"
            };
            let cost = if recovered {
                "Recovered fitting"
            } else if career.inventory.items().any(|i| i.reserved > 0) {
                "Personal supply"
            } else {
                "Site stock"
            };
            lines.push(format!(
                "{cost}   •   {destination}   •   {}   •   Bag {}/12 → {}/12   •   [{}] Inventory",
                output.map_or("Hand off", |d| &d.name),
                12 - space.free(),
                12 - space.free() - input + size,
                keys.label(Action::Bag)
            ));
        } else if focus.active {
            let profile = career.active.profile(&data);
            let activity = if career.pickup(&data) == Some(&site.key) {
                if let Some(scan) = super::utility::scan(career, &data) {
                    lines.push(scan);
                }
                format!(
                    "Collect order   •   {} spaces   •   {} waiting",
                    data.item(&site.produces).map_or(0, |d| d.size.spaces()),
                    career.waiting(career.active)
                )
            } else {
                let source = if career
                    .inventory
                    .slot(civic_game::Location::Primary)
                    .is_some()
                {
                    "equipped"
                } else {
                    "on loan"
                };
                format!("Personal practice   •   {} {source}", profile.kit)
            };
            lines.push(format!(
                "[{e}]   {}   •   {activity}   •   {} min   •   {} XP",
                profile.name,
                data.rules.window_seconds / 60,
                FieldWork::RESULT_XP
            ));
            lines.push(format!("{}   •   [{cycle}] Details", site.instruction));
        } else if job.is_none() {
            lines.push(format!(
                "[{e}]   Inspect {}   •   [{cycle}] Details",
                site.name
            ));
        }
        if data.home_station(&site.key) && job.is_none() {
            let key = keys.label(Action::Bag);
            if let Some(package) = career
                .inventory
                .held()
                .and_then(|i| i.kind.definition(&data))
                .filter(|d| !d.contents.is_empty() && d.station == site.key)
            {
                lines.push(format!("[{key}] Select {} to unpack here", package.name));
            } else {
                lines.push(format!("[{key}] Inventory and locker"));
            }
        }
    }
    if let Some(item) = career.inventory.held().or_else(|| career.cargo())
        && lines.is_empty()
    {
        lines.push(format!(
            "{:?}   •   {} #{}   •   [{}] Inventory",
            item.location,
            item.kind.name(&data),
            item.id,
            keys.label(Action::Bag)
        ));
    }
    if lines.is_empty() || desk.open() || blocked.is_blocked() {
        for (id, _) in &labels {
            commands.entity(id).despawn();
        }
        return;
    }
    let label = lines.join("\n");
    if let Ok((_, mut text)) = labels.single_mut() {
        if text.0 != label {
            text.0 = label;
        }
        return;
    }
    commands.spawn((
        Hint,
        DespawnOnExit(Screen::Gameplay),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(26),
            left: percent(50),
            max_width: percent(90),
            padding: UiRect::axes(px(17), px(10)),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50., 0.)),
        BackgroundColor(Color::srgba(0.05, 0.13, 0.17, 0.96)),
        TextLayout::justify(Justify::Center),
        civic_ui::text(label, assets.semibold.clone(), 16., Color::WHITE),
    ));
}
