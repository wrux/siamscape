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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Bank,
    Shop,
    Quest,
    Skill(&'static str),
}

pub const KEY: [(Service, &str, &str); 6] = [
    (Service::Bank, "Banks", "ui/pack.png"),
    (Service::Shop, "Shops", "ui/baht.png"),
    (Service::Quest, "Quests", "ui/quests.png"),
    (Service::Skill("fishing"), "Fishing", "ui/fish.png"),
    (Service::Skill("mining"), "Mining", "ui/ore.png"),
    (Service::Skill("street_wok"), "Cooking", "ui/hud-pot.png"),
];

#[derive(Debug, Clone)]
pub struct Place {
    pub name: String,
    pub area: String,
    pub point: Vec2,
    pub object: Option<usize>,
    pub price: Option<Price>,
    terms: String,
    services: Vec<Service>,
}

impl Place {
    // One-shot group coordinates stay out of the public search index.
    pub fn meeting(name: String, point: Vec2) -> Self {
        Self {
            name,
            point,
            area: String::new(),
            object: None,
            price: None,
            terms: String::new(),
            services: Vec::new(),
        }
    }
}

fn words(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn nearest_city(world: &WorldDefinition, point: Vec2) -> &str {
    world
        .districts
        .iter()
        .filter(|d| d.city)
        .min_by(|a, b| {
            let distance = |entry| Vec2::from_array(entry).distance_squared(point);
            distance(a.entry).total_cmp(&distance(b.entry))
        })
        .map_or("Country Roads", |d| d.name.as_str())
}

pub fn index(world: &WorldDefinition, game: &GameDefinitions) -> Vec<Place> {
    let mut places = Vec::new();
    let city = |point| nearest_city(world, point);
    for district in &world.districts {
        let point = Vec2::from_array(district.entry);
        places.push(Place {
            name: district.name.clone(),
            area: if district.city { "City" } else { city(point) }.into(),
            point,
            object: None,
            price: None,
            terms: String::new(),
            services: Vec::new(),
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
        let station = places.len();
        let mut services = Vec::new();
        for def in game.menu_actions(obj, action) {
            if def.storage {
                services.push(Service::Bank);
            }
            if def.market {
                services.push(Service::Shop);
            }
            for (service, _, _) in KEY {
                if let Service::Skill(id) = service
                    && def.actions.iter().any(|a|matches!(a,GameAction::GrantExperience{skill_id,amount} if skill_id==id && *amount>0))
                    && !services.contains(&service) {
                    services.push(service);
                }
            }
        }
        places.push(Place {
            services,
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
                services: Vec::new(),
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
        // Prices may include many different goods at the same counter.
        if places.len() > station + 1 && !places[station].services.contains(&Service::Shop) {
            places[station].services.push(Service::Shop);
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
                services: vec![Service::Quest],
            });
        }
    }
    for p in &mut places {
        p.terms = words(&format!("{} {} {}", p.name, p.area, p.terms));
    }
    places
}

/// A stationary attendant inside a counter can repeat its dialogue. Keep
/// both search results, but show the counter once on the map and in the key.
pub fn shared_counters(world: &WorldDefinition, game: &GameDefinitions) -> Vec<Option<usize>> {
    let counters: Vec<_> = world
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.interaction.is_some() && o.collision_radius > 0. && o.patrol.is_none())
        .collect();
    world
        .objects
        .iter()
        .map(|resident| {
            let action = resident.interaction.as_ref()?;
            if resident.patrol.is_some()
                || resident.collision_radius > 0.
                || game
                    .quests
                    .iter()
                    .any(|q| q.start_at.as_ref() == Some(&resident.id))
            {
                return None;
            }
            counters.iter().find_map(|&(i, counter)| {
                let dx = resident.position[0] - counter.position[0];
                let dz = resident.position[2] - counter.position[2];
                if dx * dx + dz * dz > counter.collision_radius.powi(2) {
                    return None;
                }
                let shared = std::iter::once(action)
                    .chain(&resident.alternatives)
                    .all(|id| {
                        game.menu_actions(counter, counter.interaction.as_ref().unwrap())
                            .any(|def| &def.id == id)
                    });
                shared.then_some(i)
            })
        })
        .collect()
}

/// Collapse aliases (quest titles and price rows) into one symbol per station.
/// The active key overrides this default when browsing a particular service.
pub fn symbols(places: &[Place], count: usize) -> Vec<Option<Service>> {
    let mut result = vec![None; count];
    for place in places {
        if let Some(i) = place.object {
            for &service in &place.services {
                let rank = |s| match s {
                    Service::Bank => 0,
                    Service::Quest => 1,
                    Service::Shop => 2,
                    Service::Skill(_) => 3,
                };
                if result[i].is_none_or(|old| rank(service) < rank(old)) {
                    result[i] = Some(service);
                }
            }
        }
    }
    result
}

pub fn nearby(places: &[Place], service: Service, here: Vec2) -> Vec<usize> {
    let mut ids: Vec<_> = (0..places.len())
        .filter(|&i| places[i].services.contains(&service))
        .collect();
    ids.sort_by(|&a, &b| {
        places[a]
            .point
            .distance_squared(here)
            .total_cmp(&places[b].point.distance_squared(here))
    });
    ids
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
    fn map_key_finds_nearest_services_without_duplicate_price_rows() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        for (service, _, _) in KEY {
            let ids = nearby(&places, service, Vec2::ZERO);
            assert!(!ids.is_empty(), "{service:?}");
            assert!(
                ids.windows(2)
                    .all(|pair| places[pair[0]].point.length_squared()
                        <= places[pair[1]].point.length_squared())
            );
            assert!(
                ids.iter()
                    .all(|&i| places[i].object.is_some() && places[i].price.is_none())
            );
            if service != Service::Quest {
                let unique = ids
                    .iter()
                    .map(|&i| places[i].object)
                    .collect::<std::collections::HashSet<_>>();
                assert_eq!(ids.len(), unique.len());
            }
            if service == Service::Bank {
                assert_eq!(ids.len(), world.districts.iter().filter(|d| d.city).count());
            }
        }
        let trap = nearby(&places, Service::Skill("fishing"), Vec2::new(34.4, 9.))[0];
        assert_eq!(world.objects[places[trap].object.unwrap()].id, "trap_1");
    }

    #[test]
    fn attendants_share_counters_without_losing_named_results() {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let dao = world
            .objects
            .iter()
            .position(|o| o.id == "keeper_07")
            .unwrap();
        let counters = shared_counters(&world, &game);
        assert_eq!(world.objects[counters[dao].unwrap()].id, "stall_07");
        assert_eq!(
            places[matches(&places, "Dao", Vec2::ZERO)[0]].object,
            Some(dao)
        );
        for (i, o) in world.objects.iter().enumerate() {
            if o.patrol.is_some() || o.id == "mae_som" {
                assert!(counters[i].is_none());
            }
        }
        world.objects[dao]
            .alternatives
            .push("unique_dialogue".into());
        assert!(shared_counters(&world, &game)[dao].is_none());
    }

    #[test]
    fn map_symbols_resolve_aliases_and_cover_every_key() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let icons = symbols(&places, world.objects.len());
        for (service, _, _) in KEY {
            assert!(icons.contains(&Some(service)), "{service:?}");
        }
        for p in &places {
            if let Some(i) = p.object {
                if !p.services.is_empty() {
                    assert!(icons[i].is_some());
                }
                if p.services.contains(&Service::Bank) {
                    assert_eq!(icons[i], Some(Service::Bank));
                }
            }
        }
        let mut reversed = places;
        reversed.reverse();
        assert_eq!(symbols(&reversed, world.objects.len()), icons);
    }

    #[test]
    fn city_arrivals_share_distinct_local_banks() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let mut banks = std::collections::HashSet::new();
        for city in world.districts.iter().filter(|d| d.city) {
            let first = nearby(&places, Service::Bank, Vec2::from_array(city.entry))[0];
            let place = &places[first];
            assert_eq!(place.area, city.name);
            assert!(banks.insert(place.object.unwrap()));
        }
    }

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
