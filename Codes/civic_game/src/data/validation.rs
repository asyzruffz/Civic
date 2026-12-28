use super::GameData;
use crate::{Assignment, Task, valid_key};
use std::collections::HashSet;

impl GameData {
    pub(super) fn validate(&self) -> Result<(), String> {
        self.validate_rules()?;
        self.validate_places()?;
        self.validate_professions()?;
        self.validate_items()?;
        self.validate_stories()
    }

    fn validate_rules(&self) -> Result<(), String> {
        let rules = &self.rules;
        if !valid_key(&rules.location)
            || !valid_key(&rules.board)
            || !self.professions.contains_key(&rules.starter)
        {
            return Err("rules: invalid location, board key or starter profession".into());
        }
        if !(1..=86_400).contains(&rules.window_seconds) {
            return Err("rules: assignment time must be between 1 and 86400 seconds".into());
        }
        if rules.thresholds.first() != Some(&0)
            || rules.thresholds.len() > 256
            || !rules.thresholds.windows(2).all(|p| p[0] < p[1])
        {
            return Err("rules: expected increasing stage thresholds starting at zero".into());
        }
        if rules
            .targets
            .values()
            .any(|target| target.label.trim().is_empty() || target.shortcut.trim().is_empty())
        {
            return Err("rules: each target needs a label and shortcut".into());
        }
        let b = &rules.balance;
        if b.skilled == 0
            || b.skilled >= b.expert
            || b.expert >= b.master
            || b.practice == 0
            || b.expert.checked_add(b.extra_practice).is_none()
        {
            return Err("rules: invalid practice milestones or training requirements".into());
        }
        if !(1..=Assignment::MAX_SLOTS).contains(&b.slots) {
            return Err(format!(
                "rules: expected 1 to {} skill slots",
                Assignment::MAX_SLOTS
            ));
        }
        // A single hand-in can complete every story and earn both bonuses.
        let max_stage = (rules.thresholds.len() - 1) as u64;
        let base = u64::from(b.base) + max_stage * u64::from(b.stage_increment);
        let credits = base
            + u64::from(b.compact_bonus)
            + u64::from(b.quality.credits)
            + self.stories.len() as u64 * u64::from(rules.story_bonus);
        if credits > u64::from(u32::MAX)
            || base + u64::from(b.quality.xp) > u64::from(u32::MAX)
            || b.practice.checked_add(b.quality.practice).is_none()
            || b.reputation.checked_add(b.quality.reputation).is_none()
        {
            return Err("rules: assignment rewards exceed the supported range".into());
        }
        Ok(())
    }

    fn validate_places(&self) -> Result<(), String> {
        let rules = &self.rules;
        let mut keys = HashSet::new();
        for c in &rules.contacts {
            if !valid_key(&c.key)
                || c.key == rules.board
                || !keys.insert(&c.key)
                || [&c.key, &c.name, &c.greeting, &c.returning, &c.hand_in]
                    .iter()
                    .any(|s| s.trim().is_empty())
            {
                return Err(format!("rules: invalid or duplicate contact {}", c.key));
            }
        }
        for npc in rules.contacts.iter().filter(|c| c.shared_site) {
            if self
                .site(&npc.key)
                .is_none_or(|s| s.task == Task::Response || s.task == Task::Take)
            {
                return Err(format!("rules: invalid shared work site for {}", npc.name));
            }
        }
        let mut sites = HashSet::new();
        for s in &rules.sites {
            if !valid_key(&s.key)
                || s.key == rules.board
                || !sites.insert(&s.key)
                || (keys.contains(&s.key) && !self.contact(&s.key).is_some_and(|c| c.shared_site))
                || [&s.key, &s.name, &s.instruction]
                    .iter()
                    .any(|v| v.trim().is_empty())
            {
                return Err(format!("rules: invalid or duplicate site {}", s.key));
            }
        }
        Ok(())
    }

