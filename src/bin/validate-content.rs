#![allow(dead_code)]

#[path = "../content.rs"]
mod content;
#[path = "../navigation.rs"]
mod navigation;

use content::{GameAction, GameDefinitions, PrefabDefinition, WorldDefinition, definitions_dir};
use std::{collections::HashSet, fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let base = definitions_dir();
    let game = match load::<GameDefinitions>(base.join("gameplay.ron")) {
        Ok(value) => value,
        Err(error) => return fail(error),
    };
    let world = match load::<WorldDefinition>(base.join("world.ron")) {
        Ok(value) => value,
        Err(error) => return fail(error),
    };
    let prefabs: Vec<PrefabDefinition> = match load(base.join("prefabs.ron")) {
        Ok(value) => value,
        Err(error) => return fail(error),
    };

    let prefab_ids: HashSet<_> = prefabs.iter().map(|item| item.id.as_str()).collect();
    let item_ids: HashSet<_> = game.items.iter().map(|item| item.id.as_str()).collect();
    let skill_ids: HashSet<_> = game.skills.iter().map(|item| item.id.as_str()).collect();
    let quest_ids: HashSet<_> = game.quests.iter().map(|item| item.id.as_str()).collect();
    let interaction_ids: HashSet<_> = game
        .interactions
        .iter()
        .map(|item| item.id.as_str())
        .collect();

    if has_duplicate(game.skills.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate skill ID.".into());
    }
    if has_duplicate(game.items.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate item ID.".into());
    }
    if has_duplicate(game.quests.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate quest ID.".into());
    }
    if has_duplicate(game.interactions.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate interaction ID.".into());
    }
    if has_duplicate(prefabs.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate prefab ID.".into());
    }
    if has_duplicate(world.objects.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate world object ID.".into());
    }

    let [l, t, r, b] = world.bounds;
    if l >= r
        || t >= b
        || world.blocked.iter().any(|&[x, z, u, v]| {
            ![x, z, u, v].iter().all(|n| n.is_finite())
                || x >= u
                || z >= v
                || x < l as f32
                || z < t as f32
                || u > r as f32
                || v > b as f32
        })
    {
        return fail("World bounds or blocked area invalid".into());
    }
    for h in &world.hills {
        if !(h.radius > h.summit && h.summit >= 0. && h.height > 0.)
            || ![h.radius, h.summit, h.height, h.center[0], h.center[1]]
                .iter()
                .all(|v| v.is_finite())
        {
            return fail("Invalid hill profile".into());
        }
    }
    if has_duplicate(world.districts.iter().map(|d| d.id.as_str())) {
        return fail("Duplicate district ID.".into());
    }
    for district in &world.districts {
        let [x, z] = district.entry;
        let [left, top, right, bottom] = district.bounds;
        if !navigation::walkable(&world, district.entry)
            || !(left..=right).contains(&x)
            || !(top..=bottom).contains(&z)
        {
            return fail(format!("Invalid district entry for {}", district.id));
        }
    }
    for icon in game
        .skills
        .iter()
        .filter_map(|s| s.icon.as_ref())
        .chain(game.items.iter().filter_map(|i| i.icon.as_ref()))
    {
        if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(icon)
            .is_file()
        {
            return fail(format!("Missing icon {icon}"));
        }
    }
    for prefab in &prefabs {
        for lamp in &prefab.lamps {
            if !lamp.position.iter().all(|n| n.is_finite())
                || !(0.01..=4.).contains(&lamp.size)
                || !(0.0..=500_000.).contains(&lamp.lumens)
            {
                return fail(format!("Invalid lamp for {}", prefab.id));
            }
        }
        let parts = prefab.character.iter().flat_map(|rig| rig.paths());
        for path in prefab
            .model
            .iter()
            .chain(prefab.depleted_model.iter())
            .chain(prefab.cutaway_model.iter())
            .chain(parts)
        {
            let asset = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(path);
            if !asset.is_file() {
                return fail(format!(
                    "Missing model for {} at {}",
                    prefab.id,
                    asset.display()
                ));
            }
        }
        if prefab.cutaway_model.is_some()
            && (prefab.model.is_none()
                || prefab.depleted_model.is_some()
                || prefab.sight_boxes.is_empty())
        {
            return fail(format!(
                "Cutaway for {} needs a single model and sight boxes",
                prefab.id
            ));
        }
        for bounds in prefab
            .sight_boxes
            .iter()
            .chain(prefab.cutaway_pick_box.iter())
        {
            if bounds.iter().any(|v| !v.is_finite()) || bounds[3..].iter().any(|&v| v <= 0.) {
                return fail(format!("Invalid camera obstruction for {}", prefab.id));
            }
        }
        if let Some(size) = prefab.pick_size
            && size.iter().any(|v| !v.is_finite() || *v <= 0.)
        {
            return fail(format!("Invalid picking dimensions for {}", prefab.id));
        }
    }
    for object in &world.objects {
        if let Err(error) = navigation::Patrol::new(&world, object) {
            return fail(error);
        }
        if object.patrol.is_some()
            && !prefabs
                .iter()
                .any(|p| p.id == object.prefab && p.character.is_some())
        {
            return fail(format!(
                "{} needs a character rig for its patrol",
                object.id
            ));
        }
        if !prefab_ids.contains(object.prefab.as_str()) {
            return fail(format!(
                "World object '{}' uses unknown prefab '{}'.",
                object.id, object.prefab
            ));
        }
        if !object.alternatives.is_empty() && object.interaction.is_none() {
            return fail(format!("{} needs a default action", object.id));
        }
        let actions = object.interaction.iter().chain(object.alternatives.iter());
        if has_duplicate(actions.clone().map(String::as_str)) {
            return fail(format!("{} repeats an action", object.id));
        }
        for id in actions {
            if !interaction_ids.contains(id.as_str()) {
                return fail(format!(
                    "World object '{}' uses unknown interaction '{}'.",
                    object.id, id
                ));
            }
        }
    }
    for item in &game.items {
        if item.run_energy.is_some_and(|v| !(1..=100).contains(&v)) {
            return fail(format!("Invalid run energy for {}", item.id));
        }
        if item.healing == Some(0) {
            return fail(format!("Invalid healing amount for {}", item.id));
        }
        if item
            .market_price
            .is_some_and(|price| item.id == "baht" || !(1..=9999).contains(&price))
        {
            return fail(format!("Invalid market price for {}", item.id));
        }
    }
    for interaction in &game.interactions {
        if interaction.motion != content::Motion::Reach && interaction.duration_ms == 0 {
            return fail(format!(
                "Work motion requires a timed action for {}",
                interaction.id
            ));
        }
        if let Some(talk) = &interaction.dialogue {
            if talk.speaker.trim().is_empty()
                || talk.text.trim().is_empty()
                || !(1..=5).contains(&talk.choices.len())
                || interaction.duration_ms != 0
                || interaction.market
                || interaction.bout.is_some()
                || interaction.requirement.is_some()
                || !interaction.actions.is_empty()
            {
                return fail(format!("Invalid conversation {}", interaction.id));
            }
            for choice in &talk.choices {
                if choice.label.trim().is_empty()
                    || choice.when.as_ref().is_some_and(|(id, state)| {
                        !quest_ids.contains(id.as_str())
                            || !matches!(state.as_str(), "new" | "started" | "completed")
                    })
                {
                    return fail(format!("Invalid choice in {}", interaction.id));
                }
                match &choice.reply {
                    content::Reply::Act(id)
                        if !game.interactions.iter().any(|d| {
                            d.id == *id && d.dialogue.is_none() && !d.market && d.bout.is_none()
                        }) =>
                    {
                        return fail(format!("Invalid reply action {id} in {}", interaction.id));
                    }
                    content::Reply::Ask(text) if text.trim().is_empty() => {
                        return fail(format!("Empty reply in {}", interaction.id));
                    }
                    _ => {}
                }
            }
        }
        if let Some((id, level)) = &interaction.requirement {
            if interaction.market || !skill_ids.contains(id.as_str()) || !(2..=99).contains(level) {
                return fail(format!("Invalid skill requirement for {}", interaction.id));
            }
        }
        if interaction.rounds != 0
            && (!interaction.repeatable()
                || world
                    .objects
                    .iter()
                    .any(|o| o.patrol.is_some() && game.offers(o, &interaction.id, |_| true)))
        {
            return fail(format!("Invalid gathering rounds for {}", interaction.id));
        }
        if interaction.resource.as_ref().is_some_and(|s| {
            s.is_empty() || (interaction.duration_ms == 0 && interaction.bout.is_none())
        }) {
            return fail(format!("Invalid shared resource for {}", interaction.id));
        }
        if interaction.market
            && (interaction.bout.is_some()
                || interaction.duration_ms != 0
                || !item_ids.contains("baht"))
        {
            return fail(format!("Invalid exchange interaction {}", interaction.id));
        }
        if let Some(rules) = &interaction.bout {
            if rules.health == 0
                || rules.pattern.is_empty()
                || rules.pattern.contains(&0)
                || !(400..=5000).contains(&rules.turn_ms)
                || interaction.duration_ms != 0
            {
                return fail(format!("Invalid sparring rules for {}", interaction.id));
            }
            if world.objects.iter().any(|o| {
                o.interaction
                    .iter()
                    .chain(o.alternatives.iter())
                    .any(|id| id == &interaction.id)
                    && (o.patrol.is_some() || o.collision_radius > 1.2)
            }) {
                return fail(format!(
                    "{} requires a stationary, reachable opponent",
                    interaction.id
                ));
            }
        }
        if interaction.recovery_ms > 0 && interaction.duration_ms == 0 && interaction.bout.is_none()
        {
            return fail(format!(
                "{} needs a duration before recovery",
                interaction.id
            ));
        }
        let mut pending: Vec<_> = interaction.actions.iter().collect();
        while let Some(action) = pending.pop() {
            if let GameAction::AdvanceQuest {
                quest_id,
                step_id,
                on_advance,
            } = action
            {
                if !game
                    .quests
                    .iter()
                    .any(|q| q.id == *quest_id && q.steps.iter().any(|s| s.id == *step_id))
                {
                    return fail(format!(
                        "{} references unknown step {quest_id}/{step_id}",
                        interaction.id
                    ));
                }
                pending.extend(on_advance);
            }
            if let GameAction::WearOutfit { prefab } = action {
                let id = prefab.as_deref().unwrap_or("player");
                if !prefabs.iter().any(|p| p.id == id && p.character.is_some()) {
                    return fail(format!("Outfit {id} needs a character rig"));
                }
            }
            if matches!(
                action,
                GameAction::GiveItem { amount: 0, .. } | GameAction::ConsumeItem { amount: 0, .. }
            ) {
                return fail(format!("{} has a zero item amount", interaction.id));
            }
            let missing = match action {
                GameAction::GiveItem { item_id, .. } | GameAction::ConsumeItem { item_id, .. }
                    if !item_ids.contains(item_id.as_str()) =>
                {
                    Some(("item", item_id))
                }
                GameAction::GrantExperience { skill_id, .. }
                    if !skill_ids.contains(skill_id.as_str()) =>
                {
                    Some(("skill", skill_id))
                }
                GameAction::StartQuest { quest_id } if !quest_ids.contains(quest_id.as_str()) => {
                    Some(("quest", quest_id))
                }
                _ => None,
            };
            if let Some((kind, id)) = missing {
                return fail(format!(
                    "Interaction '{}' refers to unknown {kind} '{id}'.",
                    interaction.id
                ));
            }
        }
    }
    for quest in &game.quests {
        if has_duplicate(quest.steps.iter().map(|step| step.id.as_str())) {
            return fail(format!("Quest '{}' has duplicate step IDs.", quest.id));
        }
    }

    println!(
        "Content OK: {} skills, {} items, {} quests, {} interactions, {} prefabs, {} placed objects.",
        game.skills.len(),
        game.items.len(),
        game.quests.len(),
        game.interactions.len(),
        prefabs.len(),
        world.objects.len()
    );
    ExitCode::SUCCESS
}

fn has_duplicate<'a>(values: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = HashSet::new();
    values.into_iter().any(|value| !seen.insert(value))
}

fn load<T: serde::de::DeserializeOwned>(path: PathBuf) -> Result<T, String> {
    let source =
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    ron::from_str(&source).map_err(|error| format!("{}: {error}", path.display()))
}

fn fail(error: String) -> ExitCode {
    eprintln!("Content error: {error}");
    ExitCode::FAILURE
}
