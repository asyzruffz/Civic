//! Stable positions are independent of acquisition order and item identity.
use super::{BagError, Inventory, Item, ItemId, Location, Owner};
use crate::GameData;

fn valid_slot(location: Location, index: u16) -> bool {
    match location {
        Location::Bag => index < Inventory::BAG,
        Location::Locker => index < Inventory::LOCKER,
        _ => false,
    }
}

impl Inventory {
    pub fn at(&self, location: Location, index: u16) -> Option<&Item> {
        self.items()
            .find(|i| i.location == location && i.slot_index == Some(index))
    }

    /// Only new arrivals need a slot. A gap remains open until something fills it.
    pub(super) fn fill_slots(&mut self, location: Location, limit: u16) -> Result<(), BagError> {
        let mut occupied = [false; Self::LOCKER as usize];
        for index in self
            .items()
            .filter(|i| i.location == location)
            .filter_map(|i| i.slot_index)
        {
            if index >= limit || occupied[index as usize] {
                return Err(BagError::Incompatible);
            }
            occupied[index as usize] = true;
        }
        let mut free = (0..limit).filter(|i| !occupied[*i as usize]);
        for item in self
            .items
            .iter_mut()
            .filter(|i| i.location == location && i.slot_index.is_none())
        {
            item.slot_index = Some(free.next().ok_or(BagError::Full(location, 1))?);
        }
        Ok(())
    }

    pub(super) fn sort_bag(&mut self) {
        let mut items: Vec<_> = self
            .items
            .iter_mut()
            .filter(|i| i.location == Location::Bag)
            .collect();
        let reserved = items
            .iter()
            .filter(|i| i.reserved > 0)
            .filter_map(|i| i.slot_index)
            .collect::<Vec<_>>();
        items.retain(|i| i.reserved == 0);
        items.sort_by_key(|i| (!i.pinned, i.kind.clone(), i.id));
        let free = (0..Self::BAG).filter(|index| !reserved.contains(index));
        for (item, index) in items.into_iter().zip(free) {
            item.slot_index = Some(index);
        }
    }

    /// How many units the player can put in this particular slot without a swap.
    pub fn portion_limit(
        &self,
        data: &GameData,
        id: ItemId,
        location: Location,
        index: u16,
    ) -> Option<u8> {
        let source = self.get(id)?;
        if !source.can_split(data) || !valid_slot(location, index) {
            return None;
        }
        match self.at(location, index) {
            None => Some(source.quantity),
            Some(target) if target.id != id && target.reserved == 0 && source.matches(target) => {
                let room = target.stack_limit(data).saturating_sub(target.quantity);
                (room > 0).then_some(source.quantity.min(room))
            }
            _ => None,
        }
    }

    pub(super) fn place(
        &mut self,
        data: &GameData,
        id: ItemId,
        location: Location,
        index: u16,
        quantity: Option<u8>,
    ) -> Result<(), BagError> {
        use BagError::*;
        if !valid_slot(location, index) {
            return Err(Incompatible);
        }
        let source = self.get(id).ok_or(Missing)?;
        let from = source.location;
        let origin = source.slot_index.ok_or(Incompatible)?;
        let across = from != location;
        let movable =
            |item: &Item| item.reserved == 0 && (!across || item.owner == Owner::Personal);
        if !movable(source) {
            return Err(Committed);
        }
        if let Some(n) = quantity {
            let limit = self
                .portion_limit(data, id, location, index)
                .ok_or(Incompatible)?;
            if n == 0 || n > limit {
                return Err(Quantity);
            }
            if n < source.quantity && self.at(location, index).is_none() {
                let mut portion = self.take(id, n)?;
                portion.location = location;
                portion.slot_index = Some(index);
                self.items.push(portion);
                return Ok(());
            }
        }
        if let Some(target) = self.at(location, index) {
            if target.id == id {
                return Err(Incompatible);
            }
            if !movable(target) {
                return Err(Committed);
            }
            let other = target.id;
            let max = target.stack_limit(data);
            if max > 1 && source.matches(target) && source.owner == Owner::Personal {
                let moved = quantity
                    .unwrap_or_else(|| source.quantity.min(max.saturating_sub(target.quantity)));
                if moved == 0 {
                    return Err(Quantity);
                }
                let consume = moved == source.quantity;
                let pin = source.pinned && consume && !across;
                let held = self.held == Some(id) && !across;
                let stack = self.entry(other)?;
                stack.quantity += moved;
                stack.pinned |= pin;
                if consume {
                    self.remove(id)?;
                    if held {
                        self.held = Some(other);
                    }
                } else {
                    self.entry(id)?.quantity -= moved;
                }
                return Ok(());
            }
            let displaced = self.entry(other)?;
            displaced.location = from;
            displaced.slot_index = Some(origin);
            if across {
                displaced.pinned = false;
            }
        }
        let item = self.entry(id)?;
        item.location = location;
        item.slot_index = Some(index);
        if across {
            item.pinned = false;
        }
        Ok(())
    }
}
