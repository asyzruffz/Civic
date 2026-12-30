use super::{BagError, Kind};
use crate::{GameData, Profession};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub type ItemId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Location {
    Bag,
    Locker,
    Primary,
    Utility,
    Rack(Profession),
    Tray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Owner {
    Personal,
    Loan,
    Private,
    Entrusted(Profession),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub kind: Kind,
    pub quantity: u8,
    pub owner: Owner,
    pub location: Location,
    /// Zero-based position within the bag or the entire locker, across shelves.
    pub slot_index: Option<u16>,
    pub deadline: Option<u64>,
    pub source: String,
    pub destination: String,
    pub pinned: bool,
    // A reserved unit is at the work surface. Its stack retains return capacity.
    pub reserved: u8,
}

impl Item {
    pub fn stack_limit(&self, data: &GameData) -> u8 {
        self.kind.definition(data).map_or(1, |d| d.stack_limit())
    }

    pub fn can_split(&self, data: &GameData) -> bool {
        self.owner == Owner::Personal
            && self.slot_index.is_some()
            && self.reserved == 0
            && self.quantity > 1
            && self.kind.definition(data).is_some_and(|item| item.loose)
    }

    pub fn available(&self) -> u8 {
        self.quantity - self.reserved
    }

    pub fn condition(&self, data: &GameData) -> &'static str {
        if self.kind.definition(data).is_some_and(|d| d.sealed) {
            "Sealed"
        } else {
            "Ready"
        }
    }

    pub(super) fn relocate(&mut self, location: Location) {
        self.location = location;
        self.slot_index = None;
    }

    pub(super) fn matches(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.owner == other.owner
            && self.deadline == other.deadline
            && self.source == other.source
            && self.destination == other.destination
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    pub used: u16,
    pub reserved: u16,
    pub limit: u16,
}

impl Space {
    pub fn free(self) -> u16 {
        self.limit.saturating_sub(self.used + self.reserved)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    pub(super) items: Vec<Item>,
    pub(super) next_id: ItemId,
    pub(super) held: Option<ItemId>,
    pub(super) issued: BTreeSet<Profession>,
    pub(super) revision: u64,
    pub(super) tray: bool,
}

impl Inventory {
    pub const BAG: u16 = 12;
    pub const LOCKER: u16 = 84;
    pub const STARTER_SUPPLIES: u8 = 10;

    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.items.iter()
    }

    pub fn using_tray(&self) -> bool {
        self.tray
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn issued(&self, role: Profession) -> bool {
        self.issued.contains(&role)
    }

    pub fn get(&self, id: ItemId) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn held(&self) -> Option<&Item> {
        self.held.and_then(|id| self.get(id))
    }

    pub fn slot(&self, location: Location) -> Option<&Item> {
        self.items.iter().find(|i| i.location == location)
    }

    pub fn space(&self, _data: &GameData, place: Location) -> Space {
        let mut space = Space {
            used: 0,
            reserved: 0,
            limit: if place == Location::Locker {
                Self::LOCKER
            } else {
                Self::BAG
            },
        };
        for item in self.items().filter(|i| i.location == place) {
            if item.available() == 0 {
                space.reserved += 1;
            } else {
                space.used += 1;
            }
        }
        space
    }

    pub(super) fn check(&mut self, data: &GameData) -> Result<(), BagError> {
        for place in [Location::Bag, Location::Locker] {
            let space = self.space(data, place);
            if space.used + space.reserved > space.limit {
                return Err(BagError::Full(
                    place,
                    space.used + space.reserved - space.limit,
                ));
            }
            self.fill_slots(place, space.limit)?;
        }
        Ok(())
    }

    pub(super) fn entry(&mut self, id: ItemId) -> Result<&mut Item, BagError> {
        self.items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or(BagError::Missing)
    }

    pub(super) fn remove(&mut self, id: ItemId) -> Result<Item, BagError> {
        let index = self
            .items
            .iter()
            .position(|i| i.id == id)
            .ok_or(BagError::Missing)?;
        if self.held == Some(id) {
            self.held = None;
        }
        Ok(self.items.remove(index))
    }

    pub(super) fn create(&mut self, kind: Kind, location: Location, owner: Owner) -> ItemId {
        self.next_id += 1;
        self.items.push(Item {
            id: self.next_id,
            kind,
            quantity: 1,
            slot_index: None,
            location,
            owner,
            deadline: None,
            source: String::new(),
            destination: String::new(),
            pinned: false,
            reserved: 0,
        });
        self.next_id
    }

    pub(super) fn put(&mut self, data: &GameData, mut item: Item) -> Result<(), BagError> {
        let limit = item.stack_limit(data);
        if limit == 0 || item.quantity == 0 {
            return Err(BagError::Quantity);
        }
        if item.kind.definition(data).is_some_and(|d| d.loose) {
            for stack in &mut self.items {
                if stack.location == item.location && stack.matches(&item) {
                    let moved = item.quantity.min(limit - stack.quantity);
                    stack.quantity += moved;
                    item.quantity -= moved;
                    if item.quantity == 0 {
                        return Ok(());
                    }
                }
            }
        } else if item.quantity != 1 {
            return Err(BagError::Quantity);
        }
        while item.quantity > limit {
            let mut chunk = item.clone();
            chunk.quantity = limit;
            self.next_id += 1;
            chunk.id = self.next_id;
            self.items.push(chunk);
            item.quantity -= limit;
        }
        self.items.push(item);
        Ok(())
    }

    pub(super) fn add_supply(
        &mut self,
        data: &GameData,
        key: &str,
        n: u8,
        place: Location,
    ) -> Result<(), BagError> {
        if n == 0 || data.item(key).is_none_or(|d| !d.loose) {
            return Err(BagError::Quantity);
        }
        let id = self.create(Kind::Goods(key.into()), place, Owner::Personal);
        let mut stock = self.remove(id)?;
        stock.quantity = n;
        self.put(data, stock)
    }

    pub(super) fn take(&mut self, id: ItemId, n: u8) -> Result<Item, BagError> {
        let item = self.entry(id)?;
        if item.owner != Owner::Personal || item.reserved != 0 {
            return Err(BagError::Committed);
        }
        if n == 0 || n > item.quantity {
            return Err(BagError::Quantity);
        }
        if n == item.quantity {
            return self.remove(id);
        }
        item.quantity -= n;
        let mut part = item.clone();
        self.next_id += 1;
        part.id = self.next_id;
        part.slot_index = None;
        part.quantity = n;
        part.pinned = false;
        Ok(part)
    }

    pub(super) fn changed(&mut self) {
        self.revision += 1;
        if self
            .held()
            .is_none_or(|i| i.location != Location::Bag || i.available() == 0)
        {
            self.held = None;
        }
    }
}
