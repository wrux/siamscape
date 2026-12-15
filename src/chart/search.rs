use crate::content::{GameDefinitions, WorldDefinition};
use bevy_math::Vec2;

#[derive(Debug, Clone)]
pub struct Place {
    pub name: String,
    pub area: String,
    pub point: Vec2,
    pub object: Option<usize>,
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
            terms: prompts,
        });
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
    let mut results = Vec::new();
    for (i, p) in places.iter().enumerate() {
        if query.is_empty() && p.object.is_some() {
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
