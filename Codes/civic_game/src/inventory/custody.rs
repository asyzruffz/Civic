//! A job carries an item ID. The inventory owns the one physical record.
use super::{BagError, Inventory, Item, ItemId, Kind, Location, Owner};
use crate::{Assignment, Career, CareerError, GameData, Profession, Stroke, Task};

impl Inventory {
    pub(crate) fn change_role(
        &mut self,
        data: &GameData,
        role: Profession,
        loan: Option<u64>,
    ) -> Result<(), BagError> {
        let mut next = self.clone();
        for i in &mut next.items {
            if matches!(i.location, Location::Primary | Location::Utility)
                && matches!(i.kind, Kind::Primary(r) | Kind::Utility(r) if r != role)
            {
                i.relocate(Location::Bag);
            }
        }
        next.check(data)?;
        if let Some(end) = loan
            && next.slot(Location::Primary).is_none()
        {
            let id = next.create(Kind::Primary(role), Location::Primary, Owner::Loan);
            let tool = next.entry(id)?;
            tool.deadline = Some(end);
            tool.source = role.profile(data).route[0].clone();
        }
        next.changed();
        *self = next;
        Ok(())
    }

    pub(super) fn collect(
        &mut self,
        data: &GameData,
        job: &Assignment,
    ) -> Result<ItemId, BagError> {
        let rack = self
            .items
            .iter_mut()
            .filter(|i| i.location == Location::Rack(job.role))
            .min_by_key(|i| i.id)
            .ok_or(BagError::Missing)?;
        if rack.source != job.route(data)[0] || rack.destination != job.route(data)[1] {
            return Err(BagError::Incompatible);
        }
        rack.relocate(Location::Bag);
        rack.deadline = Some(job.deadline);
        Ok(rack.id)
    }

    pub(crate) fn release(&mut self) {
        self.tray = false;
        self.items.retain_mut(|i| {
            i.reserved = 0;
            match i.owner {
                Owner::Personal => true,
                Owner::Entrusted(courier) => {
                    if i.location != Location::Rack(courier) {
                        i.relocate(Location::Rack(courier));
                        i.pinned = false;
                        i.deadline = None;
                    }
                    true
                }
                Owner::Private | Owner::Loan => false,
            }
        });
        self.changed();
    }

    fn step(
        &mut self,
        data: &GameData,
        job: &mut Assignment,
        site: &crate::Site,
    ) -> Result<(), BagError> {
        let input = job.field.cargo;
        let recovered = job.field.tool == Some(crate::Utility::Release)
            && job.field.assist.linked
            && site.task == Task::Fit
            && job.done == job.required;
        if recovered {
            for item in &mut self.items {
                item.reserved = 0;
            }
        } else if let Some(stock) = self.items.iter_mut().find(|i| i.reserved != 0) {
            stock.quantity -= stock.reserved;
            stock.reserved = 0;
            let id = stock.id;
            if stock.quantity == 0 {
                self.remove(id)?;
            }
            job.field.personal_used += 1;
        } else if site.task.manual() {
            job.field.site_used += 1;
        }
        if job.field.dispatch && site.task == Task::Take {
            let id = self.collect(data, job)?;
            job.field.cargo = Some(id);
            self.held = Some(id);
        } else if !site.produces.is_empty() {
            let kind = Kind::Goods(site.produces.clone());
            let id = if let Some(id) = input {
                self.entry(id)?.kind = kind;
                id
            } else {
                self.create(
                    kind,
                    Location::Bag,
                    if job.field.routine {
                        Owner::Private
                    } else {
                        Owner::Loan
                    },
                )
            };
            let tray = self.tray;
            let output = self.entry(id)?;
            output.deadline = Some(job.deadline);
            output.source = site.key.clone();
            output.destination = job.destination(data).into();
            if tray && site.task.manual() {
                output.relocate(Location::Tray);
                output.pinned = false;
            }
            self.held = (output.location == Location::Bag && !output.kind.size(data).two_handed())
                .then_some(id);
            job.field.cargo = Some(id);
        } else if let Some(id) = input {
            let receiver = data.professions().find(|p| {
                p.profile(data)
                    .dispatch
                    .as_ref()
                    .is_some_and(|(source, _)| *source == job.role)
            });
            if !job.field.routine
                && job.done == job.required
                && let Some(role) = receiver
            {
                let (_, route) = role.profile(data).dispatch.as_ref().unwrap();
                let item = self.entry(id)?;
                item.relocate(Location::Rack(role));
                item.owner = Owner::Entrusted(role);
                item.source = route[0].clone();
                item.destination = route[1].clone();
                item.pinned = false;
                item.deadline = None;
            } else {
                self.remove(id)?;
            }
            job.field.cargo = None;
            job.field.accepted = Some(id);
        }
        self.tray = false;
        self.check(data)?;
        self.changed();
        Ok(())
    }
}

