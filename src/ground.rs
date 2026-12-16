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
use bevy_math::{IVec2, Vec2, Vec3, Vec3Swizzles};
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

const GROUND_RANGE: f32 = 24.;
const CELL: f32 = GROUND_RANGE * 2.;
const MAX_LOCAL: usize = 256;
const MAX_OWNER: usize = 12;

fn cell(at: Vec2) -> IVec2 {
    (at / CELL).floor().as_ivec2()
}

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
    cells: HashMap<IVec2, Vec<Pile>>,
    counts: HashMap<String, usize>,
    next: u64,
    next_expiry: Option<Instant>,
}

// Keep private drops out of the shared cell snapshot. Only send changes,
// including the final empty view after a teleport or the last pickup.
pub(crate) fn publish(state: &mut SharedState, now: Instant) {
    let field = &mut state.ground;
    field.expire(now);
    for player in state.players.values_mut() {
        if player.account_id.is_empty() {
            continue;
        }
        let here = Vec3::from_array(player.position).xz();
        if let Some(items) = field.refresh(&mut player.ground, &player.account_id, here, now) {
            player.updates.push(ServerMessage::Ground { items });
        }
    }
}

enum Change {
    Add(Pile),
    Remove(IVec2, usize),
}

fn release(counts: &mut HashMap<String, usize>, owner: &str) {
    let count = counts
        .get_mut(owner)
        .expect("live ground pile has an owner");
    *count -= 1;
    if *count == 0 {
        counts.remove(owner);
    }
}

impl Field {
    // At most four cells for a viewer. Row-major traversal and stable removal
    // keep the comparison order independent of the hash map and viewer motion.
    fn candidates(&self, here: Vec2, radius: f32) -> impl Iterator<Item = (IVec2, usize, &Pile)> {
        let min = cell(here - Vec2::splat(radius));
        let max = cell(here + Vec2::splat(radius));
        (min.y..=max.y).flat_map(move |z| {
            (min.x..=max.x).flat_map(move |x| {
                let key = IVec2::new(x, z);
                self.cells
                    .get(&key)
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(move |(i, pile)| (key, i, pile))
            })
        })
    }

    fn refresh(
        &self,
        view: &mut View,
        owner: &str,
        here: Vec2,
        now: Instant,
    ) -> Option<Vec<GroundItem>> {
        if self.cells.is_empty() && view.visible.is_empty() {
            return None;
        }
        let visible = || {
            self.candidates(here, GROUND_RANGE)
                .filter_map(|(_, _, pile)| {
                    pile.visible(owner, view.sharing, here, now)
                        .map(|public| (pile, public))
                })
        };
        if visible()
            .map(|(p, b)| (p.item.id, b))
            .eq(view.visible.iter().copied())
        {
            return None;
        }
        view.visible.clear();
        let mut items = Vec::new();
        for (pile, public) in visible() {
            view.visible.push((pile.item.id, public));
            items.push(GroundItem {
                public,
                ..pile.item.clone()
            });
        }
        // Ground overlays put the newest drop first even across cell boundaries.
        items.sort_unstable_by_key(|item| item.id);
        Some(items)
    }

    fn expire(&mut self, now: Instant) {
        // A pickup may leave an early wakeup, but cannot delay expiration.
        if self.next_expiry.is_none_or(|deadline| now < deadline) {
            return;
        }
        self.next_expiry = None;
        self.cells.retain(|_, piles| {
            piles.retain(|pile| {
                let deadline = pile.created + Duration::from_secs(DROP_SECONDS);
                if now < deadline {
                    self.next_expiry = Some(self.next_expiry.map_or(deadline, |t| t.min(deadline)));
                    return true;
                }
                release(&mut self.counts, &pile.owner);
                false
            });
            !piles.is_empty()
        });
    }

    fn has_room(&self, owner: &str, here: Vec2) -> bool {
        // Any two piles in one view are at most two viewing radii apart.
        // Bound each packet without letting one crowded city fill the world.
        self.counts.get(owner).copied().unwrap_or(0) < MAX_OWNER
            && self
                .candidates(here, 2. * GROUND_RANGE)
                .filter(|(_, _, p)| {
                    here.distance_squared(p.item.position.into()) <= (2. * GROUND_RANGE).powi(2)
                })
                .take(MAX_LOCAL)
                .count()
                < MAX_LOCAL
    }