    fn validate_professions(&self) -> Result<(), String> {
        let rules = &self.rules;
        for (id, p) in &self.professions {
            if usize::from(p.stage) >= rules.thresholds.len()
                || (p.stage == 0) != (*id == rules.starter)
                || !valid_key(&p.icon)
                || !rules.targets.contains_key(&p.target)
                || p.predecessors.is_empty() != (p.stage == 0)
                || p.predecessors.iter().any(|a| {
                    self.professions
                        .get(a)
                        .is_none_or(|prev| prev.stage.checked_add(1) != Some(p.stage))
                })
                || p.predecessors.iter().collect::<HashSet<_>>().len() != p.predecessors.len()
            {
                return Err(format!("professions: invalid career path for {id:?}"));
            }
            if self.contact(&p.contact).is_none()
                || !(1..=Assignment::max_stops(rules.balance.slots)).contains(&p.route.len())
                || (!self.uses_stations(*id)
                    && (!(2..=255).contains(&p.decisions.len()) || p.inspect.trim().is_empty()))
                || p.route.iter().any(|key| self.site(key).is_none())
                || p.route.windows(2).any(|pair| pair[0] == pair[1])
            {
                return Err(format!("professions: invalid contact or route for {id:?}"));
            }
            self.validate_route(id, &p.route, self.uses_stations(*id))?;
            if let Some((supplier, route)) = &p.dispatch {
                if !self.uses_stations(*id)
                    || self.profile(*supplier).is_none()
                    || route.len() != 2
                    || self.site(&route[0]).is_none_or(|s| s.task != Task::Take)
                    || self
                        .site(route.last().unwrap())
                        .is_none_or(|s| !s.task.manual() && s.task != Task::Hand)
                {
                    return Err(format!("Invalid dispatch for {id:?}"));
                }
                self.validate_route(id, route, true)?;
            }
            if [&p.name, &p.job, &p.output, &p.kit, &p.placement]
                .iter()
                .any(|s| s.trim().is_empty())
                || p.decisions
                    .iter()
                    .any(|(cue, response)| cue.trim().is_empty() || response.trim().is_empty())
                || p.skills.iter().any(|(name, _)| name.trim().is_empty())
            {
                return Err(format!("professions: missing text for {id:?}"));
            }
        }
        Ok(())
    }

    fn validate_route(
        &self,
        id: &crate::Profession,
        route: &[String],
        field: bool,
    ) -> Result<(), String> {
        let mut held = "";
        for key in route {
            let site = self
                .site(key)
                .ok_or_else(|| format!("Missing site {key}"))?;
            if field != (site.task != Task::Response)
                || site.needs != held
                || (!site.produces.is_empty() && !valid_key(&site.produces))
                || (site.task != Task::Response && site.result.trim().is_empty())
                || (site.task == Task::Take && (!site.needs.is_empty() || site.produces.is_empty()))
                || (site.task == Task::Hand && (site.needs.is_empty() || !site.produces.is_empty()))
            {
                return Err(format!(
                    "professions: invalid activity or item transfer at {key} for {id:?}"
                ));
            }
            held = &site.produces;
        }
        if !held.is_empty() {
            return Err(format!("professions: {id:?} never delivers {held}"));
        }
        Ok(())
    }

    fn validate_stories(&self) -> Result<(), String> {
        for (id, brief) in &self.stories {
            if brief.steps.is_empty()
                || brief
                    .alternatives
                    .keys()
                    .any(|&index| index >= brief.steps.len())
                || [
                    &brief.title,
                    &brief.requester,
                    &brief.goal,
                    &brief.conclusion,
                ]
                .iter()
                .any(|s| s.trim().is_empty())
            {
                return Err(format!("Invalid quest {id:?}"));
            }
            for (index, step) in brief.steps.iter().enumerate() {
                if brief.alternatives.get(&index) == Some(step)
                    || brief.choices(index).any(|role| {
                        self.profile(role).is_none_or(|profile| {
                            index > 0
                                && brief
                                    .choices(index - 1)
                                    .any(|previous| !profile.predecessors.contains(&previous))
                        })
                    })
                {
                    return Err(format!(
                        "Invalid quest chain for {id:?} at step {}",
                        index + 1
                    ));
                }
            }
        }
        Ok(())
    }
}
