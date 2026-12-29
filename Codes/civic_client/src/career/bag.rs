//! Inventory browsing is local. Only a confirmed operation requests a server change.
use super::{
    desk::{Control, Desk},
    slots,
    view::View,
};
use crate::session::Session;
use bevy::prelude::*;
use civic_game::{
    BagAction as Action, CareerAction, Inventory, Item, ItemId, Kind, Location, Owner,
};
use civic_ui::{GameplayIcon as Icon, career::grid};

#[derive(Default)]
pub(super) struct Selection {
    inspect: bool,
    shelf: usize,
    item: Option<ItemId>,
    amount: u8,
    pub preview: Option<(Action, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Done,
    Shelf(usize),
    Item(ItemId),
    Amount(u8),
    Preview(Action),
    Cancel,
    Confirm,
}

pub(super) fn locker(desk: &Desk, data: &civic_game::GameData) -> bool {
    desk.storage
        .as_deref()
        .and_then(|key| data.locker_site(key))
        .is_some()
}

impl Selection {
    pub fn dismiss(&mut self) -> bool {
        self.preview.take().is_some() || std::mem::take(&mut self.inspect)
    }
}

pub(super) fn available(desk: &Desk, data: &civic_game::GameData, action: Action) -> bool {
    action
        .access(&desk.career, data)
        .is_ok_and(|access| access.allows(data, desk.storage.as_deref()))
}

pub(super) fn select(
    desk: &mut Desk,
    session: &mut Session,
    data: &civic_game::GameData,
    choice: Choice,
) {
    match choice {
        Choice::Item(id)
            if desk
                .career
                .inventory
                .get(id)
                .is_none_or(|i| match i.location {
                    Location::Bag | Location::Primary | Location::Utility => false,
                    Location::Locker => !locker(desk, data),
                    Location::Tray => !available(desk, data, Action::CollectTray),
                    _ => true,
                }) =>
        {
            return;
        }
        Choice::Shelf(index) if !locker(desk, data) || index >= slots::SHELVES => return,
        Choice::Preview(action) if !available(desk, data, action) => return,
        _ => {}
    }
    let menu = &mut desk.bag;
    let pending = menu.preview.take();
    match choice {
        Choice::Done => menu.inspect = false,
        Choice::Shelf(shelf) => *menu = Selection { shelf, ..default() },
        Choice::Item(id) => {
            menu.item = Some(id);
            menu.inspect = desk.storage.is_some();
            menu.amount = 1;
        }
        Choice::Amount(n) => menu.amount = n,
        Choice::Preview(action) => menu.preview = Some((action, desk.career.inventory.revision())),
        Choice::Cancel => {}
        Choice::Confirm => {
            if let Some((action, revision)) = pending {
                menu.amount = 1;
                menu.inspect = false;
                if available(desk, data, action)
                    && revision == desk.career.inventory.revision()
                    && desk.career.preview_bag(data, action).is_ok()
                {
                    desk.submit(session, CareerAction::Bag { revision, action });
                } else {
                    desk.error = Some(civic_game::BagError::Stale.message());
                }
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

pub(super) fn option(
    v: &View,
    p: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: Action,
) {
    if available(v.desk, v.data, action) {
        v.button(p, label, Control::Inventory(Choice::Preview(action)), false);
    }
}

pub(super) fn quantity(v: &View, p: &mut ChildSpawnerCommands, max: u8) -> u8 {
    let n = v.desk.bag.amount.clamp(1, max);
    if max > 1 {
        p.spawn(civic_ui::career::row()).with_children(|r| {
            v.body(r, "Quantity");
            v.quantity_picker(r, n, max, |value| Control::Inventory(Choice::Amount(value)));
        });
    }
    n
}

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let stock = &v.career.inventory;
    let menu = &v.desk.bag;
    let mut items: Vec<_> = stock
        .items()
        .filter(|i| {
            matches!(
                i.location,
                Location::Bag | Location::Primary | Location::Utility
            )
        })
        .collect();
    items.sort_by_key(|i| (!i.pinned, i.location != Location::Bag));
    let selected = menu
        .item
        .and_then(|id| stock.get(id))
        .or_else(|| items.first().copied());
    let id = selected.map(|i| i.id);
    let paired = v.desk.storage.is_some();
    v.panel(parent, if paired { 50. } else { 58. }, |p| {
        slots::equipment(v, p, id);
        p.spawn(civic_ui::career::row()).with_children(|r| {
            v.accent(r, load(v, stock, Location::Bag));
            if items.iter().filter(|i| i.location == Location::Bag).count() > 1 {
                v.sized_button(
                    r,
                    "Sort",
                    Control::Inventory(Choice::Preview(Action::Sort)),
                    false,
                    px(74),
                );
            }
        });
        slots::storage(v, p, Location::Bag, &items, id, 0);
    });
    v.panel(parent, if paired { 50. } else { 42. }, |p| {
        if locker(v.desk, v.data) {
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
                        Control::Inventory(Choice::Shelf(index)),
                    ));
                }
            });
            let stored = stock
                .items()
                .filter(|i| i.location == Location::Locker)
                .collect::<Vec<_>>();
            slots::storage(v, p, Location::Locker, &stored, id, menu.shelf);
        } else if let Some(key) = v.desk.storage.as_deref() {
            super::station::show(v, p, key);
        } else {
            inspector(v, p, selected);
        }
    });
}

// Keep both inventories in place while the player reviews a transfer.
pub(super) fn dialog(v: &View, commands: &mut Commands) -> Option<Entity> {
    let menu = &v.desk.bag;
    if v.desk.storage.is_none() || (!menu.inspect && menu.preview.is_none()) {
        return None;
    }
    Some(super::review::modal(v, commands, |p| {
        inspector(v, p, menu.item.and_then(|id| v.career.inventory.get(id)));
        if menu.preview.is_none() {
            v.link(p, "Done", Control::Inventory(Choice::Done));
        }
    }))
}

fn inspector(v: &View, p: &mut ChildSpawnerCommands, selected: Option<&Item>) {
    let stock = &v.career.inventory;
    let menu = &v.desk.bag;
    if let Some((action, revision)) = menu.preview {
        if revision != stock.revision() || !available(v.desk, v.data, action) {
            v.note(p, civic_game::BagError::Stale.message());
            v.link(p, "Cancel", Control::Inventory(Choice::Cancel));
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
    let spaces = item.spaces(v.data);
    let unit = if spaces == 1 { "space" } else { "spaces" };
    let status = match item.location {
        Location::Utility | Location::Primary => "Equipped",
        Location::Locker => "In locker",
        _ if stock.held().is_some_and(|x| x.id == id) => "Held",
        _ if item.reserved > 0 => "Reserved",
        _ if item.pinned => "Pinned",
        _ => "In bag",
    };
    v.accent(p, format!("{status}   •   {spaces} {unit} when stored"));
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
        v.note(p, "1 reserved at the workstation");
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
            v.accent(p, "After confirmation");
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
            if locker(v.desk, v.data) || action == Claim {
                v.body(p, load(v, &stock, Location::Locker));
            }
            if credits != v.career.credits {
                v.body(p, format!("{credits} credits left"));
            }
            v.button(p, "Confirm", Control::Inventory(Choice::Confirm), true);
        }
        Err(e) => v.body(p, e.message()),
    }
    v.link(p, "Cancel", Control::Inventory(Choice::Cancel));
}
