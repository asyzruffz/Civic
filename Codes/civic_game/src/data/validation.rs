use super::GameData;
use crate::{CAREER_BOARD_KEY, Profession, Story};
use std::collections::HashSet;

impl GameData {
    pub(super) fn validate(&self) -> Result<(), String> {
        let market = &self.market;
        if market.location.trim().is_empty()
            || !(1..=86400).contains(&market.window_seconds)
            || market.thresholds[0] != 0
            || !market.thresholds.windows(2).all(|p| p[0] < p[1])
        {
            return Err("market.ron: invalid quest time or progression thresholds".into());
        }
        let mut keys = HashSet::new();
        for c in &market.contacts {
            if c.key == CAREER_BOARD_KEY
                || !keys.insert(&c.key)
                || [&c.key, &c.name, &c.greeting, &c.returning, &c.hand_in]
                    .iter()
                    .any(|s| s.trim().is_empty())
            {
                return Err(format!(
                    "market.ron: invalid or duplicate contact {}",
                    c.key
                ));
            }
        }
        for s in &market.sites {
            if s.key == CAREER_BOARD_KEY
                || !keys.insert(&s.key)
                || [&s.key, &s.name, &s.instruction]
                    .iter()
                    .any(|v| v.trim().is_empty())
            {
                return Err(format!("market.ron: invalid or duplicate site {}", s.key));
            }
        }
        for id in Profession::ALL {
            let p = self
                .professions
                .get(id)
                .ok_or_else(|| format!("professions.ron: missing {id:?}"))?;
            if p.stage > 3
                || (p.stage == 0) != (*id == Profession::Student)
                || p.predecessors.is_empty() != (p.stage == 0)
                || p.predecessors.iter().any(|a| {
                    self.professions
                        .get(a)
                        .is_none_or(|prev| prev.stage.checked_add(1) != Some(p.stage))
                })
                || p.predecessors.iter().collect::<HashSet<_>>().len() != p.predecessors.len()
            {
                return Err(format!("professions.ron: invalid career path for {id:?}"));
            }
            if self.contact(&p.contact).is_none()
                || p.route.len() != usize::from(p.stage) + 2
                || p.route.iter().any(|key| self.site(key).is_none())
                || p.route.windows(2).any(|pair| pair[0] == pair[1])
            {
                return Err(format!(
                    "professions.ron: invalid contact or route for {id:?}"
                ));
            }
            if [&p.name, &p.job, &p.output, &p.kit, &p.inspect, &p.placement]
                .iter()
                .any(|s| s.trim().is_empty())
                || p.decisions
                    .iter()
                    .any(|(cue, response)| cue.trim().is_empty() || response.trim().is_empty())
                || p.skills.iter().any(|(name, _)| name.trim().is_empty())
            {
                return Err(format!("professions.ron: missing text for {id:?}"));
            }
        }
        for id in Story::ALL {
            let b = self
                .stories
                .get(&id)
                .ok_or_else(|| format!("stories.ron: missing {id:?}"))?;
            let [first, middle, last] = b.steps;
            if first.profile(self).stage != 1
                || b.alternate_middle == Some(middle)
                || std::iter::once(middle).chain(b.alternate_middle).any(|m| {
                    !m.profile(self).predecessors.contains(&first)
                        || !last.profile(self).predecessors.contains(&m)
                })
                || [&b.title, &b.requester, &b.goal, &b.conclusion]
                    .iter()
                    .any(|s| s.trim().is_empty())
            {
                return Err(format!("stories.ron: invalid quest chain for {id:?}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AssetRoot;

    #[test]
    fn rejects_duplicate_contacts_unknown_destinations_and_invalid_story_links() {
        let mut data = GameData::load(&AssetRoot::default()).unwrap();
        let key = data.market.contacts[0].key.clone();
        let original = std::mem::replace(&mut data.market.contacts[1].key, key);
        assert!(data.validate().unwrap_err().contains("duplicate contact"));
        data.market.contacts[1].key = original;
        let p = data.professions.get_mut(&Profession::Student).unwrap();
        let original = std::mem::replace(&mut p.route[0], "nowhere".into());
        assert!(data.validate().unwrap_err().contains("Student"));
        data.professions
            .get_mut(&Profession::Student)
            .unwrap()
            .route[0] = original;
        data.stories.get_mut(&Story::Showcase).unwrap().steps[1] = Profession::Doctor;
        assert!(data.validate().unwrap_err().contains("Showcase"));
    }
}
