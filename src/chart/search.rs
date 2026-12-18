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

pub const GROVES: Service = Service::Skill("woodcraft");

pub const KEY: [(Service, &str, &str); 7] = [
    (Service::Bank, "Banks", "ui/pack.png"),
    (Service::Shop, "Shops", "ui/baht.png"),
    (Service::Quest, "Quests", "ui/quests.png"),
    (Service::Skill("fishing"), "Fishing", "ui/fish.png"),
    (GROVES, "Groves", "ui/hud-tree.png"),
    (Service::Skill("mining"), "Mining", "ui/ore.png"),
    (Service::Skill("street_wok"), "Cooking", "ui/hud-pot.png"),
];

#[derive(Debug, Clone)]
pub struct Grove {
    group: usize,
    pub trees: usize,
    pub level: u8,
    pub tool: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Place {
    pub name: String,
    pub area: String,
    pub point: Vec2,
    pub object: Option<usize>,
    pub price: Option<Price>,
    pub grove: Option<Grove>,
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
            grove: None,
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
            grove: None,
            terms: String::new(),
            services: Vec::new(),
        });
    }
    for (i, obj) in world.objects.iter().enumerate() {
        let Some(action) = &obj.interaction else {
            continue;
        };
        let point = Vec2::new(obj.position[0], obj.position[2]);
        let nearest = city(point);
        // Keep city queries working even when a village is the more useful label.
        let mut areas = vec![nearest];
        for district in &world.districts {
            let [l, t, r, b] = district.bounds;
            if !district.city && bevy_math::Rect::new(l, t, r, b).contains(point) {
                areas.push(&district.name);
            }
        }
        let area = areas.get(1).copied().unwrap_or(nearest);
        let aliases = areas.join(" ");
        let mut prompts = game
            .interactions
            .iter()
            .filter(|d| d.id == *action || obj.alternatives.contains(&d.id))
            .map(|d| d.prompt.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let station = places.len();
        prompts.push(' ');
        prompts.push_str(&aliases);
        let mut services = Vec::new();
        let mut grove = None;
        for def in game.menu_actions(obj, action) {
            if def.storage {
                services.push(Service::Bank);
            }
            if def.market {
                services.push(Service::Shop);
            }
            let tool = def
                .tool
                .as_ref()
                .and_then(|id| game.items.iter().find(|i| &i.id == id));
            if let Some(item) = tool {
                prompts.push(' ');
                prompts.push_str(&item.name);
            }
            for action in &def.actions {
                let GameAction::GrantExperience { skill_id, amount } = action else {
                    continue;
                };
                if *amount == 0 {
                    continue;
                }
                if let Some(skill) = game.skills.iter().find(|s| s.id == *skill_id) {
                    prompts.push(' ');
                    prompts.push_str(&skill.name);
                }
                for (service, _, _) in KEY {
                    if !matches!(service, Service::Skill(id) if skill_id == id)
                        || services.contains(&service)
                    {
                        continue;
                    }
                    services.push(service);
                    if service == GROVES {
                        // Station groups are authored by the world generator. A
                        // lone bamboo plant is still a valid training location.
                        let others = world.alternatives_for(i);
                        grove = Some(Grove {
                            group: others.iter().copied().fold(i, usize::min),
                            trees: others.len() + 1,
                            level: def
                                .requirement
                                .as_ref()
                                .filter(|(id, _)| id == skill_id)
                                .map_or(1, |(_, level)| *level),
                            tool: tool.map(|item| item.name.clone()),
                        });
                    }
                }
            }
        }
        // The bank shortcut identifies its city, even inside a market district.
        let label = if services.contains(&Service::Bank) {
            nearest
        } else {
            area
        };
        places.push(Place {
            services,
            grove,
            name: obj.name.clone(),
            area: label.into(),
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
                grove: None,
                terms: format!("{} {aliases}", item.name),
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
                grove: None,
                terms: format!("{} {aliases}", obj.name),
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
    if service == GROVES {
        // Sort first so the ring lands on the nearest real tree in each stand.
        let mut seen = std::collections::HashSet::new();
        ids.retain(|&i| {
            places[i]
                .grove
                .as_ref()
                .is_none_or(|g| seen.insert(g.group))
        });
    }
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
    fn grove_key_picks_nearest_trunk_per_stand_but_search_keeps_all_trees() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let here = Vec2::new(-143., -512.);
        let trees = matches(&places, "Phrae Woodcutting hatchet", here);
        assert_eq!(trees.len(), 12);
        let first = &places[trees[0]];
        assert_eq!(first.area, "Phrae Crossroads");
        assert_eq!(first.name, "Golden Teak");
        assert_eq!(world.objects[first.object.unwrap()].id, "phrae_teak_0");
        let stand = first.grove.as_ref().unwrap();
        assert_eq!(
            (stand.trees, stand.level, stand.tool.as_deref()),
            (12, 5, Some("Hatchet"))
        );
        let list = nearby(&places, GROVES, here);
        assert_eq!(list[0], trees[0]);
        assert_eq!(list.iter().filter(|i| trees.contains(i)).count(), 1);
        for &tree in &trees {
            let other_side = nearby(&places, GROVES, places[tree].point);
            assert_eq!(other_side[0], tree);
        }
        let pass = Vec2::new(-186., -512.);
        let pines = nearby(&places, GROVES, pass);
        let pine = &places[pines[0]];
        assert_eq!(pine.name, "Khasi Pine");
        assert_eq!(pine.grove.as_ref().unwrap().trees, 3);
        assert_eq!(
            pines
                .iter()
                .filter(|&&i| places[i].area == "Khasi Pass")
                .count(),
            1
        );
        assert_eq!(
            matches(&places, "khasi pass pine", pass)
                .iter()
                .filter(|&&i| places[i].grove.is_some())
                .count(),
            3
        );

        let ridge = Vec2::new(-321., -640.);
        let shan = matches(&places, "Shan Ridge Khasi Pine", ridge);
        assert_eq!(shan.len(), 21);
        let mut stands: Vec<_> = nearby(&places, GROVES, ridge)
            .into_iter()
            .filter(|i| shan.contains(i))
            .map(|i| places[i].grove.as_ref().unwrap().trees)
            .collect();
        stands.sort_unstable();
        assert_eq!(stands, [5, 6, 10]);

        let bamboo = &places[nearby(&places, GROVES, Vec2::new(53.5, 24.))[0]];
        let stand = bamboo.grove.as_ref().unwrap();
        assert_eq!(bamboo.name, "Bamboo");
        assert_eq!((stand.level, stand.tool.as_deref()), (1, None));
    }

    #[test]
    fn district_terms_apply_to_stations_and_shop_quotes_alongside_city_names() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let game = ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let places = index(&world, &game);
        let here = Vec2::new(-94., 334.);
        let pots = matches(&places, "Shell Bay crab pot", here);
        assert_eq!(pots.len(), 2);
        assert!(pots.iter().all(|&i| places[i].area == "Shell Bay"));
        let quote = matches(&places, "sell shell bay pepper crab", here);
        assert_eq!(quote.len(), 1);
        assert_eq!(places[quote[0]].name, "Nok the Crab Cook");
        assert!(matches(&places, "sell hatyai pepper crab", here).contains(&quote[0]));
        let deposits = matches(&places, "shell bay mining", here);
        assert_eq!(deposits.len(), 3);
        assert!(
            deposits
                .iter()
                .all(|&i| places[i].name == "Iron Sand Deposit")
        );
        assert!(matches(&places, "phrae crab pot", here).is_empty());
    }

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
