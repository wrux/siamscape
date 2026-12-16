//! Slot positions never confer ownership. Counts live only in inventory.
use crate::{
    content::{GameAction, GameDefinitions},
    protocol::{PlayerGameState, SlotMove},
};
use std::collections::HashSet;

pub const PAGE_SIZE: usize = 4 * 7;

// Match two distinct ingredients from the authored recipe. The UI can show
// locked methods too, while the server still validates the complete action.
impl GameDefinitions {
    pub fn recipes_for<'a>(&'a self, a: &'a str, b: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.interactions.iter().enumerate().filter_map(move |(index, def)| {
            let consumes = |item: &str| {
                def.actions.iter().any(|action| {
                    matches!(action, GameAction::ConsumeItem { item_id, amount: 1.. } if item_id == item)
                })
            };
            (a != b && def.spell_icon.is_none() && def.batch_recipe() && consumes(a) && consumes(b)).then_some(index)
        })
    }
}

impl GameDefinitions {
    pub fn equipment(&self, id: &str) -> Option<&crate::content::Equipment> {
        self.items.iter().find(|i| i.id == id)?.equipment.as_ref()
    }
}

impl crate::content::ItemDefinition {
    // A quick click must have one unambiguous action. Never bypass confirmation.
    pub fn supports_quick_use(&self) -> bool {
        !self.confirm_use && (self.equipment.is_some() ^ self.run_energy.is_some())
    }
}

impl PlayerGameState {
    pub fn set_quick_item(
        &mut self,
        game: &GameDefinitions,
        item_id: String,
        enabled: bool,
    ) -> bool {
        if !enabled {
            return self.quick_items.remove(&item_id);
        }
        self.inventory.get(&item_id).is_some_and(|&n| n > 0)
            && game
                .items
                .iter()
                .any(|i| i.id == item_id && i.supports_quick_use())
            && self.quick_items.insert(item_id)
    }

