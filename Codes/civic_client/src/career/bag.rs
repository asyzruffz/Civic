//! Inventory browsing is local. Only a confirmed operation requests a server change.
use super::{
    desk::{Control, Desk},
    view::View,
};
use crate::session::Session;
use bevy::prelude::*;
use civic_game::{
    BagAction as Action, CareerAction, Inventory, Item, ItemId, Kind, Location, Owner,
};
use civic_ui::{GameplayIcon as Icon, career::grid};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Bag,
    Locker,
    Station,
}

#[derive(Default)]
pub(super) struct Selection {
    tab: Tab,
    item: Option<ItemId>,
    amount: u8,
    pub preview: Option<(Action, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Tab(Tab),
    Item(ItemId),
    Amount(u8),
    Preview(Action),
    Cancel,
    Confirm,
}

fn locker(desk: &Desk, data: &civic_game::GameData) -> bool {
    desk.stations.iter().any(|key| data.home_station(key))
}

fn available(desk: &Desk, data: &civic_game::GameData, action: Action) -> bool {
    match action.access(&desk.career, data) {
        Ok(civic_game::Access::Anywhere) => true,
        Ok(civic_game::Access::Locker) => locker(desk, data),
        Ok(civic_game::Access::Site(key)) => desk.stations.iter().any(|s| s == key),
        Err(_) => false,
    }
}

pub(super) fn select(
    desk: &mut Desk,
    session: &mut Session,
    data: &civic_game::GameData,
    choice: Choice,
) {
    match choice {
        Choice::Tab(Tab::Locker | Tab::Station) if !locker(desk, data) => return,
        Choice::Preview(action) if !available(desk, data, action) => return,
        _ => {}
    }
    let menu = &mut desk.bag;
    let pending = menu.preview.take();
    match choice {
        Choice::Tab(tab) => *menu = Selection { tab, ..default() },
        Choice::Item(id) => {
            menu.item = Some(id);
            menu.amount = 1;
        }
        Choice::Amount(n) => menu.amount = n,
        Choice::Preview(action) => menu.preview = Some((action, desk.career.inventory.revision())),
        Choice::Cancel => {}
        Choice::Confirm => {
            if let Some((action, revision)) = pending {
                menu.amount = 1;
                desk.submit(session, CareerAction::Bag { revision, action });
            }
        }
    }
}

fn load(v: &View, stock: &Inventory, place: Location) -> String {
    let s = stock.space(v.data, place);
    format!(
        "{:?}  {} / {}    •    {} reserved    •    {} free",
        place,
        s.used,
        s.limit,
        s.reserved,
        s.free()
    )
}

fn option(v: &View, p: &mut ChildSpawnerCommands, label: impl Into<String>, action: Action) {
    if available(v.desk, v.data, action) {
        v.button(p, label, Control::Inventory(Choice::Preview(action)), false);
    }
}

fn quantity(v: &View, p: &mut ChildSpawnerCommands, max: u8) -> u8 {
    let n = v.desk.bag.amount.clamp(1, max);
    if max > 1 {
        v.accent(p, format!("Quantity   {n} / {max}"));
        p.spawn(grid(3)).with_children(|r| {
            for (label, value) in [
                ("- 1", n.saturating_sub(1).max(1)),
                ("+ 1", (n + 1).min(max)),
                ("All", max),
            ] {
                v.button(r, label, Control::Inventory(Choice::Amount(value)), false);
            }
        });
    }
    n
}

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let stock = &v.career.inventory;
    let menu = &v.desk.bag;
    let mut items: Vec<_> = stock
        .items()
        .filter(|i| match menu.tab {
            Tab::Bag => matches!(
                i.location,
                Location::Bag | Location::Primary | Location::Utility
            ),
            Tab::Locker => i.location == Location::Locker,
            Tab::Station => false,
        })
        .collect();
    items.sort_by_key(|i| (!i.pinned, i.location == Location::Bag));
    let selected = items
        .iter()
        .copied()
        .find(|i| Some(i.id) == menu.item)
        .or_else(|| items.first().copied());
    v.panel(parent, 48., |p| {
        v.heading(p, Icon::Inventory, load(v, stock, Location::Bag));
        let space = stock.space(v.data, Location::Bag);
        p.spawn(civic_ui::progress(
            v.assets,
            1. - space.free() as f32 / Inventory::BAG as f32,
        ));
        if locker(v.desk, v.data) {
            v.note(p, load(v, stock, Location::Locker));
            p.spawn(grid(3)).with_children(|r| {
                for (tab, title) in [
                    (Tab::Bag, "Bag"),
                    (Tab::Locker, "Locker"),
                    (Tab::Station, "Station"),
                ] {
                    v.button(
                        r,
                        title,
                        Control::Inventory(Choice::Tab(tab)),
                        menu.tab == tab,
                    );
                }
            });
        }
        list(v, p, &items, selected);
    });
    v.panel(parent, 52., |p| inspector(v, p, selected));
}

