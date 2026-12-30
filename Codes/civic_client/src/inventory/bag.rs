//! Whole moves within a grid submit immediately. Portions and transfers use a preview.
use super::{
    BagView as View, StorageAccess, placement,
    selection::{Choice, available},
    slots,
};
use bevy::prelude::*;
use civic_game::{BagAction as Action, Inventory, Item, Kind, Location, Owner};
use civic_ui::{GameplayIcon as Icon, career::grid};

pub(crate) fn locker(storage: &StorageAccess, data: &civic_game::GameData) -> bool {
    storage
        .key()
        .and_then(|key| data.locker_site(key))
        .is_some()
}

pub(crate) fn load(v: &crate::panels::View, stock: &Inventory, place: Location) -> String {
    let s = stock.space(v.data, place);
    format!("{place:?}  {} / {}", s.used + s.reserved, s.limit)
}

pub(super) fn option(
    v: &View,
    p: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: Action,
) {
    if available(v.state, v.storage, v.data, action) {
        v.button(p, label, Choice::Preview(action), false);
    }
}

pub(super) fn quantity(v: &View, p: &mut ChildSpawnerCommands, max: u8) -> u8 {
    let n = v.bag.amount.clamp(1, max);
    if max > 1 {
        p.spawn(civic_ui::career::row()).with_children(|r| {
            v.body(r, "Quantity");
            v.quantity_picker(r, n, max, Choice::Amount);
        });
    }
    n
}

pub(crate) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let stock = &v.career.inventory;
    let menu = v.bag;
    let selected = menu
        .item
        .and_then(|id| stock.get(id))
        .filter(|i| i.location != Location::Locker || locker(v.storage, v.data))
        .or_else(|| {
            stock
                .items()
                .filter(|i| i.location == Location::Bag)
                .min_by_key(|i| i.slot_index)
        })
        .or_else(|| stock.slot(Location::Primary))
        .or_else(|| stock.slot(Location::Utility));
    let id = selected.map(|i| i.id);
    let paired = v.storage.is_open();
    v.panel(parent, if paired { 50. } else { 58. }, |p| {
        slots::equipment(v, p, id);
        p.spawn(civic_ui::career::row()).with_children(|r| {
            if let Some(moving) = menu.moving
                && let Some(item) = stock.get(moving.id)
            {
                let name = item.kind.name(v.data);
                let title = moving
                    .quantity
                    .map_or_else(|| name.to_owned(), |n| format!("{name} ×{n}"));
                v.item_heading(r, slots::icon(v.data, item), title);
                v.link(r, "Cancel move", Choice::StopMoving);
            } else {
                v.accent(r, load(v, stock, Location::Bag));
                if stock
                    .items()
                    .any(|i| i.location == Location::Bag && i.slot_index != Some(0))
                {
                    v.sized_button(r, "Sort", Choice::Preview(Action::Sort), false, px(74));
                }
            }
        });
        slots::storage(v, p, Location::Bag, id, 0);
    });
    v.panel(parent, if paired { 50. } else { 42. }, |p| {
        if locker(v.storage, v.data) {
            v.heading(p, Icon::Inventory, "Personal locker");
            v.accent(p, load(v, stock, Location::Locker));
            p.spawn(civic_ui::career::row()).with_children(|r| {
                v.body(r, "Shelf");
                for index in 0..slots::SHELVES {
                    r.spawn((
                        civic_ui::pagination_item(
                            v.assets,
                            (index + 1).to_string(),
                            index,
                            index == menu.shelf,
                        ),
                        bevy::input_focus::tab_navigation::TabIndex(0),
                        Choice::Shelf(index),
                    ));
                }
            });
            slots::storage(v, p, Location::Locker, id, menu.shelf);
        } else if let Some(key) = v.storage.key() {
            super::station::show(v, p, key);
        } else {
            inspector(v, p, selected);
        }
    });
}

// Keep both inventories in place while the player reviews a transfer.
pub(crate) fn dialog(v: &View, commands: &mut Commands) -> Option<Entity> {
    let menu = v.bag;
    if !v.storage.is_open() || (!menu.inspect && menu.preview.is_none()) {
        return None;
    }
    Some(crate::panels::modal(v, commands, |p| {
        inspector(v, p, menu.item.and_then(|id| v.career.inventory.get(id)));
        if menu.preview.is_none() {
            v.link(p, "Done", Choice::Done);
        }
    }))
}