    pub fn trade(
        &self,
        game: &GameDefinitions,
        shop: &[crate::content::ShopItem],
        order: &crate::protocol::ShopOrder,
    ) -> Result<(Self, String), &'static str> {
        let id = order.item.as_str();
        let price = shop
            .iter()
            .find(|row| row.item == id && id != "baht")
            .ok_or("This shop doesn't trade that item.")?;
        let item = game
            .items
            .iter()
            .find(|i| i.id == id)
            .ok_or("Unknown item.")?;
        let unit = if order.buy { price.buy } else { price.sell };
        if unit == 0 || unit != order.unit_price {
            return Err("Price changed. Reopen the shop.");
        }
        let n = order.quantity;
        if !(1..=crate::protocol::MAX_LOT).contains(&n) {
            return Err("Choose between 1 and 99 items.");
        }
        let total = unit.checked_mul(n).ok_or("Order too large.")?;
        let (pay, cost, receive, amount, verb) = if order.buy {
            ("baht", total, id, n, "Bought")
        } else {
            (id, n, "baht", total, "Sold")
        };
        let count = |id: &str| self.inventory.get(id).copied().unwrap_or_default();
        let left = count(pay).checked_sub(cost).ok_or(if order.buy {
            "Not enough baht."
        } else {
            "Not enough items."
        })?;
        if left == 0 && self.worn.iter().any(|w| w == pay) {
            return Err("Take off worn gear before selling it.");
        }
        let new_count = count(receive)
            .checked_add(amount)
            .ok_or("That stack is full.")?;
        let mut next = self.clone();
        if left == 0 {
            next.inventory.remove(pay);
        } else {
            next.inventory.insert(pay.into(), left);
        }
        next.inventory.insert(receive.into(), new_count);
        next.sync_pack(game);
        Ok((
            next,
            format!("{verb} {n} x {} for {total} baht.", item.name),
        ))
    }

    // A legacy chest has quantities only. Preserve its catalogue order and
    // append new deposits in a deterministic order, including bulk deposits.
    pub fn chest_layout<'a>(&'a self, game: &'a GameDefinitions) -> Vec<&'a str> {
        let mut seen = HashSet::new();
        self.chest_slots
            .iter()
            .map(String::as_str)
            .filter(|id| game.items.iter().any(|i| i.id == *id))
            .chain(
                game.items
                    .iter()
                    .filter(|i| self.storage.contains_key(&i.id))
                    .map(|i| i.id.as_str()),
            )
            .filter(|id| seen.insert(*id))
            .collect()
    }

    // Prepare one whole character update so bulk transfers can never partially apply.
    pub fn transfer(
        &self,
        game: &GameDefinitions,
        order: &crate::protocol::StorageOrder,
    ) -> Result<(Self, String), &'static str> {
        use crate::protocol::StorageOrder::*;
        let mut next = self.clone();
        next.chest_slots = self
            .chest_layout(game)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let mut move_stack = |id: &str, quantity: u32, deposit: bool| {
            let item = game
                .items
                .iter()
                .find(|i| i.id == id)
                .ok_or("Unknown item.")?;
            if quantity == 0 {
                return Err("Choose a positive amount.");
            }
            let (from, to) = if deposit {
                (&mut next.inventory, &mut next.storage)
            } else {
                (&mut next.storage, &mut next.inventory)
            };
            let left = from
                .get(id)
                .and_then(|n| n.checked_sub(quantity))
                .ok_or("Not enough items.")?;
            let total = to
                .get(id)
                .copied()
                .unwrap_or_default()
                .checked_add(quantity)
                .ok_or("That stack is full.")?;
            if left == 0 {
                from.remove(id);
                if !deposit && !next.keep_slots {
                    next.chest_slots.retain(|key| key != id);
                }
            } else {
                from.insert(id.into(), left);
            }
            to.insert(id.into(), total);
            Ok(&item.name)
        };
        let notice = match order {
            Browse => return Err("Choose an item."),
            Deposit { item, quantity } => format!(
                "Stored {quantity} x {}.",
                move_stack(item, *quantity, true)?
            ),
            Withdraw { item, quantity } => format!(
                "Withdrew {quantity} x {}.",
                move_stack(item, *quantity, false)?
            ),
            KeepSlots { enabled } => {
                next.keep_slots = *enabled;
                if *enabled {
                    "Empty stacks will keep their places.".into()
                } else {
                    "New empty stacks will disappear. Click a faded icon to release it.".into()
                }
            }
            ReleaseSlot { item } => {
                if self.storage.contains_key(item) || !next.chest_slots.contains(item) {
                    return Err("That slot is no longer empty.");
                }
                next.chest_slots.retain(|key| key != item);
                "Released the empty slot.".into()
            }
            WithdrawSpare { item } => {
                let n = self.storage.get(item).copied().unwrap_or_default();
                if n < 2 {
                    return Err("Need at least two to leave one behind.");
                }
                let quantity = n - 1;
                format!(
                    "Withdrew {quantity} x {}. One remains.",
                    move_stack(item, quantity, false)?
                )
            }
            StoreSpare => {
                let mut stacks = 0;
                for (id, &n) in &self.inventory {
                    let amount = n.saturating_sub(u32::from(self.worn.contains(id)));
                    if amount > 0 {
                        move_stack(id, amount, true)?;
                        stacks += 1;
                    }
                }
                if stacks == 0 {
                    return Err("No spare items to store.");
                }
                format!("Stored {stacks} stacks. Worn gear stays with you.")
            }
        };
        if matches!(order, Deposit { .. } | StoreSpare) {
            next.chest_slots = next
                .chest_layout(game)
                .into_iter()
                .map(str::to_owned)
                .collect();
        }
        next.sync_pack(game);
        Ok((next, notice))
    }

    // Worn IDs reference owned stacks. Equipping never moves or copies items.
    pub fn set_worn(&mut self, game: &GameDefinitions, id: &str, worn: bool) -> bool {
        let Some(gear) = game.equipment(id) else {
            return false;
        };
        if !self.inventory.get(id).is_some_and(|n| *n > 0)
            || self.worn.iter().any(|v| v == id) == worn
        {
            return false;
        }
        self.worn
            .retain(|other| game.equipment(other).is_some_and(|e| e.slot != gear.slot));
        if worn {
            self.worn.push(id.to_string());
        }
        if self.opening_special && self.special_bonus(game) == 0 {
            self.opening_special = false;
        }
        true
    }

    pub fn pack_pages(&self) -> usize {
        self.pack_slots.len().div_ceil(PAGE_SIZE).max(1)
    }

    pub fn pack_id(&self, index: usize) -> Option<&str> {
        self.pack_slots.get(index)?.as_deref()
    }

    // Legacy profiles begin in definition order. Keep existing stacks in
    // place and fill gaps with newly acquired items, including trade results.
    pub fn sync_pack(&mut self, game: &GameDefinitions) {
        // Also runs on login, so legacy characters get credit for stored items.
        // A reserved chest slot or an unclaimed offer conveys no ownership.
        for id in self
            .inventory
            .iter()
            .chain(&self.storage)
            .filter_map(|(id, n)| (*n > 0).then_some(id))
        {
            if !self.collected.contains(id) && game.items.iter().any(|item| item.id == *id) {
                self.collected.insert(id.clone());
            }
        }
        let mut slots = HashSet::new();
        self.worn.retain(|id| {
            self.inventory.get(id).is_some_and(|n| *n > 0)
                && game.equipment(id).is_some_and(|e| slots.insert(e.slot))
        });
        if self.opening_special && self.special_bonus(game) == 0 {
            self.opening_special = false;
        }
        let mut missing: HashSet<&str> = game
            .items
            .iter()
            .filter(|i| self.inventory.get(&i.id).is_some_and(|n| *n > 0))
            .map(|i| i.id.as_str())
            .collect();
        self.pack_slots
            .truncate(game.items.len().div_ceil(PAGE_SIZE) * PAGE_SIZE);
        for slot in &mut self.pack_slots {
            if slot.as_deref().is_some_and(|id| !missing.remove(id)) {
                *slot = None;
            }
        }
        let mut holes = self.pack_slots.iter_mut().filter(|slot| slot.is_none());
        let mut new = game
            .items
            .iter()
            .filter(|i| missing.contains(i.id.as_str()));
        for hole in &mut holes {
            let Some(item) = new.next() else {
                break;
            };
            *hole = Some(item.id.clone());
        }
        self.pack_slots.extend(new.map(|i| Some(i.id.clone())));
        self.trim_pack();
    }

    fn trim_pack(&mut self) {
        while self.pack_slots.last().is_some_and(Option::is_none) {
            self.pack_slots.pop();
        }
    }

    pub fn move_item(&mut self, request: &SlotMove) -> bool {
        if !self.accepts_move(request) {
            return false;
        }
        request.reorder(&mut self.pack_slots);
        self.trim_pack();
        true
    }

    fn accepts_move(&self, request: &SlotMove) -> bool {
        // Both ends must still match the drag. A scheduled action may have
        // completed while the mouse button was held.
        request.from != request.to
            && request.to < self.pack_pages() * PAGE_SIZE
            && self.pack_id(request.from) == Some(request.item_id.as_str())
            && self.pack_id(request.to) == request.swap.as_deref()
    }
}