fn list(v: &View, p: &mut ChildSpawnerCommands, items: &[&Item], selected: Option<&Item>) {
    let stock = &v.career.inventory;
    let menu = &v.desk.bag;
    if menu.tab == Tab::Station {
        let role = v.career.active.profile(v.data);
        let Some(station) = v
            .desk
            .stations
            .iter()
            .find(|s| v.data.home_station(s))
            .and_then(|key| v.data.name(key))
        else {
            v.note(
                p,
                "Choose a profession with a home station to access supplies.",
            );
            return;
        };
        v.accent(p, format!("{}   /   {station}", role.name));
        v.body(
            p,
            "Locker transfers, supplies and recycling are available here.",
        );
        if !stock.issued(v.career.active) && v.data.uses_stations(v.career.active) {
            v.note(
                p,
                format!(
                    "Free personal set   •   {} + {} + 10 {} to locker",
                    role.kit, role.utility, role.supply
                ),
            );
            option(v, p, "Claim personal set", Action::Claim);
        }
        if !role.supply.is_empty() {
            v.note(p, format!("{}   •   1 credit each", role.supply));
            let n = quantity(v, p, Inventory::STACK);
            option(v, p, format!("Buy {n} for bag"), Action::Buy(n));
        }
        for (index, d) in v
            .data
            .rules
            .items
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.contents.is_empty() && v.desk.stations.contains(&d.station))
        {
            v.note(
                p,
                format!("{}   •   {}", v.data.name(&d.station).unwrap(), recipe(d)),
            );
            option(v, p, format!("Pack {}", d.name), Action::Pack(index as u16));
        }
    } else {
        for item in items {
            let marker = if item.pinned { "* " } else { "" };
            let suffix = match item.location {
                Location::Primary => "Primary".into(),
                Location::Utility => "Utility".into(),
                _ if Some(item.id) == stock.held().map(|i| i.id) => "Held".into(),
                _ if item.reserved > 0 => "Reserved".into(),
                _ => format!("{} sp", item.spaces(v.data)),
            };
            v.button(
                p,
                format!(
                    "{marker}{}   ×{}   /   {suffix}",
                    item.kind.name(v.data),
                    item.quantity
                ),
                Control::Inventory(Choice::Item(item.id)),
                selected.is_some_and(|s| s.id == item.id),
            );
        }
        if items.is_empty() {
            v.body(
                p,
                "Empty. Visit a home station to claim your personal set from the Station tab.",
            );
        }
        if menu.tab == Tab::Bag && items.len() > 1 {
            option(v, p, "Sort by type", Action::Sort);
        }
    }
}

