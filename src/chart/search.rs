use crate::content::{GameAction, GameDefinitions, InteractionDefinition, Reply, WorldDefinition};
use bevy_math::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeMode {
    Bulk,
    RightClick,
    Dialogue,
}

#[derive(Debug, Clone)]
pub struct Price {
    pub item: String,
    pub name: String,
    pub buy: bool,
    pub unit: u32,
    pub mode: TradeMode,
}

// Only unconditional one-for-coins exchanges count as prices. A quest reward,
// production recipe or training payout is not a standing offer.
fn direct_price(def: &InteractionDefinition) -> Option<(&str, bool, u32)> {
    if def.requirement.is_some()
        || def.bout.is_some()
        || def.requires_active.is_some()
        || def.duration_ms != 0
        || def.recovery_ms != 0
    {
        return None;
    }
    let (mut cost, mut reward) = (None, None);
    for action in &def.actions {
        match action {
            GameAction::ConsumeItem { item_id, amount } if cost.is_none() => {
                cost = Some((item_id.as_str(), *amount))
            }
            GameAction::GiveItem { item_id, amount } if reward.is_none() => {
                reward = Some((item_id.as_str(), *amount))
            }
            GameAction::ShowMessage { .. } => (),
            _ => return None,
        }
    }
    match (cost?, reward?) {
        (("baht", price), (item, 1)) if item != "baht" && price > 0 => Some((item, true, price)),
        ((item, 1), ("baht", price)) if item != "baht" && price > 0 => Some((item, false, price)),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub struct Place {
    pub name: String,
    pub area: String,
    pub point: Vec2,
    pub object: Option<usize>,
    pub price: Option<Price>,
    terms: String,
}

fn words(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn index(world: &WorldDefinition, game: &GameDefinitions) -> Vec<Place> {
    let mut places = Vec::new();
    let city = |point: Vec2| {
        world
            .districts
            .iter()
            .filter(|d| d.city)
            .min_by(|a, b| {
                let distance = |entry| Vec2::from_array(entry).distance_squared(point);
                distance(a.entry).total_cmp(&distance(b.entry))
            })
            .map_or("Country Roads", |d| d.name.as_str())
    };
    for district in &world.districts {
        let point = Vec2::from_array(district.entry);
        places.push(Place {
            name: district.name.clone(),
            area: if district.city { "City" } else { city(point) }.into(),
            point,
            object: None,
            price: None,
            terms: String::new(),
        });
    }
    for (i, obj) in world.objects.iter().enumerate() {
        let Some(action) = &obj.interaction else {
            continue;
        };
        let point = Vec2::new(obj.position[0], obj.position[2]);
        let area = city(point);
        let prompts = game
            .interactions
            .iter()
            .filter(|d| d.id == *action || obj.alternatives.contains(&d.id))
            .map(|d| d.prompt.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        places.push(Place {
            name: obj.name.clone(),
            area: area.into(),
            point,
            object: Some(i),
            price: None,
            terms: prompts,
        });
        let mut add = |id: &str, buy: bool, unit: u32, mode: TradeMode| {
            let Some(item) = game.items.iter().find(|item| item.id == id) else {
                return;
            };
            places.push(Place {
                name: obj.name.clone(),
                area: area.into(),
                point,
                object: Some(i),
                terms: words(&item.name),
                price: Some(Price {
                    item: id.into(),
                    name: item.name.clone(),
                    buy,
                    unit,
                    mode,
                }),
            });
        };
        for def in game.menu_actions(obj, action) {
            for row in &def.shop {
                add(&row.item, true, row.buy, TradeMode::Bulk);
                add(&row.item, false, row.sell, TradeMode::Bulk);
            }
            if let Some((id, buy, unit)) = direct_price(def) {
                add(id, buy, unit, TradeMode::RightClick);
            }
            if let Some(dialogue) = &def.dialogue {
                for choice in &dialogue.choices {
                    if choice.when.is_none()
                        && let Reply::Act(action) = &choice.reply
                        && let Some((id, buy, unit)) = game
                            .interactions
                            .iter()
                            .find(|d| d.id == *action)
                            .and_then(direct_price)
                    {
                        add(id, buy, unit, TradeMode::Dialogue);
                    }
                }
            }
        }
        for quest in game
            .quests
            .iter()
            .filter(|q| q.start_at.as_ref() == Some(&obj.id))
        {
            places.push(Place {
                name: quest.name.clone(),
                area: format!("Quest · {area}"),
                point,
                object: Some(i),
                price: None,
                terms: obj.name.clone(),
            });
        }
    }
    for p in &mut places {
        p.terms = words(&format!("{} {} {}", p.name, p.area, p.terms));
    }
    places
}

// Keep every match reachable, even when several stations share the same name.
pub fn matches(places: &[Place], query: &str, here: Vec2) -> Vec<usize> {
    let query = words(query);
    let trading = match query.split_whitespace().next() {
        Some("buy") => Some(true),
        Some("sell") => Some(false),
        _ => None,
    };
    let mut results = Vec::new();
    for (i, p) in places.iter().enumerate() {
        if let Some(buy) = trading {
            if let Some(price) = &p.price
                && price.buy == buy
                && query
                    .split_whitespace()
                    .skip(1)
                    .all(|word| p.terms.contains(word))
            {
                let rank = if buy {
                    price.unit
                } else {
                    u32::MAX - price.unit
                };
                results.push((rank, p.point.distance_squared(here), i));
            }
            continue;
        }
        if p.price.is_some() || (query.is_empty() && p.object.is_some()) {
            continue;
        }
        if !query.split_whitespace().all(|word| p.terms.contains(word)) {
            continue;
        }
        let name = words(&p.name);
        let rank = if name == query {
            0
        } else if name.starts_with(&query) {
            1
        } else if name.contains(&query) {
            2
        } else {
            3
        };
        results.push((rank, p.point.distance_squared(here), i));
    }
    results.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    results.into_iter().map(|(_, _, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merchant_prices_include_direct_sales_and_dialogue_but_not_quest_rewards() {
        let world = ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let here = Vec2::new(0., 12.);
        let baskets = matches(&places, "SELL woven basket", here);
        let best = &places[baskets[0]];
        assert_eq!(best.name, "Canal Fisher");
        assert_eq!(best.price.as_ref().unwrap().mode, TradeMode::RightClick);
        assert_eq!(best.price.as_ref().unwrap().unit, 6);
        assert_eq!(
            places[*baskets.last().unwrap()]
                .price
                .as_ref()
                .unwrap()
                .unit,
            5
        );
        let prawns = matches(&places, "sell prawn", here);
        assert_eq!(places[prawns[0]].name, "Da’s Provisions");
        assert!(
            prawns
                .iter()
                .all(|&i| places[i].price.as_ref().unwrap().unit == 3)
        );
        let south = matches(&places, "buy river prawn", Vec2::new(3., 254.));
        assert_eq!(places[south[0]].name, "Mill Bend Supplies");
        assert_eq!(
            places[south[0]].price.as_ref().unwrap().mode,
            TradeMode::Bulk
        );
        assert!(
            matches(&places, "buy holy basil", here)
                .iter()
                .any(|&i| places[i].price.as_ref().unwrap().mode == TradeMode::Dialogue)
        );
        assert!(
            matches(&places, "buy holy basil", here)
                .iter()
                .any(|&i| places[i].name == "Fresh Limes")
        );
        assert!(matches(&places, "sell baht", here).is_empty());
        assert!(
            matches(&places, "Da’s Provisions", here)
                .iter()
                .all(|&i| places[i].price.is_none())
        );
    }

    #[test]
    fn search_resolves_content_and_sorts_by_relevance_then_distance() {
        let world = ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let here = Vec2::new(-512., -628.);
        let first = |q| &places[matches(&places, q, here)[0]];
        assert_eq!(first("CHIANG-mai").name, "Chiang Mai");
        assert_eq!(first("last ray").object, first("Mya").object);
        assert_eq!(first("last ray").name, "The Last Ray");
        assert_eq!(first("lotus chest").area, "Bagan");
        assert_eq!(first("hatyai chest").area, "Hatyai");
        assert_eq!(first("clay dig").name, "South Clay Bed");
        assert!(matches(&places, "xyzzy", here).is_empty());
        assert!(
            matches(&places, "", here)
                .iter()
                .all(|i| places[*i].object.is_none())
        );
        for q in &game.quests {
            if q.start_at.is_some() {
                assert!(
                    matches(&places, &q.name, here)
                        .iter()
                        .any(|i| places[*i].name == q.name),
                    "{}",
                    q.name
                );
            }
        }
    }
}
