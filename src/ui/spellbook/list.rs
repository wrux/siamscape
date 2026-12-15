use crate::{
    content::GameDefinitions,
    protocol::{PlayerGameState, SpellKind},
};

const PER_PAGE: usize = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    Battle(usize),
    Utility(usize),
}

impl Method {
    pub fn ready(self, game: &GameDefinitions, state: &PlayerGameState) -> bool {
        let level = state.magic_level();
        match self {
            Self::Battle(i) => game.combat_spells[i].level <= level,
            Self::Utility(i) => {
                let d = &game.interactions[i];
                d.requirement.as_ref().is_none_or(|(_, n)| level >= *n)
                    && d.repeat_count(&state.inventory) > 0
            }
        }
    }
}

#[derive(Default)]
pub struct Book {
    pub page: usize,
    pub visible: Vec<Method>,
    pub last: Option<Method>,
    filters: (SpellKind, bool),
    scratch: Vec<Method>,
}

impl Book {
    // Keep the same spell order as the original grid even when Bevy changes query order.
    pub fn refresh(&mut self, game: &GameDefinitions, state: &PlayerGameState) -> bool {
        let hud = state.tab_hud;
        let filters = (hud.spells, hud.ready_only);
        let changed = filters != self.filters;
        if changed {
            self.filters = filters;
            self.page = 0;
            self.last = None;
        }
        let visible = &mut self.scratch;
        visible.clear();
        let mut add = |method: Method| {
            if !hud.ready_only || method.ready(game, state) {
                visible.push(method);
            }
        };
        if hud.spells != SpellKind::Utility {
            for i in 0..game.combat_spells.len() {
                add(Method::Battle(i));
            }
        }
        if hud.spells != SpellKind::Combat {
            for (i, d) in game.interactions.iter().enumerate() {
                if d.spell_icon.is_some() && d.requirement.is_some() {
                    add(Method::Utility(i));
                }
            }
        }
        if *visible == self.visible {
            return changed;
        }
        std::mem::swap(&mut self.visible, visible);
        self.page = self.page.min(self.pages().saturating_sub(1));
        self.last = self.last.filter(|m| self.current().contains(m));
        true
    }
    pub fn pages(&self) -> usize {
        self.visible.len().div_ceil(PER_PAGE)
    }
    pub fn current(&self) -> &[Method] {
        let start = self.page * PER_PAGE;
        &self.visible[start..(start + PER_PAGE).min(self.visible.len())]
    }
    pub fn next(&mut self) {
        self.page = (self.page + 1) % self.pages().max(1);
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_follow_levels_and_supplies_without_changing_autocast() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        state.autocast = Some("spark".into());
        let mut book = Book::default();
        book.refresh(&game, &state);
        assert_eq!(book.current().len(), 9);
        state.tab_hud.ready_only = true;
        book.refresh(&game, &state);
        assert_eq!(book.current(), &[Method::Battle(0)]);
        state.tab_hud.spells = SpellKind::Utility;
        book.refresh(&game, &state);
        assert!(book.current().is_empty());
        state.inventory.insert("holy_basil".into(), 2);
        state.inventory.insert("copper".into(), 2);
        book.refresh(&game, &state);
        assert_eq!(book.current().len(), 1);
        state
            .skill_xp
            .insert("sak_yant".into(), crate::actions::LEVEL_XP[9]);
        book.refresh(&game, &state);
        assert_eq!(book.current().len(), 2);
        book.last = Some(book.current()[0]);
        state.inventory.clear();
        book.refresh(&game, &state);
        assert!(book.current().is_empty());
        assert!(book.last.is_none());
        assert_eq!(state.autocast.as_deref(), Some("spark"));
    }
    #[test]
    fn pages_repack_and_clamp_when_supplies_run_out() {
        let mut game: GameDefinitions =
            ron::from_str(include_str!("../../../assets/definitions/gameplay.ron")).unwrap();
        let dew = game
            .interactions
            .iter()
            .find(|d| d.id == "spell_dew")
            .unwrap()
            .clone();
        game.interactions.extend(vec![dew; 10]);
        let mut state = PlayerGameState::default();
        state.tab_hud.ready_only = true;
        state.inventory.insert("holy_basil".into(), 2);
        let mut book = Book::default();
        book.refresh(&game, &state);
        assert_eq!(book.pages(), 2);
        book.next();
        assert_eq!(book.current().len(), 3);
        state.inventory.clear();
        assert!(book.refresh(&game, &state));
        assert_eq!(book.page, 0);
        assert_eq!(book.current(), &[Method::Battle(0)]);
    }
}