    // Only commit after the matching character write succeeds under the world lock.
    fn commit(&mut self, change: Change) {
        match change {
            Change::Add(pile) => {
                self.next = pile.item.id;
                // Drops are committed in creation order under the world lock.
                self.next_expiry
                    .get_or_insert(pile.created + Duration::from_secs(DROP_SECONDS));
                *self.counts.entry(pile.owner.clone()).or_default() += 1;
                self.cells
                    .entry(cell(pile.item.position.into()))
                    .or_default()
                    .push(pile);
            }
            Change::Remove(key, index) => {
                let piles = self.cells.get_mut(&key).unwrap();
                let pile = piles.remove(index);
                release(&mut self.counts, &pile.owner);
                if piles.is_empty() {
                    self.cells.remove(&key);
                }
            }
        }
    }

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
                if matches!(change, Change::Remove(..)) {
                    player.stop_following();
                    player.destination = None;
                    player.input = [0., 0.];
                }
                self.commit(change);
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
                if !self.has_room(owner, here) {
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
                let (key, index, pile) = self
                    .candidates(here, GROUND_RANGE)
                    .find(|(_, _, p)| {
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
                Ok(Change::Remove(key, index))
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

    fn place(field: &mut Field, at: Vec2, owner: &str, now: Instant) {
        assert!(field.has_room(owner, at));
        let mut pile = rice();
        pile.created = now;
        pile.owner = owner.into();
        pile.item.position = at.into();
        pile.item.id = field.next + 1;
        field.commit(Change::Add(pile));
    }

    #[test]
    fn adjacent_cells_keep_drop_order_privacy_and_removal_across_negative_coordinates() {
        let now = Instant::now();
        let mut field = Field::default();
        let here = Vec2::splat(-CELL);
        for offset in [
            Vec2::ONE,
            -Vec2::ONE,
            Vec2::X * GROUND_RANGE,
            -Vec2::X * GROUND_RANGE,
        ] {
            place(&mut field, here + offset, "farmer", now);
        }
        place(
            &mut field,
            here + Vec2::Y * (GROUND_RANGE + 0.1),
            "farmer",
            now,
        );
        let mut view = View {
            sharing: true,
            ..Default::default()
        };
        assert!(field.refresh(&mut view, "visitor", here, now).is_none());
        let public = now + Duration::from_secs(PRIVATE_SECONDS);
        let items = field.refresh(&mut view, "visitor", here, public).unwrap();
        assert_eq!(items.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert!(items.iter().all(|p| p.public));
        assert!(field.refresh(&mut view, "visitor", here, public).is_none());
        assert_eq!(
            field.refresh(&mut view, "visitor", Vec2::splat(900.), public),
            Some(vec![])
        );
        field.refresh(&mut view, "visitor", here, public).unwrap();
        field.expire(now + Duration::from_secs(DROP_SECONDS));
        assert!(field.cells.is_empty() && field.counts.is_empty());
        assert_eq!(
            field.refresh(&mut view, "visitor", here, public),
            Some(vec![])
        );
        assert!(field.refresh(&mut view, "visitor", here, public).is_none());
    }

    #[test]
    fn crowded_areas_are_independent_but_personal_allowances_follow_travel() {
        let now = Instant::now();
        let mut field = Field::default();
        let market = Vec2::new(-0.1, -0.1);
        let grove = Vec2::new(-278., -384.);
        for i in 0..MAX_LOCAL {
            place(&mut field, market, &format!("guest{}", i / MAX_OWNER), now);
        }
        assert!(!field.has_room("new", market + Vec2::X * 47.));
        assert!(!field.has_room("guest0", grove));
        assert_eq!(field.candidates(grove, GROUND_RANGE).count(), 0);
        place(&mut field, grove, "new", now + Duration::from_secs(30));
        field.commit(Change::Remove(cell(market), 0));
        assert!(field.has_room("guest0", grove));
        assert!(field.has_room("guest0", market));
        field.expire(now + Duration::from_secs(DROP_SECONDS));
        assert_eq!(field.cells.len(), 1);
        assert_eq!(field.counts, HashMap::from([("new".into(), 1)]));
    }

    #[test]
    fn invalid_transfers_preserve_pack_and_pile() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let world: WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let mut field = Field::default();
        field.commit(Change::Add(rice()));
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
        assert_eq!(field.counts["farmer"], 1);
    }
}
