//! Custody and immediate awards, independent of formal job settlement.
use super::{Career, Report};
use crate::{FieldWork, GameData, Outcome};

impl Career {
    pub fn pickup<'a>(&self, data: &'a GameData) -> Option<&'a str> {
        let (_, route) = self.active.profile(data).dispatch.as_ref()?;
        (self.waiting(self.active) > 0).then(|| route[0].as_str())
    }

    // A retry continues the same preparation until its result has been delivered.
    pub(super) fn credit_field(&mut self, data: &GameData) {
        let job = self.job.as_ref().unwrap();
        let unlocked = self.unlocked(job.role);
        let job = self.job.as_mut().unwrap();
        let role = job.role;
        let complete = job.done == job.required;
        let mut award = u32::from(
            unlocked && job.field.preparation && self.prepared.insert((role, job.field.dispatch)),
        );
        if complete {
            self.prepared.remove(&(role, job.field.dispatch));
            job.field.paid_xp = FieldWork::RESULT_XP;
            self.xp = self.xp.saturating_add(job.field.paid_xp);
            if unlocked {
                award += 2 + u32::from(job.quality);
            }
        }
        if award > 0 {
            let practice = self.practice.entry(role).or_default();
            *practice = practice.saturating_add(award);
            job.field.paid_practice += award;
        }
        if complete && job.field.routine {
            self.report = Some(Report {
                routine: true,
                accepted: job.field.accepted,
                site_used: job.field.site_used,
                personal_used: job.field.personal_used,
                returned_tool: job.field.borrowed
                    && self.inventory.items().all(|i| {
                        i.location != crate::Location::Bag
                            || !matches!(i.owner, crate::Owner::Entrusted(_))
                    }),
                last_site: job.route(data).last().cloned(),
                role,
                outcome: Outcome::Full,
                expired: false,
                placement: false,
                quality: job.quality,
                xp: job.field.paid_xp,
                credits: 0,
                story_bonus: 0,
                practice: job.field.paid_practice,
                reputation: 0,
            });
            if job.field.dispatch
                && let Some(id) = self
                    .inventory
                    .items()
                    .filter(|i| {
                        i.location == crate::Location::Bag
                            && matches!(i.owner, crate::Owner::Entrusted(_))
                    })
                    .map(|i| i.id)
                    .min()
            {
                job.done = 1;
                job.field.cargo = Some(id);
                job.field.accepted = None;
                job.field.paid_xp = 0;
                job.field.paid_practice = 0;
                job.field.preparation = false;
                job.field.errors = 0;
                job.field.extra = 0;
                job.field.assist = Default::default();
                job.field.site_used = 0;
                job.field.personal_used = 0;
                job.quality = false;
                return;
            }
            self.inventory.release();
            self.job = None;
        }
    }
}