fn inspector(v: &View, p: &mut ChildSpawnerCommands, selected: Option<&Item>) {
    let stock = &v.career.inventory;
    let menu = &v.desk.bag;
    if let Some((action, revision)) = menu.preview {
        if revision != stock.revision() {
            v.note(p, civic_game::BagError::Stale.message());
            v.button(p, "Back", Control::Inventory(Choice::Cancel), false);
            return;
        }
        preview(v, p, action);
        return;
    }
    if let Some(item) = selected {
        details(v, p, item);
    } else {
        v.heading(p, Icon::Tools, "Equipment");
        for (slot, title) in [
            (Location::Primary, "Primary"),
            (Location::Utility, "Utility"),
        ] {
            v.body(
                p,
                format!(
                    "{title}   /   {}",
                    stock.slot(slot).map_or("Empty", |i| i.kind.name(v.data))
                ),
            );
        }
        v.note(p, "Basic work includes a loan tool. Use the equipped utility at its matching work step. Stow bulky items before operating equipment.");
    }
    if let Some(job) = &v.career.job
        && v.desk.stations.iter().any(|key| {
            Some(key.as_str()) == v.career.work_target(v.data)
                || (job.field.dispatch && key == &job.route(v.data)[0])
        })
    {
        v.accent(
            p,
            format!(
                "Work   /   {}",
                v.data.name(v.career.work_target(v.data).unwrap()).unwrap()
            ),
        );
        if let Some(item) = stock.slot(Location::Tray) {
            option(
                v,
                p,
                format!("Collect {}", item.kind.name(v.data)),
                Action::CollectTray,
            );
        } else if let Some(site) = job.station(v.data).filter(|s| s.task.manual()) {
            v.note(
                p,
                format!(
                    "Site stock included. Offer one {} from the bag for an extra correction.",
                    job.role.profile(v.data).supply
                ),
            );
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
        }
        if job.field.dispatch {
            let waiting = v.career.waiting(job.role);
            v.body(
                p,
                format!(
                    "{} in custody   •   {waiting} waiting at the rack",
                    v.career.dispatch_load().count()
                ),
            );
            if waiting > 0 && menu.tab == Tab::Bag && available(v.desk, v.data, Action::Load(1)) {
                let n = quantity(v, p, waiting.min(6) as u8);
                option(v, p, format!("Collect {n} more at rack"), Action::Load(n));
            }
        }
    }
}

