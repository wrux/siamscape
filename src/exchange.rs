// A sale transfers a whole lot. The proceeds stay on its row until the seller collects them.
use crate::{
    accounts::Store,
    content::GameDefinitions,
    protocol::{MAX_LOT, MAX_OFFERS, MAX_PRICE, MarketChange, MarketOrder, Offer, PlayerGameState},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(crate) fn take(state: &mut PlayerGameState, item: &str, count: u32) -> Result<()> {
    let missing = if item == "baht" {
        "Not enough baht."
    } else {
        "Not enough items in your pack."
    };
    let amount = state.inventory.get_mut(item).ok_or(missing)?;
    *amount = amount.checked_sub(count).ok_or(missing)?;
    if *amount == 0 {
        state.inventory.remove(item);
    }
    Ok(())
}

pub(crate) fn give(state: &mut PlayerGameState, item: String, count: u32) -> Result<()> {
    let amount = state.inventory.entry(item).or_default();
    *amount = amount.checked_add(count).ok_or("Your pack is full.")?;
    Ok(())
}

pub struct Trade {
    pub offers: Vec<Offer>,
    pub notice: String,
    pub change: Option<MarketChange>,
    pub sale: Option<(String, Offer)>,
}

impl Trade {
    fn reply(db: &Connection, owner: i64, notice: String) -> Result<Self> {
        Ok(Self {
            offers: offers(db, owner)?,
            notice,
            change: None,
            sale: None,
        })
    }
}

pub fn uncollected(store: &Store, account: &str) -> Result<Vec<Offer>> {
    let Store::Accounts(db) = store else {
        return Ok(Vec::new());
    };
    let mut sql = db.prepare(
        "SELECT id,item,quantity,price FROM market_offers WHERE seller_id=? AND sold=1 ORDER BY id",
    )?;
    let rows = sql.query_map([account.parse::<i64>()?], |r| {
        Ok(Offer {
            id: r.get(0)?,
            item: r.get(1)?,
            quantity: r.get(2)?,
            price: r.get(3)?,
            mine: true,
            sold: true,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

fn perform(
    db: &Connection,
    game: &GameDefinitions,
    owner: i64,
    state: &mut PlayerGameState,
    order: MarketOrder,
) -> Result<(String, Option<(String, Offer)>)> {
    match order {
        MarketOrder::Browse => unreachable!(),
        MarketOrder::List {
            item,
            quantity,
            price,
        } => {
            if !(1..=MAX_LOT).contains(&quantity) || !(1..=MAX_PRICE).contains(&price) {
                return Err("Invalid quantity or price.".into());
            }
            let def = game
                .items
                .iter()
                .find(|it| it.id == item && it.market_price.is_some() && item != "baht")
                .ok_or("That item cannot be traded.")?;
            let count: i64 = db.query_row(
                "SELECT count(*) FROM market_offers WHERE seller_id=?",
                [owner],
                |row| row.get(0),
            )?;
            if count >= MAX_OFFERS as i64 {
                return Err("Collect or cancel an offer to free a slot.".into());
            }
            take(state, &item, quantity)?;
            db.execute(
                "INSERT INTO market_offers(seller_id,item,quantity,price) VALUES(?,?,?,?)",
                params![owner, item, quantity, price],
            )?;
            Ok((
                format!("Listed {} x{} for {} baht.", def.name, quantity, price),
                None,
            ))
        }
        MarketOrder::Buy { id } | MarketOrder::Collect { id } | MarketOrder::Cancel { id } => {
            let (seller, item, quantity, price, sold): (i64, String, u32, u32, bool) = db
                .query_row(
                    "SELECT seller_id,item,quantity,price,sold FROM market_offers WHERE id=?",
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?
                .ok_or("This offer is no longer available.")?;
            let name = game
                .items
                .iter()
                .find(|d| d.id == item)
                .map_or(item.as_str(), |d| d.name.as_str())
                .to_owned();
            if matches!(order, MarketOrder::Buy { .. }) {
                if sold || owner == seller {
                    return Err("That listing is unavailable.".into());
                }
                if !game
                    .items
                    .iter()
                    .any(|d| d.id == item && d.market_price.is_some())
                {
                    return Err("This item is no longer tradable.".into());
                }
                take(state, "baht", price)?;
                give(state, item.clone(), quantity)?;
                db.execute("UPDATE market_offers SET sold=1 WHERE id=?", [id])?;
                let sale = Offer {
                    id,
                    item,
                    quantity,
                    price,
                    mine: true,
                    sold: true,
                };
                return Ok((
                    format!("Bought {name} x{quantity} for {price} baht."),
                    Some((seller.to_string(), sale)),
                ));
            }
            if seller != owner || sold != matches!(order, MarketOrder::Collect { .. }) {
                return Err("Offer changed. Check your listings.".into());
            }
            db.execute("DELETE FROM market_offers WHERE id=?", [id])?;
            if sold {
                give(state, "baht".into(), price)?;
                Ok((
                    format!("Collected {price} baht for {name} x{quantity}."),
                    None,
                ))
            } else {
                give(state, item, quantity)?;
                Ok((format!("Returned {name} x{quantity} to your pack."), None))
            }
        }
    }
}

fn offers(db: &Connection, owner: i64) -> Result<Vec<Offer>> {
    let mut sql = db.prepare(
        "SELECT id,item,quantity,price,seller_id=?1,sold FROM market_offers
        WHERE seller_id=?1 OR sold=0 ORDER BY seller_id=?1 DESC,price,id",
    )?;
    let rows = sql.query_map([owner], |r| {
        Ok(Offer {
            id: r.get(0)?,
            item: r.get(1)?,
            quantity: r.get(2)?,
            price: r.get(3)?,
            mine: r.get(4)?,
            sold: r.get(5)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn trade(
    store: &mut Store,
    game: &GameDefinitions,
    account: &str,
    state: &mut PlayerGameState,
    order: MarketOrder,
) -> Result<Trade> {
    let Store::Accounts(db) = store else {
        return Err("Open the accounts preview to use player trading.".into());
    };
    let owner = account.parse::<i64>()?;
    if matches!(order, MarketOrder::Browse) {
        return Trade::reply(db, owner, String::new());
    }
    // Preview supplies must never enter the player economy.
    let demo: bool = db.query_row(
        "SELECT owner_hash LIKE 'demo:%' FROM characters WHERE id=?",
        [owner],
        |r| r.get(0),
    )?;
    if demo {
        return Trade::reply(
            db,
            owner,
            "Test characters can browse but cannot trade with players.".into(),
        );
    }
    let mut next = state.clone();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (notice, sale) = match perform(&tx, game, owner, &mut next, order.clone()) {
        Ok(value) => value,
        Err(err) => {
            tx.rollback()?;
            return Trade::reply(db, owner, err.to_string());
        }
    };
    next.sync_pack(game);
    next.journal.push(notice.clone());
    next.journal.drain(..next.journal.len().saturating_sub(32));
    let updated = tx.execute(
        "UPDATE characters SET progress=?,updated_at=CURRENT_TIMESTAMP WHERE id=?",
        params![serde_json::to_string(&next)?, owner],
    )?;
    if updated != 1 {
        return Err("Missing character.".into());
    }
    let rows = offers(&tx, owner)?;
    let change = match order {
        MarketOrder::List {
            item,
            quantity,
            price,
        } => Some(MarketChange::Listed {
            offer: Offer {
                id: tx.last_insert_rowid(),
                item,
                quantity,
                price,
                mine: false,
                sold: false,
            },
        }),
        MarketOrder::Buy { id } | MarketOrder::Cancel { id } => Some(MarketChange::Removed { id }),
        MarketOrder::Browse | MarketOrder::Collect { .. } => None,
    };
    tx.commit()?;
    *state = next;
    Ok(Trade {
        offers: rows,
        change,
        notice,
        sale,
    })
}