impl Career {
    pub fn cargo(&self) -> Option<&Item> {
        self.inventory.get(self.job.as_ref()?.field.cargo?)
    }

    pub fn waiting(&self, role: Profession) -> u32 {
        self.inventory
            .items()
            .filter(|i| i.location == Location::Rack(role))
            .count() as u32
    }

    pub fn dispatch_load(&self) -> impl Iterator<Item = &Item> {
        self.inventory
            .items()
            .filter(|i| matches!(i.owner, Owner::Entrusted(_)) && i.location == Location::Bag)
    }

    pub fn work_target<'a>(&'a self, data: &'a GameData) -> Option<&'a str> {
        if let Some(item) = self.cargo().filter(|i| i.location == Location::Tray) {
            return Some(&item.source);
        }
        self.job.as_ref().map(|job| job.destination(data))
    }

    pub(crate) fn start_work(
        &mut self,
        data: &GameData,
        mut job: Assignment,
    ) -> Result<(), CareerError> {
        if data.uses_stations(job.role) {
            let mut stock = self.inventory.clone();
            stock.change_role(data, job.role, Some(job.deadline))?;
            job.field.borrowed = stock
                .slot(Location::Primary)
                .is_some_and(|i| i.owner == Owner::Loan);
            if stock
                .slot(Location::Utility)
                .is_some_and(|u| u.kind == Kind::Utility(job.role))
            {
                job.field.tool = job.role.profile(data).effect;
            }
            if job.field.dispatch {
                let site = job.station(data).ok_or(CareerError::WrongTool)?;
                job.operate(data, 0, Stroke::Use, &self.toolkit, job.field.extra)?;
                stock.step(data, &mut job, site)?;
            }
            self.inventory = stock;
        }
        self.job = Some(job);
        self.report = None;
        Ok(())
    }

    pub(crate) fn operate_with_inventory(
        &mut self,
        data: &GameData,
        step: u8,
        input: Stroke,
    ) -> Result<(), CareerError> {
        let mut job = self.job.clone().ok_or(CareerError::NoJob)?;
        let site = job.station(data).ok_or(CareerError::WrongTool)?;
        if job.done != step
            || self
                .inventory
                .slot(Location::Primary)
                .is_none_or(|i| i.kind != Kind::Primary(job.role))
        {
            return Err(CareerError::WrongTool);
        }
        let item = self.cargo();
        if item.is_some_and(|i| {
            i.location != Location::Bag
                || i.deadline != Some(job.deadline)
                || i.destination != site.key
        }) || item
            .and_then(|i| i.kind.definition(data))
            .map_or("", |i| i.key.as_str())
            != site.needs
        {
            return Err(BagError::Committed.into());
        }
        if let Some(held) = self.inventory.held()
            && site.task != Task::Meet
            && (Some(held.id) != job.field.cargo
                || (site.task.manual() && held.kind.size(data).two_handed()))
        {
            return Err(BagError::Hands.into());
        }
        // Preflight every output before moving a piece. Failed previews leave the station untouched.
        let mut stock = self.inventory.clone();
        let mut projected = job.clone();
        projected.done += 1;
        stock.step(data, &mut projected, site)?;
        if input == Stroke::Utility
            && job.field.tool == Some(crate::Utility::Adapter)
            && let Some(id) = projected.field.cargo
        {
            stock.entry(id)?.source = job.role.profile(data).backup.clone();
        }
        if projected.field.personal_used > job.field.personal_used {
            projected.field.extra = projected.field.extra.saturating_add(1);
        }
        job.operate(data, step, input, &self.toolkit, projected.field.extra)?;
        if job.done != step {
            job.field.cargo = projected.field.cargo;
            job.field.accepted = projected.field.accepted;
            job.field.site_used = projected.field.site_used;
            job.field.personal_used = projected.field.personal_used;
            job.field.extra = projected.field.extra;
            self.inventory = stock;
        }
        self.job = Some(job);
        Ok(())
    }
}