fn recipe(d: &civic_game::ItemDefinition) -> String {
    d.contents
        .iter()
        .map(|(key, n)| format!("{n} {key}"))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn details(v: &View, p: &mut ChildSpawnerCommands, item: &Item) {
    let id = item.id;
    let stock = &v.career.inventory;
    let owner = match item.owner {
        Owner::Personal => "Personal",
        Owner::Private => "Private case",
        Owner::Loan => "Site loan",
        Owner::Entrusted(_) => "Entrusted",
    };
    v.heading(
        p,
        Icon::Inventory,
        format!("{}   #{}", item.kind.name(v.data), id),
    );
    v.accent(
        p,
        format!(
            "{owner}   •   {}   •   {} spaces stowed",
            item.condition(v.data),
            item.spaces(v.data)
        ),
    );
    if let Owner::Entrusted(role) = item.owner
        && let Some((sender, _)) = &role.profile(v.data).dispatch
    {
        v.note(
            p,
            format!(
                "From {}   •   {} delivery",
                sender.profile(v.data).name,
                role.profile(v.data).name
            ),
        );
    }
    if !item.source.is_empty() {
        v.note(
            p,
            format!(
                "Source and return   /   {}",
                v.data.name(&item.source).unwrap_or(&item.source)
            ),
        );
        if let Some(name) = v.data.name(&item.destination) {
            v.body(p, format!("Deliver to {name} before the work clock ends."));
        }
    }
    match item.kind {
        Kind::Primary(role) | Kind::Utility(role) => {
            let effect = if matches!(item.kind, Kind::Primary(_)) {
                "Enables basic work"
            } else {
                role.profile(v.data)
                    .effect
                    .map_or("Optional equipment", |tool| tool.description())
            };
            v.body(p, format!("{}   •   {effect}", role.profile(v.data).name));
            if v.career.job.is_none() && item.owner == Owner::Personal {
                if matches!(item.location, Location::Primary | Location::Utility) {
                    option(v, p, "Stow in bag", Action::Stow(id));
                } else if role == v.career.active {
                    option(v, p, "Equip", Action::Equip(id));
                }
            }
        }
        Kind::Goods(_) => {
            if item.spaces(v.data) >= 4 {
                v.note(p, "Uses both hands while raised.");
            }
            if let Some(d) = item
                .kind
                .definition(v.data)
                .filter(|d| !d.contents.is_empty())
            {
                v.note(
                    p,
                    format!("{}   •   {}", v.data.name(&d.station).unwrap(), recipe(d)),
                );
                if item.location == Location::Bag {
                    option(v, p, "Unpack at station", Action::Unpack(id));
                }
            }
        }
    }
    if item.reserved > 0 {
        v.note(
            p,
            "One unit reserved at the workstation. Finish the step to spend it.",
        );
        option(v, p, "Retrieve from surface", Action::Retrieve(id));
        return;
    }
    let n = quantity(v, p, item.quantity);
    if item.location == Location::Bag {
        p.spawn(grid(2)).with_children(|r| {
            if matches!(item.kind, Kind::Goods(_)) {
                option(
                    v,
                    r,
                    if stock.held().is_some_and(|i| i.id == id) {
                        "Free hands"
                    } else {
                        "Draw"
                    },
                    Action::Draw(id),
                );
            }
            option(
                v,
                r,
                if item.pinned { "Unpin" } else { "Pin" },
                Action::Pin(id),
            );
            if item.owner == Owner::Personal {
                option(v, r, "Store", Action::Deposit(id, n));
                if item.kind.definition(v.data).is_some_and(|d| d.loose) {
                    if n < item.quantity {
                        option(v, r, "Split", Action::Split(id, n));
                    }
                    option(v, r, "Merge", Action::Merge(id));
                    if v.career.job.as_ref().is_some_and(|j| {
                        item.kind == Kind::Goods(j.role.profile(v.data).supply.clone())
                            && j.station(v.data).is_some_and(|s| s.task.manual())
                    }) {
                        option(v, r, "Offer one", Action::Offer(id));
                    }
                }
                if matches!(item.kind, Kind::Goods(_)) {
                    option(v, r, "Recycle", Action::Recycle(id, n));
                }
            }
        });
    } else if item.location == Location::Locker {
        option(v, p, "Withdraw to bag", Action::Withdraw(id, n));
    }
}

fn preview(v: &View, p: &mut ChildSpawnerCommands, action: Action) {
    use Action::*;
    let label = match action {
        Claim => "Issue personal set to locker".into(),
        Buy(n) => format!("Buy {n} units for {n} credits"),
        Deposit(_, n) => format!("Bag → Locker   ×{n}"),
        Withdraw(_, n) => format!("Locker → Bag   ×{n}"),
        Equip(_) => "Equip tool".into(),
        Stow(_) => "Return tool to bag".into(),
        Draw(_) => "Change held item".into(),
        Pin(_) => "Change pin".into(),
        Sort => "Sort bag".into(),
        Split(_, n) => format!("Split off {n}"),
        Merge(_) => "Combine matching stacks".into(),
        Recycle(_, n) => format!("Permanently recycle {n}"),
        Offer(_) => "Reserve one unit for this step".into(),
        Retrieve(_) => "Return supply to bag".into(),
        Pack(index) => format!("Pack {}", v.data.rules.items[index as usize].name),
        Unpack(_) => "Open package and recover supplies".into(),
        Load(n) => format!("Rack → Bag   ×{n}"),
        CollectTray => "Tray → Bag".into(),
        OutputTray => if v.career.inventory.using_tray() {
            "Produce into bag"
        } else {
            "Reserve output tray"
        }
        .into(),
    };
    v.heading(p, Icon::Inventory, label);
    if let Ok(access) = action.access(v.career, v.data) {
        match access {
            civic_game::Access::Locker => v.note(p, "Requires a staffed home station."),
            civic_game::Access::Site(key) => v.note(
                p,
                format!("Requires {}", v.data.name(key).unwrap_or("workstation")),
            ),
            _ => {}
        }
    }
    match v.career.preview_bag(v.data, action) {
        Ok((stock, credits)) => {
            v.accent(p, "After confirmation");
            v.body(p, load(v, &stock, Location::Bag));
            if locker(v.desk, v.data) {
                v.body(p, load(v, &stock, Location::Locker));
            }
            if credits != v.career.credits {
                v.body(p, format!("{credits} credits left"));
            }
            v.button(p, "Confirm", Control::Inventory(Choice::Confirm), true);
        }
        Err(e) => v.body(p, e.message()),
    }
    v.button(p, "Back", Control::Inventory(Choice::Cancel), false);
}
