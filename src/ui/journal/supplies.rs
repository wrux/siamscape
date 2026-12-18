//! Plan one recipe or the current quest step. A withdrawal is only a suggestion.
//! The chest applies the normal server-checked transfer when the player clicks.
use super::{ContentDatabase, GameSession, Source};
use crate::content::{GameAction, InteractionDefinition, QuestSupply};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) struct Withdrawal {
    pub item: usize,
    pub quantity: u32,
}

impl Withdrawal {
    pub(in crate::ui) fn label(self, db: &ContentDatabase, verb: &str) -> String {
        let name = &db.game.items[self.item].name;
        match self.quantity {
            1 => format!("{verb} {name}"),
            n => format!("{verb} {n} x {name}"),
        }
    }
}

impl Source {
    pub(super) fn withdrawal(
        self,
        db: &ContentDatabase,
        session: &GameSession,
        action: usize,
    ) -> Option<Withdrawal> {
        let state = &session.state;
        if state.storage.is_empty() {
            return None;
        }
        let (chain, needs, method) = match self {
            Self::Training(..) => return None,
            Self::Recipe(o, a) => {
                let method = &db.game.interactions[a];
                let (output, chain) = db
                    .game
                    .recipe_chain(&db.world.objects[o].id, &method.id)?
                    .split_last()?;
                (chain, &output.needs, Some(method))
            }
            Self::Quest(i) => {
                let quest = &db.game.quests[i];
                if state.quests.get(&quest.id)?.as_str() != "started" {
                    return None;
                }
                let step = quest.steps.get(
                    state
                        .quest_steps
                        .get(&quest.id)
                        .copied()
                        .unwrap_or_default(),
                )?;
                if step.needs.is_empty() {
                    return None;
                }
                (quest.supplies.as_slice(), &step.needs, None)
            }
        };
        let mut demand = vec![0u64; chain.len()];
        add_inputs(chain, &mut demand, needs, method, 1);
        // Later products depend only on earlier ones. Reserve finished goods
        // first and combine shared inputs before subtracting the pack once.
        for (index, source) in chain.iter().enumerate().rev() {
            let id = &source.item;
            let missing = demand[index].saturating_sub(u64::from(
                state.inventory.get(id).copied().unwrap_or_default(),
            ));
            if missing == 0 {
                continue;
            }
            let stored = state.storage.get(id).copied().unwrap_or_default();
            if stored > 0 {
                return Some(Withdrawal {
                    item: db.game.items.iter().position(|item| item.id == *id)?,
                    quantity: missing.min(u64::from(stored)) as u32,
                });
            }
            if source.needs.is_empty() {
                continue;
            }
            let station = db.world.objects.iter().find(|o| o.id == source.at)?;
            let producer = &db.game.interactions[db.game.producer(station, source)?];
            let yield_per_round: u64 = producer
                .actions
                .iter()
                .filter_map(|a| match a {
                    GameAction::GiveItem { item_id, amount } if item_id == id => {
                        Some(u64::from(*amount))
                    }
                    _ => None,
                })
                .sum();
            add_inputs(
                &chain[..index],
                &mut demand[..index],
                &source.needs,
                Some(producer),
                missing.div_ceil(yield_per_round.max(1)),
            );
        }
        // Only fetch the tool for an actual production step. A stored product
        // can make the entire branch, including its loan, unnecessary.
        let tool = db.game.interactions[action].tool.as_ref()?;
        if state.storage.get(tool).copied().unwrap_or_default() == 0
            || db.game.packed_tool(state, tool).is_some()
        {
            return None;
        }
        Some(Withdrawal {
            item: db.game.items.iter().position(|i| i.id == *tool)?,
            quantity: 1,
        })
    }
}

fn add_inputs(
    chain: &[QuestSupply],
    demand: &mut [u64],
    needs: &[String],
    method: Option<&InteractionDefinition>,
    rounds: u64,
) {
    for id in needs {
        if let Some(i) = chain.iter().position(|source| source.item == *id) {
            let cost = method.map_or(1, |d| d.item_cost(id).max(1));
            demand[i] = demand[i].saturating_add(rounds.saturating_mul(cost));
        }
    }
}
