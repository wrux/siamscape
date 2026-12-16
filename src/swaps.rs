// Session IDs address players. A token identifies one negotiation, a revision
// identifies the exact baskets and phase that a player agreed to.
use crate::{
    GameDefinitions, ServerMessage, ServerPlayer, SharedState,
    accounts::Store,
    protocol::{Basket, SWAP_SLOTS, SwapAction, SwapView},
    social,
};
use bevy_math::{Vec3, Vec3Swizzles};
use std::{collections::HashMap, sync::Mutex, time::Instant};

type Players = HashMap<u64, ServerPlayer>;

#[derive(Default)]
pub(crate) struct Book {
    next: u64,
    deals: Vec<Deal>,
}

struct Deal {
    ids: [u64; 2],
    token: u64,
    revision: u64,
    invited: bool,
    review: bool,
    offers: [Basket; 2],
    ready: [bool; 2],
    since: Instant,
}

fn eligible(players: &Players, [a, b]: [u64; 2]) -> bool {
    let (Some(x), Some(y)) = (players.get(&a), players.get(&b)) else {
        return false;
    };
    !x.account_id.is_empty()
        && !y.account_id.is_empty()
        && x.account_id != y.account_id
        && social::accepts_private(y, x)
        && Vec3::from_array(x.position)
            .xz()
            .distance(Vec3::from_array(y.position).xz())
            <= crate::protocol::TRADE_RANGE
}

pub(crate) fn can_trade(store: &Store, p: &ServerPlayer) -> bool {
    let Store::Accounts(db) = store else {
        return false;
    };
    db.query_row(
        "SELECT owner_hash NOT LIKE 'demo:%' FROM characters WHERE id=?",
        [&p.account_id],
        |r| r.get::<_, bool>(0),
    )
    .unwrap_or(false)
}

fn valid(p: &ServerPlayer, game: &GameDefinitions, item: &str, n: u32) -> bool {
    (item == "baht"
        || game
            .items
            .iter()
            .any(|i| i.id == item && i.market_price.is_some()))
        && n <= p
            .state
            .inventory
            .get(item)
            .copied()
            .unwrap_or_default()
            .saturating_sub(u32::from(p.state.worn.iter().any(|w| w == item)))
}

impl Deal {
    fn publish(&self, players: &mut Players, notice: &str) {
        for i in 0..2 {
            let peer = self.ids[1 - i];
            let name = players[&peer].name.clone();
            let view = SwapView {
                token: self.token,
                revision: self.revision,
                peer,
                name: name.clone(),
                incoming: self.invited && i == 1,
                waiting: self.invited && i == 0,
                review: self.review,
                mine: self.offers[i].clone(),
                theirs: self.offers[1 - i].clone(),
                ready: self.ready[i],
                peer_ready: self.ready[1 - i],
            };
            let text = if view.incoming {
                format!("{name} wants to trade.")
            } else {
                notice.into()
            };
            players
                .get_mut(&self.ids[i])
                .unwrap()
                .updates
                .push(ServerMessage::Swap {
                    view: Some(view),
                    notice: text,
                });
        }
    }

    fn end(&self, players: &mut Players, text: &str) {
        for id in self.ids {
            if let Some(p) = players.get_mut(&id) {
                p.updates.push(ServerMessage::Swap {
                    view: None,
                    notice: text.into(),
                });
            }
        }
    }

    fn settle(
        &self,
        players: &mut Players,
        game: &GameDefinitions,
        store: &mut Store,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pair = self.ids.map(|id| &players[&id]);
        for p in pair {
            if !can_trade(store, p)
                || p.session
                    .as_ref()
                    .is_some_and(|s| !store.session_valid(s).unwrap_or(false))
            {
                return Err("Trade unavailable".into());
            }
        }
        let mut next = pair.map(|p| p.state.clone());
        for i in 0..2 {
            for (item, &n) in &self.offers[i] {
                if !valid(pair[i], game, item, n) {
                    return Err("Pack changed".into());
                }
                crate::exchange::take(&mut next[i], item, n)?;
            }
        }
        let Store::Accounts(db) = store else {
            return Err("No accounts".into());
        };
        let tx = db.transaction()?;
        for i in 0..2 {
            for (item, &n) in &self.offers[1 - i] {
                crate::exchange::give(&mut next[i], item.clone(), n)?;
            }
            let state = &mut next[i];
            state.sync_pack(game);
            let peer = &pair[1 - i].name;
            for (basket, verb, preposition) in [
                (&self.offers[i], "Gave", "to"),
                (&self.offers[1 - i], "Received", "from"),
            ] {
                for (id, n) in basket {
                    let name = game
                        .items
                        .iter()
                        .find(|item| item.id == *id)
                        .map_or(id.as_str(), |item| item.name.as_str());
                    state
                        .journal
                        .push(format!("{verb} {name} x{n} {preposition} {peer}."));
                }
            }
            state
                .journal
                .drain(..state.journal.len().saturating_sub(32));
            if tx.execute("UPDATE characters SET progress=?,updated_at=CURRENT_TIMESTAMP WHERE id=? AND owner_hash NOT LIKE 'demo:%'",rusqlite::params![serde_json::to_string(state)?,pair[i].account_id])?!=1{
                return Err("Missing character".into());
            }
        }
        tx.commit()?;
        for (id, state) in self.ids.into_iter().zip(next) {
            let p = players.get_mut(&id).unwrap();
            p.state = state;
            p.queue_state(id);
        }
        Ok(())
    }
}

