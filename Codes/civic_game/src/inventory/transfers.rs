//! The server resolves access to a particular site before calling these rules.
use super::{Inventory, ItemId, Kind, Location, Owner};
use crate::{Career, GameData};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BagError {
    Missing,
    Quantity,
    Committed,
    Incompatible,
    Busy,
    Stale,
    Hands,
    Supplies,
    Funds,
    Full(Location, u16),
}

impl BagError {
    pub fn message(self) -> String {
        match self {
            Self::Missing => "This item is no longer here.".into(),
            Self::Quantity => "Choose a valid quantity.".into(),
            Self::Committed => "Reserved goods must stay with their assignment.".into(),
            Self::Incompatible => "This item cannot be used here or by this profession.".into(),
            Self::Busy => "Change equipment between activities.".into(),
            Self::Stale => "Stock changed. Check the current load.".into(),
            Self::Hands => "Free your hands first. Stow the held item in your bag.".into(),
            Self::Supplies => "The required supplies are missing from your bag.".into(),
            Self::Funds => "Not enough credits.".into(),
            Self::Full(place, n) => format!(
                "{} needs {n} more space{}. Store another item first.",
                if place == Location::Locker {
                    "Locker"
                } else {
                    "Bag"
                },
                if n == 1 { "" } else { "s" }
            ),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BagAction {
    Claim,
    Buy(u8),
    Deposit(ItemId, u8),
    Withdraw(ItemId, u8),
    Equip(ItemId),
    Stow(ItemId),
    Draw(ItemId),
    Pin(ItemId),
    Sort,
    Split(ItemId, u8),
    Merge(ItemId),
    Recycle(ItemId, u8),
    Offer(ItemId),
    Retrieve(ItemId),
    Pack(u16),
    Unpack(ItemId),
    Load(u8),
    CollectTray,
    OutputTray,
    Place {
        id: ItemId,
        location: Location,
        index: u16,
        /// An exact portion. None requests a whole move, swap or maximum merge.
        quantity: Option<u8>,
    },
}

pub enum Access<'a> {
    Anywhere,
    Home,
    Locker,
    Site(&'a str),
}

impl Access<'_> {
    pub fn allows(&self, data: &GameData, key: Option<&str>) -> bool {
        match self {
            Self::Anywhere => true,
            Self::Home => key.is_some_and(|s| data.home_station(s)),
            Self::Locker => key.and_then(|s| data.locker_site(s)).is_some(),
            Self::Site(site) => key == Some(*site),
        }
    }
}

impl BagAction {
    pub fn access<'a>(self, c: &'a Career, data: &'a GameData) -> Result<Access<'a>, BagError> {
        use BagAction::*;
        let inv = &c.inventory;
        let job = || c.job.as_ref().ok_or(BagError::Incompatible);
        let package = |i: usize| data.rules.items.get(i).ok_or(BagError::Missing);
        Ok(match self {
            Claim | Buy(_) | Recycle(..) => Access::Home,
            Deposit(..) | Withdraw(..) => Access::Locker,
            Place { id, location, .. } => {
                let source = inv.get(id).ok_or(BagError::Missing)?;
                match (source.location, location) {
                    (Location::Tray, Location::Bag) => Access::Site(&source.source),
                    (Location::Locker, _) | (_, Location::Locker) => Access::Locker,
                    _ => Access::Anywhere,
                }
            }
            Equip(id) if inv.get(id).is_some_and(|i| i.location == Location::Locker) => {
                Access::Locker
            }
            OutputTray | Offer(_) | Retrieve(_) => Access::Site(job()?.destination(data)),
            Pack(i) => Access::Site(&package(i as usize)?.station),
            Unpack(id) => Access::Site(
                &inv.get(id)
                    .and_then(|i| i.kind.definition(data))
                    .ok_or(BagError::Missing)?
                    .station,
            ),
            Load(_) => Access::Site(&job()?.route(data)[0]),
            CollectTray => Access::Site(&inv.slot(Location::Tray).ok_or(BagError::Missing)?.source),
            _ => Access::Anywhere,
        })
    }
}

impl Career {
    /// Some steps use a partner's work surface while their assignment is active.
    pub fn can_open_surface(&self, data: &GameData, key: &str) -> bool {
        data.locker_site(key).is_some()
            || data.workstation(key)
            || (self.work_target(data) == Some(key)
                && data.site(key).is_some_and(|s| s.task.manual()))
    }

    /// Compute the exact post-transfer state for a preview or a server commit.
    pub fn preview_bag(
        &self,
        data: &GameData,
        action: BagAction,
    ) -> Result<(Inventory, u32), BagError> {
        use BagAction::*;
        use BagError::*;
        use Location::*;
        let mut inv = self.inventory.clone();
        let role = self.active;
        let profile = role.profile(data);
        let mut credits = self.credits;
        let item = |id| self.inventory.get(id).ok_or(Missing);
        // Returning gear or a tray output uses the original access and custody checks.
        let mut arrival = None;
        let action = if let Place {
            id,
            location,
            index,
            quantity,
        } = action
            && !matches!(item(id)?.location, Bag | Locker)
        {
            if quantity.is_some()
                || location != Bag
                || index >= Inventory::BAG
                || inv.at(Bag, index).is_some()
            {
                return Err(Incompatible);
            }
            arrival = Some((id, index));
            match item(id)?.location {
                Primary | Utility => Stow(id),
                Tray if self.job.as_ref().and_then(|j| j.field.cargo) == Some(id) => CollectTray,
                _ => return Err(Incompatible),
            }
        } else {
            action
        };
        if self.job.is_some() && matches!(action, Claim | Equip(_) | Stow(_) | Pack(_) | Unpack(_))
        {
            return Err(Busy);
        }
        match action {
            Claim => {
                if !data.uses_stations(role) || !inv.issued.insert(role) {
                    return Err(Incompatible);
                }
                inv.create(Kind::Primary(role), Locker, Owner::Personal);
                inv.create(Kind::Utility(role), Locker, Owner::Personal);
                inv.add_supply(data, &profile.supply, Inventory::STARTER_SUPPLIES, Locker)?;
            }
            Buy(n) => {
                if n == 0
                    || data
                        .item(&profile.supply)
                        .is_none_or(|d| n > d.stack_limit())
                {
                    return Err(Quantity);
                }
                credits = credits.checked_sub(u32::from(n)).ok_or(Funds)?;
                inv.add_supply(data, &profile.supply, n, Bag)?;
            }
            Deposit(id, n) | Withdraw(id, n) => {
                let (from, to) = if matches!(action, Deposit(..)) {
                    (Bag, Locker)
                } else {
                    (Locker, Bag)
                };
                if item(id)?.location != from {
                    return Err(Incompatible);
                }
                let mut part = inv.take(id, n)?;
                part.relocate(to);
                part.pinned = false;
                inv.put(data, part)?;
            }
            Equip(id) => {
                let source = item(id)?;
                if source.owner != Owner::Personal || !matches!(source.location, Bag | Locker) {
                    return Err(Incompatible);
                }
                let slot = match source.kind {
                    Kind::Primary(r) if r == role => Primary,
                    Kind::Utility(r) if r == role => Utility,
                    _ => return Err(Incompatible),
                };
                if let Some(old) = inv.slot(slot).map(|i| i.id) {
                    let replaced = inv.entry(old)?;
                    replaced.location = source.location;
                    replaced.slot_index = source.slot_index;
                }
                inv.entry(id)?.relocate(slot);
                inv.entry(id)?.pinned = false;
            }
            Stow(id) => {
                let gear = inv.entry(id)?;
                if !matches!(gear.location, Primary | Utility) || gear.owner != Owner::Personal {
                    return Err(Incompatible);
                }
                gear.relocate(Bag);
            }
            Draw(id) => {
                let entry = item(id)?;
                if entry.location != Bag
                    || entry.available() == 0
                    || !matches!(entry.kind, Kind::Goods(_))
                {
                    return Err(Incompatible);
                }
                if matches!(entry.owner, Owner::Entrusted(_))
                    && self
                        .job
                        .as_ref()
                        .is_some_and(|j| j.field.cursor != 0 && j.field.cargo != Some(id))
                {
                    return Err(Committed);
                }
                inv.held = (inv.held != Some(id)).then_some(id);
            }
            Pin(id) => {
                let entry = inv.entry(id)?;
                if entry.location != Bag {
                    return Err(Incompatible);
                }
                entry.pinned = !entry.pinned;
            }
            Sort => inv.sort_bag(),
            Place {
                id,
                location,
                index,
                quantity,
            } => inv.place(data, id, location, index, quantity)?,
            Split(id, _) | Merge(id) => {
                let old = item(id)?;
                if old.location != Bag
                    || old.reserved > 0
                    || !old.kind.definition(data).is_some_and(|d| d.loose)
                {
                    return Err(Incompatible);
                }
                if let Split(_, n) = action {
                    if n >= old.quantity {
                        return Err(Quantity);
                    }
                    let part = inv.take(id, n)?;
                    inv.items.push(part);
                } else {
                    let part = inv.take(id, old.quantity)?;
                    inv.put(data, part)?;
                    if inv.get(id).is_some_and(|i| i.quantity == old.quantity) {
                        return Err(Incompatible);
                    }
                }
            }
            Recycle(id, n) => {
                if item(id)?.location != Bag || !matches!(item(id)?.kind, Kind::Goods(_)) {
                    return Err(Incompatible);
                }
                inv.take(id, n)?;
            }
            Offer(id) | Retrieve(id) => {
                let job = self.job.as_ref().ok_or(Incompatible)?;
                if inv.slot(Tray).is_some() || !job.station(data).is_some_and(|s| s.task.manual()) {
                    return Err(Incompatible);
                }
                let old = item(id)?;
                if old.location != Bag
                    || old.owner != Owner::Personal
                    || old.kind != Kind::Goods(job.role.profile(data).supply.clone())
                {
                    return Err(Incompatible);
                }
                let offer = matches!(action, Offer(_));
                if offer && inv.items().any(|i| i.reserved != 0) || !offer && old.reserved == 0 {
                    return Err(Committed);
                }
                inv.entry(id)?.reserved = u8::from(offer);
                if offer && inv.held == Some(id) {
                    inv.held = None;
                }
            }
            Pack(index) => {
                let recipe = data.rules.items.get(index as usize).ok_or(Missing)?;
                if recipe.contents.is_empty() {
                    return Err(Incompatible);
                }
                for (key, n) in &recipe.contents {
                    let mut left = *n;
                    while left > 0 {
                        let stack = inv
                            .items()
                            .find(|i| {
                                i.location == Bag
                                    && i.owner == Owner::Personal
                                    && i.kind == Kind::Goods(key.clone())
                            })
                            .ok_or(Supplies)?;
                        let quantity = stack.quantity.min(left);
                        inv.take(stack.id, quantity)?;
                        left -= quantity;
                    }
                }
                inv.create(Kind::Goods(recipe.key.clone()), Bag, Owner::Personal);
            }
            Unpack(id) => {
                let old = item(id)?;
                let recipe = old.kind.definition(data).ok_or(Incompatible)?;
                if recipe.contents.is_empty() || old.location != Bag {
                    return Err(Incompatible);
                }
                inv.take(id, 1)?;
                for (key, n) in &recipe.contents {
                    inv.add_supply(data, key, *n, Bag)?;
                }
            }
            Load(n) => {
                let job = self
                    .job
                    .as_ref()
                    .filter(|j| j.field.dispatch)
                    .ok_or(Incompatible)?;
                if n == 0 || u32::from(n) > self.waiting(job.role) {
                    return Err(Quantity);
                }
                for _ in 0..n {
                    inv.collect(data, job)?;
                }
            }
            OutputTray => {
                let site = self
                    .job
                    .as_ref()
                    .and_then(|j| j.station(data))
                    .ok_or(Incompatible)?;
                if !site.task.manual() || site.produces.is_empty() || inv.slot(Tray).is_some() {
                    return Err(Incompatible);
                }
                inv.tray = !inv.tray;
            }
            CollectTray => {
                let cargo = self
                    .job
                    .as_ref()
                    .and_then(|j| j.field.cargo)
                    .ok_or(Missing)?;
                let output = inv.entry(cargo)?;
                if output.location != Tray {
                    return Err(Incompatible);
                }
                output.relocate(Bag);
            }
        }
        if let Some((id, index)) = arrival {
            inv.entry(id)?.slot_index = Some(index);
        }
        inv.check(data)?;
        inv.changed();
        Ok((inv, credits))
    }
}
