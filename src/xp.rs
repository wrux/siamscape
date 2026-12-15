use crate::actions::level_progress;
#[derive(Default)]
pub struct Tracker {
    actor: Option<u64>,
    previous: Vec<u64>,
    pub recent: Vec<Reward>,
    pub earned: u64,
    // The guide and tracker use the same stable, level-sorted content order.
    // Entries at the same level can fall on different pages.
    unread: std::collections::BTreeSet<(usize, usize)>,
}

pub struct Gain {
    pub skill: usize,
    pub from: u64,
    pub to: u64,
}

pub struct Reward {
    pub gains: Vec<Gain>,
    seconds: f32,
}

impl Reward {
    pub fn total(&self) -> u64 {
        self.gains
            .iter()
            .fold(0u64, |sum, g| sum.saturating_add(g.to - g.from))
    }
}

impl Tracker {
    pub fn has_unread(&self) -> bool {
        !self.unread.is_empty()
    }

    pub fn first_unread(&self, skill: usize) -> Option<usize> {
        self.unread
            .range((skill, 0)..=(skill, usize::MAX))
            .next()
            .map(|&(_, index)| index)
    }

    pub fn read_page(&mut self, skill: usize, start: usize, size: usize) -> u8 {
        let mut marked = 0;
        for row in 0..size {
            if self.unread.remove(&(skill, start + row)) {
                marked |= 1 << row;
            }
        }
        marked
    }

    pub fn observe(
        &mut self,
        actor: u64,
        state: &crate::protocol::PlayerGameState,
        game: &crate::content::GameDefinitions,
        dt: f32,
    ) -> bool {
        let skills = &game.skills;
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
            self.unread.clear();
        }
        let mut changed = old_len != self.recent.len();
        let mut gains = Vec::new();
        for (i, skill) in skills.iter().enumerate() {
            let to = state.skill_xp.get(&skill.id).copied().unwrap_or_default();
            let from = std::mem::replace(&mut self.previous[i], to);
            if reset || to <= from {
                continue;
            }
            self.earned = self.earned.saturating_add(to - from);
            let old = level_progress(from).0;
            let new = level_progress(to).0;
            if old < new {
                for (index, entry) in game.unlocks(&skill.id).into_iter().enumerate() {
                    if old < entry.level() && entry.level() <= new {
                        self.unread.insert((i, index));
                    }
                }
            }
            if !state.xp_hud.mute_drops {
                gains.push(Gain { skill: i, from, to });
            }
        }
        if !gains.is_empty() {
            let levelled = gains
                .iter()
                .any(|g| level_progress(g.to).0 > level_progress(g.from).0);
            self.recent.push(Reward {
                gains,
                seconds: if levelled { 6. } else { 3. },
            });
            changed = true;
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
    fn consecutive_rewards_expire_separately_and_skip_restored_saves() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut session = crate::protocol::PlayerGameState::default();
        let set = |s: &mut crate::protocol::PlayerGameState, xp| {
            s.skill_xp.insert("fishing".into(), xp);
        };
        set(&mut session, 60);
        assert!(!tracker.observe(1, &session, &game, 0.));
        for xp in [75, 90] {
            set(&mut session, xp);
            assert!(tracker.observe(1, &session, &game, 1.));
        }
        assert_eq!(tracker.recent.len(), 2);
        let gain = &tracker.recent[1].gains[0];
        assert_eq!((gain.from, gain.to), (75, 90));
        assert!(tracker.observe(1, &session, &game, 4.));
        assert_eq!(tracker.recent.len(), 1);
        assert!(tracker.observe(1, &session, &game, 2.));
        assert!(tracker.recent.is_empty());
        set(&mut session, 105);
        tracker.observe(1, &session, &game, 0.);
        assert_eq!(tracker.earned, 45);
        set(&mut session, 500);
        assert!(tracker.observe(9, &session, &game, 0.));
        assert_eq!(tracker.earned, 0);
        assert!(tracker.recent.is_empty());
    }

    #[test]
    fn balanced_wins_are_distinct_even_in_the_same_frame() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut state = crate::protocol::PlayerGameState::default();
        state.inventory.insert("boxing_wraps".into(), 1);
        assert!(state.set_worn(&game, "boxing_wraps", true));
        state
            .combat_styles
            .insert("wraps".into(), "balanced".into());
        let bout = game
            .interactions
            .iter()
            .find(|i| i.id == "spar_green")
            .unwrap();
        tracker.observe(8, &state, &game, 0.);
        for _ in 0..2 {
            assert!(crate::actions::apply_interaction(&mut state, &game, bout));
            assert!(tracker.observe(8, &state, &game, 0.));
            assert!(!tracker.observe(8, &state, &game, 0.));
        }
        assert_eq!(tracker.recent.len(), 2);
        for reward in &tracker.recent {
            assert_eq!(reward.total(), 46);
            assert_eq!(reward.gains.len(), 4);
        }
        assert_eq!(tracker.earned, 92);
    }

    #[test]
    fn muting_never_replays_drops_or_double_counts_merged_xp() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut state = crate::protocol::PlayerGameState::default();
        for xp in [100, 110, 130] {
            state.skill_xp.insert("strength".into(), xp);
            tracker.observe(1, &state, &game, 0.);
        }
        assert_eq!(tracker.earned, 30);
        state.xp_hud.mute_drops = true;
        assert!(tracker.observe(1, &state, &game, 0.));
        assert!(tracker.recent.is_empty());
        state.skill_xp.insert("strength".into(), 170);
        state.skill_xp.insert("fishing".into(), 10);
        tracker.observe(1, &state, &game, 0.);
        assert_eq!(tracker.earned, 80);
        state.xp_hud.mute_drops = false;
        assert!(!tracker.observe(1, &state, &game, 0.));
        assert!(tracker.recent.is_empty());
        state.skill_xp.insert("strength".into(), 171);
        tracker.observe(1, &state, &game, 0.);
        assert_eq!(tracker.recent[0].gains[0].from, 170);
        assert_eq!(tracker.earned, 81);
    }

    #[test]
    fn unread_unlocks_survive_muted_drops_and_clear_only_on_the_viewed_page() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut state = crate::protocol::PlayerGameState::default();
        let index = |id: &str| game.skills.iter().position(|s| s.id == id).unwrap();
        let magic = index("sak_yant");
        let fishing = index("fishing");
        state.xp_hud.mute_drops = true;
        state.skill_xp.insert("sak_yant".into(), 83);
        tracker.observe(1, &state, &game, 0.);
        assert!(!tracker.has_unread());
        state.skill_xp.insert("sak_yant".into(), 13_034_431);
        state.skill_xp.insert("fishing".into(), 83);
        tracker.observe(1, &state, &game, 0.);
        tracker.observe(1, &state, &game, 10.);
        assert!(tracker.recent.is_empty());
        let first = game
            .unlocks("sak_yant")
            .iter()
            .position(|u| u.level() > 2)
            .unwrap();
        assert_eq!(tracker.first_unread(magic), Some(first));
        assert_eq!(tracker.read_page(magic, first, 3), 0b111);
        assert_eq!(tracker.read_page(magic, first, 3), 0);
        assert_eq!(tracker.first_unread(magic), Some(first + 3));
        assert_eq!(tracker.first_unread(fishing), Some(0));
        tracker.observe(2, &state, &game, 0.);
        assert!(!tracker.has_unread());
    }
}