pub(crate) fn expire(world: &mut SharedState) {
    let players = &mut world.players;
    world.swaps.deals.retain(|d| {
        if !eligible(players, d.ids)
            || d.since.elapsed().as_secs() >= if d.invited { 30 } else { 120 }
        {
            d.end(players, "Trade expired or out of range.");
            false
        } else {
            true
        }
    });
}

pub(crate) fn leave(world: &mut SharedState, id: u64) {
    world.swaps.deals.retain(|d| {
        if d.ids.contains(&id) {
            d.end(&mut world.players, "Trade closed. Player left.");
            false
        } else {
            true
        }
    });
}

pub(crate) fn handle(
    world: &mut SharedState,
    id: u64,
    action: SwapAction,
    game: &GameDefinitions,
    store: &Mutex<Store>,
) {
    expire(world);
    let players = &mut world.players;
    let book = &mut world.swaps;
    let Some(actor) = players.get_mut(&id) else {
        return;
    };
    if actor.account_id.is_empty() {
        return;
    }
    if let SwapAction::Invite { player_id: peer } = action {
        if actor.last_trade.is_some_and(|t| t.elapsed().as_secs() < 3) {
            return;
        }
        actor.last_trade = Some(Instant::now());
        let ids = [id, peer];
        if !eligible(players, ids)
            || book
                .deals
                .iter()
                .any(|d| d.ids.iter().any(|p| ids.contains(p)))
        {
            players.get_mut(&id).unwrap().notice(
                None,
                "Trade unavailable. Stand nearby and check privacy or pending trades.".into(),
            );
            return;
        }
        let db = store.lock().unwrap();
        if !ids.iter().all(|i| can_trade(&db, &players[i])) {
            players
                .get_mut(&id)
                .unwrap()
                .notice(None, "Trading requires two regular game accounts.".into());
            return;
        }
        book.next += 1;
        let d = Deal {
            ids,
            token: book.next,
            revision: book.next,
            invited: true,
            review: false,
            offers: Default::default(),
            ready: [false; 2],
            since: Instant::now(),
        };
        d.publish(players, "");
        book.deals.push(d);
        return;
    }
    let Some(index) = book.deals.iter().position(|d| d.ids.contains(&id)) else {
        return;
    };
    let d = &mut book.deals[index];
    let i = usize::from(d.ids[1] == id);
    let mut notice = "";
    let confirmation = matches!(action, SwapAction::Confirm { .. });
    match action {
        SwapAction::Decline { token } if token == d.token => {
            book.deals
                .swap_remove(index)
                .end(players, "Trade declined.");
            return;
        }
        SwapAction::Set {
            revision,
            item,
            quantity,
        } if revision == d.revision && !d.invited && !d.review => {
            let offer = &mut d.offers[i];
            if quantity == offer.get(&item).copied().unwrap_or(0) {
                return;
            }
            if quantity == 0 {
                offer.remove(&item);
            } else if valid(actor, game, &item, quantity)
                && (offer.contains_key(&item) || offer.len() < SWAP_SLOTS)
            {
                offer.insert(item, quantity);
            } else {
                actor.notice(None, "Check your available items and trade slots.".into());
                return;
            }
            if d.ready.contains(&true) {
                notice = "Offer changed. Both players must accept again.";
            }
        }
        SwapAction::Accept { revision } | SwapAction::Confirm { revision }
            if revision == d.revision && d.review == confirmation =>
        {
            if d.invited {
                if i != 1 {
                    return;
                }
                d.invited = false;
                for who in d.ids {
                    let p = players.get_mut(&who).unwrap();
                    p.stop_following();
                    p.destination = None;
                    p.input = [0., 0.];
                    crate::actions::cancel(&mut world.work, who);
                }
            } else {
                if d.ready[i] || d.offers.iter().all(Basket::is_empty) {
                    return;
                }
                d.ready[i] = true;
                if !d.ready[1 - i] {
                    d.publish(players, "");
                    return;
                }
                if d.review {
                    let d = book.deals.swap_remove(index);
                    let text = match d.settle(players, game, &mut store.lock().unwrap()) {
                        Ok(()) => "Trade complete.",
                        Err(e) => {
                            eprintln!("Trade cancelled: {e}");
                            "Trade cancelled. Check both packs and sessions."
                        }
                    };
                    d.end(players, text);
                    return;
                }
                d.review = true;
            }
        }
        _ => return,
    }
    book.next += 1;
    d.revision = book.next;
    d.ready = [false; 2];
    d.since = Instant::now();
    d.publish(players, notice);
}
