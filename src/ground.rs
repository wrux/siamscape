//! Short-lived world items. A transfer is visible only after the character
//! write succeeds under the world lock. No account identifiers go on the wire.
use crate::{
    GameDefinitions, ServerMessage, ServerPlayer, SharedState, WorldDefinition,
    accounts::Store,
    navigation,
    protocol::{
        DROP_SECONDS, GroundAction, GroundItem, PICKUP_REACH, PRIVATE_SECONDS, PlayerGameState,
    },
};
use bevy_math::{Vec2, Vec3, Vec3Swizzles};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

const GROUND_RANGE: f32 = 24.;

#[derive(Default)]
pub(crate) struct View {
    pub sharing: bool,
    visible: Vec<(u64, bool)>,
    last: Option<Instant>,
}

struct Pile {
    item: GroundItem,
    owner: String,
    created: Instant,
    shareable: bool,
}

impl Pile {
    fn visible(&self, viewer: &str, sharing: bool, at: Vec2, now: Instant) -> Option<bool> {
        let age = now.saturating_duration_since(self.created).as_secs();
        if age >= DROP_SECONDS
            || at.distance_squared(self.item.position.into()) > GROUND_RANGE * GROUND_RANGE
        {
            return None;
        }
        let public = self.shareable && age >= PRIVATE_SECONDS;
        (viewer == self.owner || (public && sharing)).then_some(public)
    }
}

#[derive(Default)]
pub(crate) struct Field {
    piles: Vec<Pile>,
    next: u64,
}

// Keep private drops out of the shared cell snapshot. Only send changes,
// including the final empty view after a teleport or the last pickup.
pub(crate) fn publish(state: &mut SharedState, now: Instant) {
    let piles = &mut state.ground.piles;
    piles.retain(|p| now.saturating_duration_since(p.created).as_secs() < DROP_SECONDS);
    for player in state.players.values_mut() {
        if player.account_id.is_empty() {
            continue;
        }
        let here = Vec3::from_array(player.position).xz();
        let view = &mut player.ground;
        let visible = || {
            piles.iter().filter_map(|p| {
                p.visible(&player.account_id, view.sharing, here, now)
                    .map(|public| (p, public))
            })
        };
        if visible()
            .map(|(p, b)| (p.item.id, b))
            .eq(view.visible.iter().copied())
        {
            continue;
        }
        let items = visible()
            .map(|(p, public)| GroundItem {
                public,
                ..p.item.clone()
            })
            .collect::<Vec<_>>();
        view.visible = items.iter().map(|i| (i.id, i.public)).collect();
        player.updates.push(ServerMessage::Ground { items });
    }
}

enum Change {
    Add(Pile),
    Remove(usize),
}

impl Field {
    pub(crate) fn handle(
        &mut self,
        player: &mut ServerPlayer,
        actor: u64,
        action: GroundAction,
        world: &WorldDefinition,
        game: &GameDefinitions,
        store: &Mutex<Store>,
    ) {
        let now = Instant::now();
        if player
            .ground
            .last
            .is_some_and(|last| now.duration_since(last) < Duration::from_millis(175))
        {
            return;
        }
        player.ground.last = Some(now);
        let mut next = player.state.clone();
        let result = self
            .prepare(
                &mut next,
                &player.account_id,
                player.ground.sharing,
                Vec3::from_array(player.position).xz(),
                action,
                world,
                game,
                now,
            )
            .and_then(|change| {
                next.sync_pack(game);
                next.journal.drain(..next.journal.len().saturating_sub(32));
                store
                    .lock()
                    .unwrap()
                    .save(&player.account_id, &next, player.checkpoint())
                    .map_err(|err| {
                        eprintln!("Ground item save failed: {err}");
                        "Could not save. No items moved."
                    })?;
                Ok(change)
            });
        match result {
            Ok(change) => {
                match change {
                    Change::Add(pile) => {
                        self.next = pile.item.id;
                        self.piles.push(pile);
                    }
                    Change::Remove(index) => {
                        self.piles.remove(index);
                        player.stop_following();
                        player.destination = None;
                        player.input = [0., 0.];
                    }
                }
                player.state = next;
                player.unsaved = false;
            }
            Err(message) => player.state.journal.push(message.into()),
        }
        let trim = player.state.journal.len().saturating_sub(32);
        player.state.journal.drain(..trim);
        player.queue_state(actor);
    }

