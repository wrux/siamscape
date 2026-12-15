use crate::actions::level_progress;
#[derive(Default)]
pub struct Tracker {
    actor: Option<u64>,
    previous: Vec<u64>,
    pub recent: Vec<Gain>,
    pub earned: u64,
}

pub struct Gain {
    pub skill: usize,
    pub from: u64,
    pub to: u64,
    seconds: f32,
}

impl Tracker {
    pub fn observe(
        &mut self,
        actor: u64,
        state: &crate::protocol::PlayerGameState,
        skills: &[crate::content::SkillDefinition],
        dt: f32,
    ) -> bool {
        let old_len = self.recent.len();
        for gain in &mut self.recent {
            gain.seconds -= dt;
        }
        self.recent.retain(|g| g.seconds > 0.);
        let reset = self.actor != Some(actor) || self.previous.len() != skills.len();
        if reset {
            self.actor = Some(actor);
            self.previous.resize(skills.len(), 0);
            self.recent.clear();
            self.earned = 0;
        }
        let mut changed = old_len != self.recent.len();
        for (i, skill) in skills.iter().enumerate() {
            let xp = state.skill_xp.get(&skill.id).copied().unwrap_or_default();
            let before = std::mem::replace(&mut self.previous[i], xp);
            if reset || before == xp {
                continue;
            }
            changed = true;
            let mut from = before;
            if let Some(index) = self.recent.iter().position(|g| g.skill == i) {
                let prior = self.recent.remove(index);
                if prior.to == before {
                    from = prior.from;
                }
            }
            if xp > before {
                self.earned = self.earned.saturating_add(xp - before);
                if state.xp_hud.mute_drops {
                    continue;
                }
                let levelled = level_progress(xp).0 > level_progress(from).0;
                self.recent.push(Gain {
                    skill: i,
                    from,
                    to: xp,
                    seconds: if levelled { 6. } else { 3. },
                });
            }
        }
        if state.xp_hud.mute_drops && !self.recent.is_empty() {
            self.recent.clear();
            changed = true;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gains_merge_expire_and_skip_restored_saves() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut session = crate::protocol::PlayerGameState::default();
        let set = |s: &mut crate::protocol::PlayerGameState, xp| {
            s.skill_xp.insert("fishing".into(), xp);
        };
        set(&mut session, 60);
        assert!(!tracker.observe(1, &session, &game.skills, 0.));
        for xp in [75, 90] {
            set(&mut session, xp);
            assert!(tracker.observe(1, &session, &game.skills, 1.));
        }
        assert_eq!(tracker.recent.len(), 1);
        let gain = &tracker.recent[0];
        assert_eq!((gain.from, gain.to), (60, 90));
        assert!(!tracker.observe(1, &session, &game.skills, 4.));
        assert!(tracker.observe(1, &session, &game.skills, 2.));
        assert!(tracker.recent.is_empty());
        set(&mut session, 105);
        tracker.observe(1, &session, &game.skills, 0.);
        assert_eq!(tracker.earned, 45);
        set(&mut session, 500);
        assert!(tracker.observe(9, &session, &game.skills, 0.));
        assert_eq!(tracker.earned, 0);
        assert!(tracker.recent.is_empty());
    }

    #[test]
    fn muting_never_replays_drops_or_double_counts_merged_xp() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut state = crate::protocol::PlayerGameState::default();
        for xp in [100, 110, 130] {
            state.skill_xp.insert("strength".into(), xp);
            tracker.observe(1, &state, &game.skills, 0.);
        }
        assert_eq!(tracker.earned, 30);
        state.xp_hud.mute_drops = true;
        assert!(tracker.observe(1, &state, &game.skills, 0.));
        assert!(tracker.recent.is_empty());
        state.skill_xp.insert("strength".into(), 170);
        state.skill_xp.insert("fishing".into(), 10);
        tracker.observe(1, &state, &game.skills, 0.);
        assert_eq!(tracker.earned, 80);
        state.xp_hud.mute_drops = false;
        assert!(!tracker.observe(1, &state, &game.skills, 0.));
        assert!(tracker.recent.is_empty());
        state.skill_xp.insert("strength".into(), 171);
        tracker.observe(1, &state, &game.skills, 0.);
        assert_eq!(tracker.recent[0].from, 170);
        assert_eq!(tracker.earned, 81);
    }
}
