//! Only the workstation the player opened contributes controls and stock.
use super::{
    BagView as View,
    bag::{option, quantity, recipe},
    selection::available,
    slots::{Cell, Zone},
};
use crate::panels::Control;
use bevy::prelude::*;
use civic_game::{BagAction as Action, CareerAction, Inventory, Location, Stroke};
use civic_ui::{GameplayIcon as Icon, career::grid};

fn sockets(v: &View, p: &mut ChildSpawnerCommands, key: &str) {
    let stock = &v.career.inventory;
    let active = v.career.work_target(v.data) == Some(key);
    let manual = active && v.data.site(key).is_some_and(|s| s.task.manual());
    let input = stock.items().find(|i| manual && i.reserved > 0);
    let tray = stock.slot(Location::Tray).filter(|i| i.source == key);
    let supply = if manual {
        Zone::Input
    } else {
        Zone::Slot(Location::Utility)
    };
    let entry = if manual {
        input
    } else {
        stock.slot(Location::Utility)
    };
    let label = if manual { "Supply input" } else { "Utility" };
    p.spawn(grid(3)).with_children(|r| {
        for (zone, title, item) in [
            (
                Zone::Slot(Location::Primary),
                "Primary tool",
                stock.slot(Location::Primary),
            ),
            (supply, label, entry),
            (Zone::Slot(Location::Tray), "Output tray", tray),
        ] {
            r.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            })
            .with_children(|col| {
                Cell {
                    index: None,
                    zone,
                    item: item.map(|i| i.id),
                }
                .draw(col, v, None);
                v.accent(col, title);
                if let Some(item) = item {
                    v.note(col, item.kind.name(v.data));
                } else if zone == Zone::Input {
                    v.note(col, "Site stock");
                } else if zone == Zone::Slot(Location::Tray) && active && stock.using_tray() {
                    v.note(col, "Reserved");
                } else {
                    v.note(col, "Empty");
                }
            });
        }
    });
}

pub(super) fn show(v: &View, p: &mut ChildSpawnerCommands, key: &str) {
    let c = v.career;
    let stock = &c.inventory;
    let Some(site) = v.data.site(key) else { return };
    v.heading(p, Icon::Tools, &site.name);
    sockets(v, p, key);
    if c.job.is_none() || c.work_target(v.data) == Some(key) {
        v.body(p, &site.instruction);
    } else if let Some(next) = c.work_target(v.data).and_then(|k| v.data.name(k)) {
        v.note(p, format!("Current assignment   •   Continue at {next}"));
    }
    if let Some(job) = &c.job {
        if c.work_target(v.data) == Some(key) {
            if let Some(item) = stock.slot(Location::Tray) {
                option(
                    v,
                    p,
                    format!("Collect {}", item.kind.name(v.data)),
                    Action::CollectTray,
                );
            } else if site.task.manual() {
                let supply = &job.role.profile(v.data).supply;
                v.note(p, format!("{supply} ×1   •   +1 correction"));
                if !site.produces.is_empty() {
                    option(
                        v,
                        p,
                        if stock.using_tray() {
                            "Send output to bag"
                        } else {
                            "Leave output on tray"
                        },
                        Action::OutputTray,
                    );
                }
                v.button(p, "Resume work", Control::Close, true);
            } else {
                let label = v
                    .data
                    .item(&site.produces)
                    .map_or_else(|| "Complete handoff".into(), |i| format!("Take {}", i.name));
                v.button(
                    p,
                    label,
                    Control::Submit(CareerAction::Operate {
                        step: job.done,
                        input: Stroke::Use,
                    }),
                    true,
                );
            }
        }
        if job.field.dispatch && available(v.state, v.storage, v.data, Action::Load(1)) {
            let waiting = c.waiting(job.role);
            v.accent(
                p,
                format!(
                    "{} in custody   •   {waiting} waiting",
                    c.dispatch_load().count()
                ),
            );
            let free = stock.space(v.data, Location::Bag).free();
            if waiting > 0 && free == 0 {
                v.note(p, "Free a bag slot to collect another order.");
            } else if waiting > 0 {
                let n = quantity(v, p, waiting.min(u32::from(free)) as u8);
                option(v, p, format!("Collect {n} from rack"), Action::Load(n));
            }
        }
    } else {
        if c.pickup(v.data) == Some(key) {
            v.button(
                p,
                "Collect order",
                Control::Submit(CareerAction::Collect),
                true,
            );
        }
        let role = c.active.profile(v.data);
        if role.route.first().is_some_and(|s| s == key) {
            v.button(
                p,
                format!("Start {} practice", role.name),
                Control::Submit(CareerAction::Practice),
                true,
            );
        }
        for (index, d) in v
            .data
            .rules
            .items
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.contents.is_empty() && d.station == key)
        {
            v.note(p, recipe(d));
            option(v, p, format!("Pack {}", d.name), Action::Pack(index as u16));
        }
    }
    if v.data.home_station(key) {
        let role = c.active.profile(v.data);
        if c.job.is_none() && !stock.issued(c.active) && v.data.uses_stations(c.active) {
            v.note(
                p,
                format!(
                    "{} + {} + {} {}   •   To personal locker",
                    role.kit,
                    role.utility,
                    Inventory::STARTER_SUPPLIES,
                    role.supply
                ),
            );
            option(v, p, "Claim personal set", Action::Claim);
        }
        if let Some(supply) = v.data.item(&role.supply) {
            v.accent(p, format!("{}   •   1 credit each", role.supply));
            let n = quantity(v, p, supply.stack_limit());
            v.note(p, format!("Personal funds   •   {} credits", c.credits));
            if c.credits < u32::from(n) {
                v.accent(p, format!("Short by {} credits", u32::from(n) - c.credits));
            } else {
                option(v, p, format!("Buy for {n} credits"), Action::Buy(n));
            }
        }
    }
}
