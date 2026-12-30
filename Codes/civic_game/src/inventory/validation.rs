use crate::{GameData, valid_key};
use std::collections::HashSet;

impl GameData {
    pub(crate) fn validate_items(&self) -> Result<(), String> {
        let mut keys = HashSet::new();
        for def in &self.rules.items {
            let mut ingredients = HashSet::new();
            if !valid_key(&def.key)
                || !keys.insert(&def.key)
                || def.name.trim().is_empty()
                || !valid_key(&def.model)
                || (def.loose && def.sealed)
                || def
                    .stack_limit
                    .is_some_and(|limit| limit == 0 || (!def.loose && limit != 1))
                || (!def.contents.is_empty() && (!def.sealed || !self.home_station(&def.station)))
                || def.contents.iter().any(|(k, n)| {
                    !ingredients.insert(k) || *n == 0 || self.item(k).is_none_or(|i| !i.loose)
                })
            {
                return Err(format!(
                    "rules: invalid item, package or duplicate key {}",
                    def.key
                ));
            }
        }
        for site in &self.rules.sites {
            for key in [&site.needs, &site.produces] {
                if !key.is_empty() && self.item(key).is_none() {
                    return Err(format!("rules: unknown item {key} at {}", site.key));
                }
            }
        }
        for role in self.professions().filter(|r| self.uses_stations(*r)) {
            let profile = role.profile(self);
            let usable = profile.effect.is_some_and(|tool| {
                profile.route.iter().enumerate().any(|(i, key)| {
                    self.site(key)
                        .is_some_and(|s| tool.supports(i as u8, s.task))
                })
            });
            if !usable
                || (profile.effect == Some(crate::Utility::Adapter)
                    && (self.site(&profile.backup).is_none_or(|s| !s.task.manual())
                        || profile.backup == profile.route[0]))
                || profile.utility.trim().is_empty()
                || self.item(&profile.supply).is_none_or(|s| !s.loose)
            {
                return Err(format!(
                    "professions: invalid utility, station or loose supply for {}",
                    profile.name
                ));
            }
            if let Some((source, route)) = &profile.dispatch {
                let sender = source.profile(self);
                let outgoing = sender.route.last().and_then(|key| self.site(key));
                let pickup = route
                    .first()
                    .and_then(|key| self.site(key))
                    .ok_or_else(|| format!("professions: missing pickup for {}", profile.name))?;
                if outgoing.is_none_or(|site| site.needs != pickup.produces)
                    || !self.item(&pickup.produces).is_some_and(|i| i.sealed)
                    || self
                        .professions()
                        .filter(|p| {
                            p.profile(self)
                                .dispatch
                                .as_ref()
                                .is_some_and(|(s, _)| s == source)
                        })
                        .count()
                        != 1
                {
                    return Err(format!(
                        "professions: invalid shipment for {}",
                        profile.name
                    ));
                }
            }
        }
        Ok(())
    }
}