impl SlotMove {
    // The preview and server use the same permutation. Empty destinations
    // always mean a direct move so deliberately spaced groups stay intact.
    fn reorder(&self, slots: &mut Vec<Option<String>>) {
        if self.to >= slots.len() {
            slots.resize(self.to + 1, None);
        }
        if !self.insert || self.swap.is_none() {
            slots.swap(self.from, self.to);
        } else if self.from < self.to {
            slots[self.from..=self.to].rotate_left(1);
        } else {
            slots[self.to..=self.from].rotate_right(1);
        }
    }

    #[cfg(any(feature = "client", test))]
    pub fn preview(&self, state: &PlayerGameState) -> Option<Vec<Option<String>>> {
        if !state.accepts_move(self) {
            return None;
        }
        let mut slots = state.pack_slots.clone();
        self.reorder(&mut slots);
        Some(slots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> GameDefinitions {
        ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap()
    }
    #[test]
    fn quick_use_is_optional_owned_and_retained_across_stack_changes() {
        let mut game = game();
        let mut state = PlayerGameState::default();
        for id in ["baht", "sticky_rice", "basket", "balm"] {
            state.inventory.insert(id.into(), 1);
        }
        for id in ["unknown", "baht", "sticky_rice", "river_tea"] {
            assert!(!state.set_quick_item(&game, id.into(), true));
        }
        let balm = game.items.iter_mut().find(|i| i.id == "balm").unwrap();
        balm.confirm_use = true;
        assert!(!state.set_quick_item(&game, "balm".into(), true));
        let before = state.inventory.clone();
        assert!(state.set_quick_item(&game, "basket".into(), true));
        assert!(!state.set_quick_item(&game, "basket".into(), true));
        assert_eq!(state.inventory, before);
        assert!(state.worn.is_empty());
        state.inventory.remove("basket");
        state.sync_pack(&game);
        let mut saved: PlayerGameState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert!(saved.quick_items.contains("basket"));
        assert!(!saved.set_worn(&game, "basket", true));
        assert!(saved.set_quick_item(&game, "basket".into(), false));
        let old = serde_json::to_value(&saved).unwrap();
        assert!(old.get("quick_items").is_none());
        assert!(
            serde_json::from_value::<PlayerGameState>(old)
                .unwrap()
                .quick_items
                .is_empty()
        );
    }

    #[test]
    fn collection_remembers_sold_and_stored_items_across_saves() {
        let g = game();
        let mut state = PlayerGameState::default();
        state.inventory.insert("basket".into(), 1);
        state.storage.insert("red_clay".into(), 2);
        state.chest_slots.push("baht".into());
        state.sync_pack(&g);
        assert_eq!(state.collected.len(), 2);
        assert!(state.collected.contains("red_clay"));
        let stock = &g
            .interactions
            .iter()
            .find(|d| d.id == "market_supplies")
            .unwrap()
            .shop;
        let (sold, _) = state
            .trade(
                &g,
                stock,
                &crate::protocol::ShopOrder {
                    item: "basket".into(),
                    quantity: 1,
                    buy: false,
                    unit_price: 5,
                },
            )
            .unwrap();
        let loaded: PlayerGameState =
            serde_json::from_str(&serde_json::to_string(&sold).unwrap()).unwrap();
        assert!(!loaded.inventory.contains_key("basket"));
        assert!(loaded.collected.contains("basket"));
        assert!(loaded.collected.contains("baht"));
        assert_eq!(loaded.collected.len(), 3);
    }
    #[test]
    fn shop_trades_preserve_equipment_and_reject_overflow() {
        let g = game();
        let stock = &g
            .interactions
            .iter()
            .find(|d| d.id == "market_supplies")
            .unwrap()
            .shop;
        let mut state = PlayerGameState::default();
        state.inventory.insert("basket".into(), 2);
        state.inventory.insert("baht".into(), u32::MAX);
        state.sync_pack(&g);
        assert!(state.set_worn(&g, "basket", true));
        let mut order = crate::protocol::ShopOrder {
            item: "basket".into(),
            quantity: 1,
            buy: false,
            unit_price: 5,
        };
        assert!(state.trade(&g, stock, &order).is_err());
        assert_eq!(state.inventory["basket"], 2);
        state.inventory.remove("baht");
        let (after, _) = state.trade(&g, stock, &order).unwrap();
        assert_eq!(after.inventory["baht"], 5);
        assert_eq!(after.inventory["basket"], 1);
        assert!(after.worn.contains(&order.item));
        assert!(after.trade(&g, stock, &order).is_err());
        order.quantity = 0;
        assert!(state.trade(&g, stock, &order).is_err());
    }

    #[test]
    fn chest_slots_preserve_legacy_order_and_never_grant_items() {
        use crate::protocol::StorageOrder::*;
        let g = game();
        let mut old = PlayerGameState::default();
        old.storage.insert("baht".into(), 1);
        old.storage.insert("balm".into(), 3);
        assert_eq!(old.chest_layout(&g), ["balm", "baht"]);
        let (mut s, _) = old.transfer(&g, &KeepSlots { enabled: true }).unwrap();
        let take = Withdraw {
            item: "balm".into(),
            quantity: 3,
        };
        (s, _) = s.transfer(&g, &take).unwrap();
        assert_eq!(s.chest_slots, ["balm", "baht"]);
        assert!(!s.storage.contains_key("balm"));
        assert!(s.transfer(&g, &take).is_err());
        (s, _) = s.transfer(&g, &KeepSlots { enabled: false }).unwrap();
        assert_eq!(s.chest_slots, ["balm", "baht"]);
        (s, _) = s.transfer(&g, &StoreSpare).unwrap();
        assert_eq!(s.chest_slots, ["balm", "baht"]);
        assert_eq!(s.storage, old.storage);
        assert!(
            s.transfer(
                &g,
                &ReleaseSlot {
                    item: "balm".into()
                }
            )
            .is_err()
        );
        (s, _) = s.transfer(&g, &take).unwrap();
        assert_eq!(s.chest_slots, ["baht"]);
        s.chest_slots.extend(["baht".into(), "unknown".into()]);
        assert_eq!(s.chest_layout(&g), ["baht"]);
    }

    #[test]
    fn storage_transfers_are_checked_and_atomic() {
        use crate::protocol::StorageOrder::*;
        let g = game();
        let mut s = PlayerGameState::default();
        s.inventory.insert("basket".into(), 2);
        s.inventory.insert("baht".into(), 10);
        s.storage.insert("basket".into(), u32::MAX);
        s.sync_pack(&g);
        for order in [
            StoreSpare,
            Deposit {
                item: "basket".into(),
                quantity: 1,
            },
            Deposit {
                item: "baht".into(),
                quantity: 0,
            },
            Withdraw {
                item: "basket".into(),
                quantity: u32::MAX,
            },
            Deposit {
                item: "unknown".into(),
                quantity: 1,
            },
        ] {
            assert!(s.transfer(&g, &order).is_err());
        }
        assert_eq!(s.inventory["baht"], 10);
        assert_eq!(s.storage.len(), 1);
        s.storage.clear();
        let (stored, _) = s.transfer(&g, &StoreSpare).unwrap();
        assert!(stored.inventory.is_empty() && stored.pack_slots.is_empty());
        let (taken, _) = stored
            .transfer(
                &g,
                &Withdraw {
                    item: "basket".into(),
                    quantity: 2,
                },
            )
            .unwrap();
        assert_eq!(taken.pack_id(0), Some("basket"));
        assert_eq!(taken.inventory["basket"], 2);
        assert!(!taken.storage.contains_key("basket"));
        assert_eq!(taken.storage["baht"], 10);
    }

    #[test]
    fn worn_stacks_keep_their_slots_and_clear_on_last_use() {
        let mut g = game();
        let mut s = PlayerGameState::default();
        s.inventory.insert("basket".into(), 2);
        s.inventory.insert("baht".into(), 1);
        s.sync_pack(&g);
        let slots = s.pack_slots.clone();
        assert!(!s.set_worn(&g, "baht", true));
        assert!(!s.set_worn(&g, "river_sash", true));
        assert!(s.set_worn(&g, "basket", true));
        assert!(!s.set_worn(&g, "basket", true));
        assert_eq!(s.pack_slots, slots);
        let sell = g
            .interactions
            .iter()
            .find(|d| d.id == "sell_basket")
            .unwrap();
        assert!(crate::actions::apply_interaction(&mut s, &g, sell));
        assert_eq!(s.worn, ["basket"]);
        assert!(crate::actions::apply_interaction(&mut s, &g, sell));
        assert!(s.worn.is_empty());
        let mut other = g.items.iter().find(|i| i.id == "basket").unwrap().clone();
        other.id = "another".into();
        g.items.push(other);
        s.inventory.insert("basket".into(), 1);
        s.inventory.insert("another".into(), 1);
        assert!(s.set_worn(&g, "basket", true));
        assert!(s.set_worn(&g, "another", true));
        assert!(!s.set_worn(&g, "basket", false));
        assert_eq!(s.worn, ["another"]);
        s.worn
            .extend(["basket".into(), "baht".into(), "removed_item".into()]);
        s.sync_pack(&g);
        assert_eq!(s.worn, ["another"]);
    }

    #[test]
    fn ingredient_pairs_find_all_matching_workshops_in_both_orders() {
        let g = game();
        let find = |a: &str, b: &str| {
            g.recipes_for(a, b)
                .map(|i| g.interactions[i].id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(find("holy_basil", "river_prawn"), ["prawn_wok"]);
        assert_eq!(find("river_prawn", "holy_basil"), ["prawn_wok"]);
        assert_eq!(find("coconut_milk", "river_prawn"), ["simmer_curry"]);
        assert_eq!(find("bamboo", "sticky_rice"), ["roast_rice"]);
        assert_eq!(
            find("saa_paper", "bamboo"),
            ["bind_kite", "paint_parasol", "fold_lantern"]
        );
        assert!(find("saa_paper", "river_prawn").is_empty());
        assert!(find("bamboo", "bamboo").is_empty());
    }

    #[test]
    fn stable_slots_restore_legacy_saves_and_reject_stale_moves() {
        let mut s = PlayerGameState::default();
        let g = game();
        s.inventory.insert("baht".into(), 7);
        s.inventory.insert("balm".into(), 2);
        s.sync_pack(&g);
        assert_eq!(s.pack_id(0), Some("balm"));
        let mut request = SlotMove {
            from: 0,
            to: 19,
            item_id: "balm".into(),
            swap: None,
            insert: false,
        };
        assert!(s.move_item(&request));
        assert!(!s.move_item(&request));
        s.inventory.insert("bamboo".into(), 1);
        s.sync_pack(&g);
        assert_eq!(s.pack_id(0), Some("bamboo"));
        assert_eq!(s.pack_id(1), Some("baht"));
        request.from = 19;
        request.to = 1;
        assert!(!s.move_item(&request));
        request.swap = Some("baht".into());
        assert!(s.move_item(&request));
        assert_eq!(s.pack_id(1), Some("balm"));
        assert_eq!(s.pack_id(19), Some("baht"));
        assert_eq!(s.inventory["baht"], 7);
        request.from = 19;
        request.item_id = "baht".into();
        request.swap = None;
        request.to = 28;
        assert!(!s.move_item(&request));
        request.to = 27;
        assert!(s.move_item(&request));
        s.sync_pack(&g);
        assert_eq!(s.pack_id(27), Some("baht"));
        request.from = 27;
        request.to = usize::MAX;
        assert!(!s.move_item(&request));
        s.pack_slots[0] = Some("baht".into());
        s.pack_slots[5] = Some("missing".into());
        s.sync_pack(&g);
        assert_eq!(s.pack_slots.iter().flatten().count(), 3);
        assert_eq!(s.pack_id(2), Some("bamboo"));
    }

    #[test]
    fn insert_matches_preview_across_pages_and_rejects_stale_targets() {
        let mut s = PlayerGameState::default();
        let g = game();
        // Keep the destination on page two empty as the catalogue grows.
        for item in g.items.iter().take(31) {
            s.inventory.insert(item.id.clone(), 3);
        }
        s.sync_pack(&g);
        let original = s.clone();
        let mut req = SlotMove {
            from: 29,
            to: 26,
            item_id: s.pack_id(29).unwrap().into(),
            swap: s.pack_slots[26].clone(),
            insert: true,
        };
        let expected = req.preview(&s).unwrap();
        assert_eq!(s.pack_slots, original.pack_slots);
        assert!(s.move_item(&req));
        assert_eq!(s.pack_slots, expected);
        assert_eq!(s.pack_id(26), original.pack_id(29));
        assert_eq!(&s.pack_slots[27..30], &original.pack_slots[26..29]);
        assert!(!s.move_item(&req));
        req.from = 26;
        req.to = 29;
        assert!(req.preview(&s).is_none());
        assert!(!s.move_item(&req));
        req.swap = s.pack_slots[29].clone();
        assert!(s.move_item(&req));
        assert_eq!(s.pack_slots, original.pack_slots);
        req.from = 29;
        req.to = 42;
        req.swap = None;
        assert!(s.move_item(&req));
        assert_eq!(s.pack_id(42), original.pack_id(29));
        assert_eq!(s.pack_id(29), None);
        assert_eq!(s.pack_id(30), original.pack_id(30));
        assert_eq!(s.inventory, original.inventory);
    }

    #[test]
    fn overflow_pages_shrink_only_after_the_last_stack_is_removed() {
        let mut g = game();
        let mut s = PlayerGameState::default();
        g.items.truncate(1);
        for i in 1..57 {
            let mut item = g.items[0].clone();
            item.id = format!("test{i}");
            g.items.push(item);
        }
        for item in &g.items {
            s.inventory.insert(item.id.clone(), 1);
        }
        s.sync_pack(&g);
        assert_eq!(s.pack_pages(), 3);
        assert_eq!(s.pack_id(56), Some("test56"));
        s.inventory.remove("test1");
        s.sync_pack(&g);
        assert_eq!(s.pack_pages(), 3);
        assert!(s.move_item(&SlotMove {
            from: 56,
            to: 1,
            item_id: "test56".into(),
            swap: None,
            insert: false,
        }));
        assert_eq!(s.pack_pages(), 2);
        assert_eq!(s.pack_id(1), Some("test56"));
        assert_eq!(s.inventory.len(), 56);
    }
}
