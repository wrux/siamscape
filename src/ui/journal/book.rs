use crate::{content::QuestDefinition, protocol::PlayerGameState};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Filter {
    #[default]
    All,
    Active,
    New,
    Completed,
}

impl Filter {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "All quests",
            Self::Active => "In progress",
            Self::New => "Not started",
            Self::Completed => "Completed",
        }
    }
    fn accepts(self, state: &PlayerGameState, id: &str) -> bool {
        let status = state.quests.get(id).map(String::as_str);
        let finished = status == Some("completed")
            || state.completions.get(id).copied().unwrap_or_default() > 0;
        match self {
            Self::All => true,
            Self::Active => status.is_some_and(|s| s != "completed"),
            Self::New => status.is_none() && !finished,
            Self::Completed => finished,
        }
    }
    pub(super) fn count(self, state: &PlayerGameState, quests: &[QuestDefinition]) -> usize {
        quests.iter().filter(|q| self.accepts(state, &q.id)).count()
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum View {
    #[default]
    Quests,
    Character,
    Collection,
    Diary,
}

#[derive(Default)]
pub(crate) struct Book {
    pub view: View,
    pub stamp: usize,
    pub item: usize,
    // Cache only the selected item's station. The supply step depends on live stock.
    pub item_route: Option<(usize, Option<(usize, usize)>)>,
    pub filter: Filter,
    pub selected: usize,
    pub visible: Vec<usize>,
}
impl Book {
    // A quest reward is discoverable in Collections, but it isn't an
    // unconditional recipe output for crafting or supply validation.
    fn quest_reward(action: &crate::content::InteractionDefinition, item: &str) -> bool {
        use crate::content::GameAction::{AdvanceQuest, GiveItem};
        action.actions.iter().any(|a| matches!(a, AdvanceQuest { on_advance, .. }
            if on_advance.iter().any(|reward| matches!(reward, GiveItem { item_id, amount: 1.. } if item_id == item))))
    }

    pub(super) fn item_source(
        game: &crate::content::GameDefinitions,
        world: &crate::content::WorldDefinition,
        index: usize,
    ) -> Option<(usize, usize)> {
        let item = &game.items.get(index)?.id;
        // Prefer an authored supply chain, then a direct producer, then a shop.
        let mut direct = None;
        let mut shop = None;
        for (a, action) in game.interactions.iter().enumerate() {
            let produces = action.produces(item);
            if action.requires_active.is_some()
                || (!produces
                    && !action
                        .shop
                        .iter()
                        .any(|row| row.item == *item && row.buy > 0))
            {
                continue;
            }
            for (o, obj) in world.objects.iter().enumerate() {
                if !obj
                    .interaction
                    .iter()
                    .chain(&obj.alternatives)
                    .any(|id| id == &action.id)
                {
                    continue;
                }
                if produces {
                    if game.recipe_chain(&obj.id, &action.id).is_some() {
                        return Some((o, a));
                    }
                    direct.get_or_insert((o, a));
                } else {
                    shop.get_or_insert((o, a));
                }
            }
        }
        direct.or(shop).or_else(|| {
            game.interactions
                .iter()
                .enumerate()
                .filter(|(_, action)| Self::quest_reward(action, item))
                .find_map(|(a, action)| {
                    world
                        .objects
                        .iter()
                        .position(|obj| game.offers(obj, &action.id, |_| true))
                        .map(|o| (o, a))
                })
        })
    }

    pub fn focus(&mut self, index: usize) {
        self.filter = Filter::All;
        self.view = View::Quests;
        self.selected = index;
    }

    // Store the content index, never a filtered row, for pins and route requests.
    pub fn refresh(&mut self, state: &PlayerGameState, quests: &[QuestDefinition]) {
        self.visible.clear();
        self.visible.extend(
            quests
                .iter()
                .enumerate()
                .filter_map(|(i, q)| self.filter.accepts(state, &q.id).then_some(i)),
        );
        if self.visible.is_empty() {
            self.filter = Filter::All;
            self.visible.extend(0..quests.len());
        }
        if !self.visible.contains(&self.selected) {
            self.selected = self.visible.first().copied().unwrap_or_default();
        }
    }
    pub fn page(&self, size: usize) -> usize {
        self.visible
            .iter()
            .position(|i| *i == self.selected)
            .unwrap_or_default()
            / size
    }
}

/// Centre books sharing a station, keeping the entire row inside the viewport.
pub(crate) fn book_x(anchor: f32, width: f32, slot: usize, count: usize) -> f32 {
    let space = (width - 32.).max(0.);
    let span = (34. * (count - 1) as f32).min(space);
    let start = (anchor - span * 0.5).clamp(16., 16. + (space - span));
    start + span * slot as f32 / (count - 1).max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_targets_real_stations_and_prefers_recipe_routes() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../../../assets/definitions/gameplay.ron")).unwrap();
        let world: crate::content::WorldDefinition =
            ron::from_str(include_str!("../../../assets/definitions/world.ron")).unwrap();
        for (i, item) in game.items.iter().enumerate() {
            let (o, a) = Book::item_source(&game, &world, i)
                .unwrap_or_else(|| panic!("No station for {}", item.id));
            let obj = &world.objects[o];
            let action = &game.interactions[a];
            assert!(game.offers(obj, &action.id, |_| true));
            assert!(
                action.produces(&item.id)
                    || Book::quest_reward(action, &item.id)
                    || action.shop.iter().any(|s| s.item == item.id && s.buy > 0)
            );
            if item.id == "magpie_sash" {
                assert_eq!(obj.id, "kwan");
                assert_eq!(action.id, "finish_feathers");
            }
            if item.id == "paper_parasol" {
                assert_eq!(obj.id, "shade_bench");
                assert!(game.recipe_chain(&obj.id, &action.id).is_some());
            }
        }
    }
    #[test]
    fn shared_books_fan_out_and_stay_clickable_at_screen_edges() {
        assert_eq!(book_x(300., 600., 0, 1), 300.);
        for (anchor, expected) in [
            (300., [283., 317.]),
            (16., [16., 50.]),
            (584., [550., 584.]),
        ] {
            assert_eq!([0, 1].map(|slot| book_x(anchor, 600., slot, 2)), expected);
        }
        assert_eq!(book_x(40., 80., 3, 4), 64.);
    }

    #[test]
    fn saved_progress_survives_replays_and_filters_keep_content_indices() {
        let quests: Vec<QuestDefinition> = ron::from_str(
            r#"[
            (id:"one",name:"A",summary:""),
            (id:"two",name:"B",summary:""),
            (id:"three",name:"C",summary:"",repeatable:true),
            (id:"four",name:"D",summary:"")
        ]"#,
        )
        .unwrap();
        let mut state = PlayerGameState::default();
        state.quests.insert("one".into(), "completed".into());
        state.quests.insert("three".into(), "started".into());
        state.completions.insert("three".into(), 12);
        state.completions.insert("retired".into(), 1);
        assert_eq!(Filter::Completed.count(&state, &quests), 2);
        assert_eq!(Filter::Active.count(&state, &quests), 1);
        assert_eq!(Filter::New.count(&state, &quests), 2);
        let mut book = Book {
            filter: Filter::New,
            ..Default::default()
        };
        book.refresh(&state, &quests);
        assert_eq!(book.visible, [1, 3]);
        assert_eq!(book.selected, 1);
        book.selected = 3;
        assert_eq!(book.page(1), 1);
        state.quests.insert("four".into(), "started".into());
        book.refresh(&state, &quests);
        assert_eq!(book.selected, 1);
        state.quests.insert("two".into(), "started".into());
        book.refresh(&state, &quests);
        assert_eq!(book.filter, Filter::All);
        assert_eq!(book.selected, 1);
        book.view = View::Character;
        book.filter = Filter::Completed;
        book.focus(3);
        book.refresh(&state, &quests);
        assert_eq!(book.view, View::Quests);
        assert_eq!(book.selected, 3);
        assert_eq!(book.filter, Filter::All);
        assert_eq!(book.page(3), 1);
        book.refresh(&state, &[]);
        assert!(book.visible.is_empty());
    }
}