fn inspector(v: &View, p: &mut ChildSpawnerCommands, selected: Option<&Item>) {
    let stock = &v.career.inventory;
    let menu = v.bag;
    if let Some((action, revision)) = menu.preview {
        if revision != stock.revision() || !available(v.state, v.storage, v.data, action) {
            v.note(p, civic_game::BagError::Stale.message());
            v.link(p, "Cancel", Choice::Cancel);
        } else {
            preview(v, p, action);
        }
    } else if let Some(item) = selected {
        details(v, p, item);
        if item.location == Location::Tray {
            option(v, p, "Collect from tray", Action::CollectTray);
        }
    } else {
        v.heading(p, Icon::Tools, "Equipment");
        let role = v.career.active.profile(v.data);
        v.accent(p, role.name.to_uppercase());
        v.body(p, &role.kit);
        if let Some(tool) = role.effect {
            v.heading(p, Icon::Effect, "Active preparation");
            v.accent(p, &role.utility);
            v.body(p, tool.description());
        }
    }
}

pub(super) fn recipe(d: &civic_game::ItemDefinition) -> String {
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
    v.item_heading(p, slots::icon(v.data, item), item.kind.name(v.data));
    let kind = match item.kind {
        Kind::Primary(_) => "Primary tool",
        Kind::Utility(_) => "Utility",
        Kind::Goods(_) if item.quantity > 1 => "Stack",
        Kind::Goods(_) => item.condition(v.data),
    };
    v.note(
        p,
        format!("{owner}   /   {kind}   /   #{id}").to_uppercase(),
    );
    let status = match item.location {
        Location::Utility | Location::Primary => "Equipped",
        Location::Locker => "In locker",
        _ if stock.held().is_some_and(|x| x.id == id) => "Held",
        _ if item.reserved > 0 => "Reserved",
        _ if item.pinned => "Pinned",
        _ => "In bag",
    };
    v.accent(
        p,
        format!(
            "{status}   •   {} / {}",
            item.quantity,
            item.stack_limit(v.data)
        ),
    );
    if item.slot_index.is_some() && item.reserved == 0 {
        if v.bag.moving.is_some() {
            return;
        }
        v.link(p, "Move", Choice::Move(id));
    }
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
            v.heading(p, Icon::Effect, "Active preparation");
            v.body(p, effect);
            v.note(p, format!("{} equipment", role.profile(v.data).name));
            if v.career.job.is_none() && item.owner == Owner::Personal {
                if matches!(item.location, Location::Primary | Location::Utility) {
                    option(v, p, "Stow in bag", Action::Stow(id));
                } else if role == v.career.active {
                    option(v, p, "Equip", Action::Equip(id));
                }
            }
        }
        Kind::Goods(_) => {
            if item.kind.size(v.data).two_handed() {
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
                        v.button(r, "Split", Choice::Split(id, n), false);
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
        if n < item.quantity && item.can_split(v.data) {
            v.button(p, "Split", Choice::Split(id, n), false);
        }
        option(v, p, "Withdraw to bag", Action::Withdraw(id, n));
    }
}

fn preview(v: &View, p: &mut ChildSpawnerCommands, action: Action) {
    use Action::*;
    let label = match action {
        Place { .. } => return placement::preview(v, p, action),
        Claim => "Issue personal set to locker".into(),
        Buy(n) => format!("Buy {n} units for {n} credits"),
        Deposit(id, n) => format!(
            "{} ×{n}   •   Bag → Locker",
            v.career.inventory.get(id).unwrap().kind.name(v.data)
        ),
        Withdraw(id, n) => format!(
            "{} ×{n}   •   Locker → Bag",
            v.career.inventory.get(id).unwrap().kind.name(v.data)
        ),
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
            civic_game::Access::Locker => v.note(p, "Personal locker"),
            civic_game::Access::Home => v.note(p, "Home workstation"),
            civic_game::Access::Site(key) => v.note(
                p,
                format!("Requires {}", v.data.name(key).unwrap_or("workstation")),
            ),
            _ => {}
        }
    }
    match v.career.preview_bag(v.data, action) {
        Ok((stock, credits)) => {
            if let Buy(n) = action {
                v.note(
                    p,
                    format!(
                        "Personal funds   •   {} − {n} credits   /   To bag",
                        v.career.credits
                    ),
                );
            }
            v.body(p, load(v, &stock, Location::Bag));
            if locker(v.storage, v.data) || action == Claim {
                v.body(p, load(v, &stock, Location::Locker));
            }
            if credits != v.career.credits {
                v.body(p, format!("{credits} credits left"));
            }
            v.button(p, "Confirm", Choice::Confirm, true);
        }
        Err(e) => v.body(p, e.message()),
    }
    v.link(p, "Cancel", Choice::Cancel);
}