    fn prepare(
        &self,
        state: &mut PlayerGameState,
        owner: &str,
        sharing: bool,
        here: Vec2,
        action: GroundAction,
        world: &WorldDefinition,
        game: &GameDefinitions,
        now: Instant,
    ) -> Result<Change, &'static str> {
        match action {
            GroundAction::Drop {
                slot,
                item,
                expected,
                quantity,
            } => {
                let def = game
                    .items
                    .iter()
                    .find(|d| {
                        d.id == item && !d.loan && (d.market_price.is_some() || d.id == "baht")
                    })
                    .ok_or("You cannot drop that item.")?;
                if quantity == 0
                    || state.pack_id(slot) != Some(&item)
                    || state.inventory.get(&item) != Some(&expected)
                {
                    return Err("Your pack changed. Choose the item again.");
                }
                let left = expected.checked_sub(quantity).ok_or("Not enough items.")?;
                if left == 0 && state.worn.contains(&item) {
                    return Err("Remove worn gear before dropping it.");
                }
                if self.piles.len() >= 256
                    || self.piles.iter().filter(|p| p.owner == owner).count() >= 12
                {
                    return Err("Too many items on the ground. Pick some up first.");
                }
                if left == 0 {
                    state.inventory.remove(&item);
                } else {
                    state.inventory.insert(item.clone(), left);
                }
                let notice = if sharing {
                    format!("Public in {PRIVATE_SECONDS}s.")
                } else {
                    "Only you can take it.".into()
                };
                state.journal.push(format!(
                    "Dropped {} x{quantity}. {notice} Expires in {DROP_SECONDS}s.",
                    def.name
                ));
                Ok(Change::Add(Pile {
                    item: GroundItem {
                        id: self.next + 1,
                        item,
                        quantity,
                        position: here.into(),
                        public: false,
                    },
                    owner: owner.into(),
                    created: now,
                    shareable: sharing,
                }))
            }
            GroundAction::Take { id } => {
                let (index, pile) = self
                    .piles
                    .iter()
                    .enumerate()
                    .find(|(_, p)| {
                        p.item.id == id && p.visible(owner, sharing, here, now).is_some()
                    })
                    .ok_or("That item is no longer here.")?;
                let item = &pile.item;
                let goal = Vec2::from_array(item.position);
                if here.distance(goal) > PICKUP_REACH || !navigation::clear(world, here, goal) {
                    return Err("Move closer to pick that up.");
                }
                let def = game
                    .items
                    .iter()
                    .find(|d| d.id == item.item)
                    .ok_or("Unknown item.")?;
                let count = state.inventory.entry(item.item.clone()).or_default();
                *count = count
                    .checked_add(item.quantity)
                    .ok_or("That stack is full.")?;
                state
                    .journal
                    .push(format!("You pick up {} x{}.", def.name, item.quantity));
                Ok(Change::Remove(index))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rice() -> Pile {
        Pile {
            item: GroundItem {
                id: 1,
                item: "sticky_rice".into(),
                quantity: 2,
                position: [-128., -320.],
                public: false,
            },
            owner: "farmer".into(),
            created: Instant::now(),
            shareable: true,
        }
    }

    #[test]
    fn privacy_expiry_and_demo_isolation() {
        let mut p = rice();
        let here = Vec2::from_array(p.item.position);
        let at = |seconds| p.created + Duration::from_secs(seconds);
        assert_eq!(p.visible("farmer", true, here, at(19)), Some(false));
        assert_eq!(p.visible("other", true, here, at(19)), None);
        assert_eq!(p.visible("other", true, here, at(20)), Some(true));
        assert_eq!(p.visible("demo", false, here, at(20)), None);
        assert_eq!(
            p.visible("farmer", true, here + Vec2::X * 25., at(30)),
            None
        );
        assert_eq!(p.visible("other", true, here, at(119)), Some(true));
        assert_eq!(p.visible("farmer", true, here, at(120)), None);
        p.shareable = false;
        assert_eq!(p.visible("other", true, here, at(60)), None);
        assert_eq!(p.visible("farmer", false, here, at(60)), Some(false));
    }

    #[test]
    fn invalid_transfers_preserve_pack_and_pile() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let world: WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let field = Field {
            piles: vec![rice()],
            next: 1,
        };
        let mut state = PlayerGameState::default();
        let gear = game
            .items
            .iter()
            .find(|i| i.equipment.is_some() && i.market_price.is_some() && !i.loan)
            .unwrap();
        state.inventory.insert(gear.id.clone(), 1);
        state.inventory.insert("hatchet".into(), 1);
        state.inventory.insert("sticky_rice".into(), u32::MAX);
        state.worn.push(gear.id.clone());
        state.sync_pack(&game);
        let before = state.inventory.clone();
        let here = Vec2::new(-128., -320.);
        let attempt = |s: &mut PlayerGameState, action| {
            field.prepare(
                s,
                "farmer",
                true,
                here,
                action,
                &world,
                &game,
                Instant::now(),
            )
        };
        for (id, reason) in [
            (gear.id.as_str(), "Remove worn"),
            ("hatchet", "You cannot drop"),
        ] {
            let slot = state
                .pack_slots
                .iter()
                .position(|i| i.as_deref() == Some(id))
                .unwrap();
            let err = attempt(
                &mut state,
                GroundAction::Drop {
                    slot,
                    item: id.into(),
                    expected: 1,
                    quantity: 1,
                },
            )
            .err()
            .unwrap();
            assert!(err.starts_with(reason), "{err}");
        }
        assert_eq!(
            attempt(&mut state, GroundAction::Take { id: 1 }).err(),
            Some("That stack is full.")
        );
        assert_eq!(state.inventory, before);
        assert_eq!(field.piles.len(), 1);
    }
}
