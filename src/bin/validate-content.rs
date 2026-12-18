#![allow(dead_code)]

#[cfg(test)]
#[path = "../chart.rs"]
mod chart;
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
    let mut world = match load::<WorldDefinition>(base.join("world.ron")) {
        Ok(value) => value,
        Err(error) => return fail(error),
    };
    let prefabs: Vec<PrefabDefinition> = match load(base.join("prefabs.ron")) {
        Ok(value) => value,
        Err(error) => return fail(error),
    };

    world.locate_residents(&prefabs);
    let prefab_ids: HashSet<_> = prefabs.iter().map(|item| item.id.as_str()).collect();
    let item_ids: HashSet<_> = game.items.iter().map(|item| item.id.as_str()).collect();
    let skill_ids: HashSet<_> = game.skills.iter().map(|item| item.id.as_str()).collect();
    let quest_ids: HashSet<_> = game.quests.iter().map(|item| item.id.as_str()).collect();
    let interaction_ids: HashSet<_> = game
        .interactions
        .iter()
        .map(|item| item.id.as_str())
        .collect();

    if has_duplicate(game.music.iter().map(|s| s.title.as_str()))
        || !game.music.iter().any(|s| s.stamp.is_none())
    {
        return fail("Music needs unique titles and a starter track".into());
    }
    for song in &game.music {
        if song.title.trim().is_empty()
            || !base.parent().unwrap().join(&song.icon).is_file()
            || !song.file.ends_with(".ogg")
            || !base.parent().unwrap().join(&song.file).is_file()
            || song
                .stamp
                .as_ref()
                .is_some_and(|id| !game.diary.iter().any(|d| &d.action == id))
        {
            return fail(format!("Invalid music track {}", song.title));
        }
    }
    if !skill_ids.contains("prayer")
        || game
            .prayers
            .first()
            .is_none_or(|p| p.level != 1 || p.cost != 1)
        || has_duplicate(game.prayers.iter().map(|p| p.id.as_str()))
    {
        return fail("Prayers need unique IDs and a one-charge level 1 default.".into());
    }
    for p in &game.prayers {
        use content::PrayerEffect::*;
        if p.id.trim().is_empty()
            || p.name.trim().is_empty()
            || !(1..=99).contains(&p.level)
            || !(1..=2 + (u16::from(p.level) - 1) / 2).contains(&p.cost)
            || matches!(p.effect, Ward(0) | Focus(0) | Mend(0))
        {
            return fail(format!("Invalid prayer {}", p.id));
        }
    }
    if !skill_ids.contains("sak_yant")
        || has_duplicate(game.combat_spells.iter().map(|s| s.id.as_str()))
        || game.combat_spells.iter().any(|s| {
            s.id.trim().is_empty()
                || s.name.trim().is_empty()
                || !(1..=99).contains(&s.level)
                || s.power == 0
        })
    {
        return fail("Invalid combat spell ID, name, level or power.".into());
    }
    if !game.combat.iter().any(|c| c.id == "unarmed")
        || has_duplicate(game.combat.iter().map(|c| c.id.as_str()))
    {
        return fail("Combat categories require unique IDs and an unarmed default.".into());
    }
    for c in &game.combat {
        if c.power_skill
            .as_ref()
            .is_some_and(|id| !skill_ids.contains(id.as_str()))
            || !(1..=4).contains(&c.styles.len())
            || has_duplicate(c.styles.iter().map(|s| s.id.as_str()))
            || c.styles
                .iter()
                .any(|s| has_duplicate(s.skills()) || s.skills().any(|id| !skill_ids.contains(id)))
        {
            return fail(format!("Invalid fighting styles for {}", c.id));
        }
    }
    if has_duplicate(game.skills.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate skill ID.".into());
    }
    if has_duplicate(game.items.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate item ID.".into());
    }
    if has_duplicate(game.quests.iter().map(|item| item.id.as_str())) {
        return fail("Duplicate quest ID.".into());
    }
    let mut rewards = HashSet::new();
    for kind in game.quests.iter().filter_map(|q| q.emote) {
        if matches!(
            kind,
            content::Emote::Wai | content::Emote::Wave | content::Emote::Cheer
        ) || !rewards.insert(kind)
        {
            return fail(format!(
                "Invalid or duplicate quest gesture: {}",
                kind.name()
            ));
        }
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

    if let Err(reason) = world.validate_stations() {
        return fail(reason);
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
    if let Err(error) = validate_station_heights(&world) {
        return fail(error);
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
        .chain(
            game.combat
                .iter()
                .flat_map(|c| &c.styles)
                .filter_map(|s| s.icon.as_ref()),
        )
        .chain(game.prayers.iter().map(|p| &p.icon))
        .chain(game.combat_spells.iter().map(|s| &s.icon))
        .chain(
            game.interactions
                .iter()
                .filter_map(|d| d.spell_icon.as_ref()),
        )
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
        if let Some(h) = &prefab.hoist
            && (prefab.model.is_none()
                || prefab.depleted_model.is_none()
                || !h.pivot.iter().all(|x| x.is_finite())
                || ![h.length, h.rest, h.raised, h.return_seconds]
                    .iter()
                    .all(|x| x.is_finite())
                || h.length <= 0.
                || h.return_seconds <= 0.)
        {
            return fail(format!("Invalid hoist on {}", prefab.id));
        }
        if !prefab.recovery_lamps.is_empty()
            && (prefab.model.is_none() || prefab.depleted_model.is_none())
        {
            return fail(format!(
                "Recovery lamps on {} need both resource models",
                prefab.id
            ));
        }
        let moving = prefab
            .idle_parts
            .iter()
            .chain(&prefab.recovery_parts)
            .flat_map(|p| &p.lamps);
        for lamp in prefab
            .lamps
            .iter()
            .chain(&prefab.recovery_lamps)
            .chain(moving)
        {
            if !lamp
                .position
                .iter()
                .chain(&lamp.reflection_offset)
                .all(|n| n.is_finite())
                || !(0.01..=4.).contains(&lamp.size)
                || !(0.0..=500_000.).contains(&lamp.lumens)
            {
                return fail(format!("Invalid lamp for {}", prefab.id));
            }
        }
        if let Some(stock) = &prefab.stock
            && (prefab.depleted_model.is_some()
                || stock.full == stock.empty
                || !game
                    .interactions
                    .iter()
                    .any(|d| d.resource.as_ref() == Some(&stock.resource) && d.recovery_ms > 0))
        {
            return fail(format!("Invalid stock for {}", prefab.id));
        }
        if prefab.recovery_parts.iter().any(|p| p.duelist)
            || prefab.idle_parts.iter().any(|p| {
                p.duelist
                    && (p.spin_axis.is_some()
                        || p.tether.is_some()
                        || prefab.depleted_model.is_none())
            })
        {
            return fail(format!(
                "{} needs a free-moving idle duelist and a resting model",
                prefab.id
            ));
        }
        if (!prefab.idle_parts.is_empty() || !prefab.recovery_parts.is_empty())
            && (prefab.model.is_none()
                || prefab.character.is_some()
                || prefab.cutaway_model.is_some()
                || (!prefab.recovery_parts.is_empty() && prefab.depleted_model.is_none())
                || prefab.idle_parts.iter().any(|p| p.travel.is_some())
                || prefab.recovery_parts.iter().any(|p| {
                    p.travel.is_some_and(|delta| {
                        p.tether.is_some() || !bevy_math::Vec3::from_array(delta).is_finite()
                    })
                })
                || prefab
                    .idle_parts
                    .iter()
                    .chain(&prefab.recovery_parts)
                    .any(|p| {
                        !p.period.is_finite()
                            || p.period <= 0.
                            || p.tether
                                .as_ref()
                                .is_some_and(|t| !t.valid() || p.spin_axis.is_some())
                            || p.spin_axis.is_some_and(|axis| {
                                p.radians != [0.; 3]
                                    || !bevy_math::Vec3::from_array(axis).is_normalized()
                            })
                            || p.pivot.iter().chain(&p.radians).any(|v| !v.is_finite())
                    }))
        {
            return fail(format!("Invalid idle parts for {}", prefab.id));
        }
        let parts = prefab.character.iter().flat_map(|rig| rig.paths());
        for path in prefab
            .model
            .iter()
            .chain(
                prefab
                    .idle_parts
                    .iter()
                    .chain(&prefab.recovery_parts)
                    .flat_map(|p| {
                        std::iter::once(&p.model).chain(p.tether.iter().map(|t| &t.line))
                    }),
            )
            .chain(prefab.depleted_model.iter())
            .chain(
                prefab
                    .hoist
                    .iter()
                    .flat_map(|h| [&h.arm, &h.load, &h.cargo]),
            )
            .chain(prefab.cutaway_model.iter())
            .chain(prefab.stock.iter().flat_map(|s| [&s.full, &s.empty]))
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
        if uses_full_pick_area_when_lowered(prefab, &world) {
            eprintln!(
                "Warning: interactive cutaway '{}' still uses the full model's click area. Check cutaway_pick_box for hidden geometry.",
                prefab.id
            );
        }
        if prefab.cutaway_model.is_some()
            && (prefab.model.is_none() || prefab.sight_boxes.is_empty())
        {
            return fail(format!(
                "Cutaway for {} needs a base model and sight boxes",
                prefab.id
            ));
        }
        for bounds in prefab
            .sight_boxes
            .iter()
            .chain(prefab.cutaway_pick_box.iter())
            .chain(&prefab.extra_pick_boxes)
        {
            if bounds.iter().any(|v| !v.is_finite()) || bounds[3..].iter().any(|&v| v <= 0.) {
                return fail(format!("Invalid local box for {}", prefab.id));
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
        if prefabs
            .iter()
            .any(|p| p.id == object.prefab && p.idle_parts.iter().any(|part| part.duelist))
            && !game.interactions.iter().any(|i| {
                object.interaction.as_ref() == Some(&i.id) && i.bout.is_some() && i.recovery_ms > 0
            })
        {
            return fail(format!("{} needs a bout with a respawn time", object.id));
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
        for id in actions.clone() {
            if let Some(tool) = game
                .interactions
                .iter()
                .find(|a| a.id == *id)
                .and_then(|a| a.tool.as_ref())
                && game.items.iter().any(|i| i.id == *tool && i.loan)
                && !actions.clone().any(|other| {
                    game.interactions
                        .iter()
                        .any(|d| d.id == *other && d.produces(tool))
                })
            {
                return fail(format!("{} must offer a loan of {tool}", object.id));
            }
            if !interaction_ids.contains(id.as_str()) {
                return fail(format!(
                    "World object '{}' uses unknown interaction '{}'.",
                    object.id, id
                ));
            }
        }
    }
    for item in &game.items {
        if let Some(up) = &item.upgrade
            && (item.loan
                || !(2..=99).contains(&up.level)
                || !(1..100).contains(&up.work_percent)
                || !skill_ids.contains(up.skill.as_str())
                || !game
                    .items
                    .iter()
                    .any(|i| i.id == up.base && i.upgrade.is_none())
                || !game.interactions.iter().any(|a| {
                    a.tool.as_ref() == Some(&up.base) && a.mastery.as_ref() == Some(&up.skill)
                })
                || game.interactions.iter().any(|a| {
                    a.tool.as_ref() == Some(&up.base) && a.mastery.as_ref() != Some(&up.skill)
                }))
        {
            return fail(format!("Invalid tool upgrade {}", item.id));
        }
        if item.loan && (item.market_price.is_some() || item.stackable) {
            return fail(format!(
                "Loan item {} must be unpriced and non-stackable",
                item.id
            ));
        }
        if let Some(gear) = &item.equipment {
            if let Some(id) = &gear.combat
                && (gear.slot != content::EquipmentSlot::Hands
                    || !game.combat.iter().any(|c| &c.id == id))
            {
                return fail(format!("Invalid combat category for {}", item.id));
            }
            let model = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(&gear.model);
            if !model.is_file() || !gear.model.ends_with(".glb") {
                return fail(format!("Invalid equipment model for {}", item.id));
            }
        }
        if !matches!(item.energy_action, content::EnergyAction::Apply) && item.run_energy.is_none()
        {
            return fail(format!("Consumable {} has no energy value", item.id));
        }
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
    if world.objects.iter().any(|o| o.id.is_empty()) {
        return fail("Empty object IDs are reserved for player spells.".into());
    }
    for interaction in &game.interactions {
        if let Some(file) = &interaction.recovery_sound
            && (interaction.recovery_ms == 0
                || !file.ends_with(".ogg")
                || !base.parent().unwrap().join(file).is_file())
        {
            return fail(format!("Invalid recovery sound for {}", interaction.id));
        }
        if let Some(prop) = &interaction.prop {
            let model = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(&prop.model);
            if interaction.duration_ms == 0
                || interaction.bout.is_some()
                || interaction.motion == content::Motion::Toss
                || !prop.pitch.is_finite()
                || !prop.turn.is_finite()
                || (prop.turn != 0. && prop.grip != content::Grip::Both)
                || !prop.model.ends_with(".glb")
                || !model.is_file()
            {
                return fail(format!("Invalid work prop for {}", interaction.id));
            }
        }
        if let Some(gate) = &interaction.requires_active {
            let source = game.interactions.iter().find(|i| i.id == gate.interaction);
            if interaction.duration_ms == 0
                || interaction.rounds != 0
                || interaction.spell_icon.is_some()
                || interaction.requirement.is_some()
                || gate.objects.is_empty()
                || gate.message.trim().is_empty()
                || gate.label.trim().is_empty()
                || has_duplicate(gate.objects.iter().map(String::as_str))
                || !source.is_some_and(|s| {
                    s.recovery_ms > 0 && s.rounds == 0 && s.requires_active.is_none()
                })
                || gate.objects.iter().any(|id| {
                    !world.objects.iter().any(|o| {
                        o.id == *id
                            && o.patrol.is_none()
                            && game.offers(o, &gate.interaction, |_| true)
                    })
                })
            {
                return fail(format!(
                    "Invalid shared activity requirement for {}",
                    interaction.id
                ));
            }
        }
        if interaction.spell_icon.is_some() && (
            !interaction.batch_recipe() || !interaction.repeatable()
            || !matches!(&interaction.requirement, Some((id,1..=99)) if id == "sak_yant")
            || world.objects.iter().any(|o| game.offers(o,&interaction.id, |_|true))
            || !interaction.actions.iter().any(|a|matches!(a, GameAction::GrantExperience{skill_id,amount:1..} if skill_id=="sak_yant"))
        ) {
            return fail(format!("Invalid spell {}",interaction.id));
        }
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
                            d.id == *id
                                && d.dialogue.is_none()
                                && !d.market
                                && !d.storage
                                && d.shop.is_empty()
                                && d.bout.is_none()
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
        if let Some(skill) = &interaction.mastery
            && (interaction.duration_ms == 0 || interaction.duration_ms % 50 != 0
                || interaction.resource.is_none() || interaction.bout.is_some()
                || interaction.requirement.as_ref().is_some_and(|(id,_)|id!=skill)
                || !interaction.actions.iter().any(|a|matches!(a,GameAction::GrantExperience{skill_id,amount:1..} if skill_id==skill)))
        {
            return fail(format!("Invalid gathering mastery for {}", interaction.id));
        }
        if let Some(id) = &interaction.tool
            && (!item_ids.contains(id.as_str()) || interaction.item_cost(id) != 0)
        {
            return fail(format!(
                "Invalid or consumed tool {id} for {}",
                interaction.id
            ));
        }
        if let Some((id, level)) = &interaction.requirement {
            let minimum = if interaction.spell_icon.is_some() {
                1
            } else {
                2
            };
            if interaction.market
                || !skill_ids.contains(id.as_str())
                || !(minimum..=99).contains(level)
            {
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
            return fail(format!(
                "Invalid repeat configuration for {}",
                interaction.id
            ));
        }
        if interaction.resource.as_ref().is_some_and(|s| {
            s.is_empty() || (interaction.duration_ms == 0 && interaction.bout.is_none())
        }) {
            return fail(format!("Invalid shared resource for {}", interaction.id));
        }
        if !interaction.shop.is_empty() {
            let mut seen = HashSet::new();
            if interaction.market
                || interaction.storage
                || interaction.dialogue.is_some()
                || interaction.bout.is_some()
                || interaction.duration_ms != 0
                || !interaction.actions.is_empty()
                || interaction.requirement.is_some()
                || interaction.requires_active.is_some()
                || !item_ids.contains("baht")
                || world.objects.iter().any(|o| {
                    game.offers(o, &interaction.id, |_| true)
                        && (o.patrol.is_some() || o.interaction.as_ref() != Some(&interaction.id))
                })
                || interaction.shop.iter().any(|row| {
                    !seen.insert(&row.item)
                        || row.item == "baht"
                        || !item_ids.contains(row.item.as_str())
                        || !(1..=9999).contains(&row.buy)
                        || row.sell == 0
                        || row.sell >= row.buy
                })
            {
                return fail(format!("Invalid shop {}", interaction.id));
            }
        }
        if interaction.storage
            && (interaction.market
                || interaction.bout.is_some()
                || interaction.dialogue.is_some()
                || interaction.duration_ms != 0
                || interaction.requirement.is_some()
                || !interaction.actions.is_empty()
                || world.objects.iter().any(|o| {
                    game.offers(o, &interaction.id, |_| true)
                        && (o.patrol.is_some() || o.interaction.as_ref() != Some(&interaction.id))
                }))
        {
            return fail(format!("Invalid storage counter {}", interaction.id));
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
                ..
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
    let targets: HashSet<_> = world
        .objects
        .iter()
        .filter(|o| o.interaction.is_some())
        .map(|o| o.id.as_str())
        .collect();
    for quest in &game.quests {
        if let Some(limit) = quest.time_limit_ms
            && (!quest.repeatable
                || limit < 1000
                || quest.start_at.is_none()
                || quest.steps.is_empty()
                || quest
                    .steps
                    .iter()
                    .any(|s| s.at.is_none() || !s.needs.is_empty()))
        {
            return fail(format!("Invalid timed course {}", quest.id));
        }
        let mut known = HashSet::new();
        if quest
            .start_at
            .as_ref()
            .is_some_and(|id| !targets.contains(id.as_str()))
        {
            return fail(format!("Unknown starting point for {}", quest.id));
        }
        for supply in &quest.supplies {
            if !targets.contains(supply.at.as_str())
                || !item_ids.contains(supply.item.as_str())
                || supply.needs.iter().any(|id| !known.contains(id.as_str()))
                || !known.insert(supply.item.as_str())
            {
                return fail(format!(
                    "Invalid or out-of-order supply {} in {}",
                    supply.item, quest.id
                ));
            }
        }
        for step in &quest.steps {
            if let Some(action) = &step.action {
                let offered = world
                    .objects
                    .iter()
                    .find(|o| Some(&o.id) == step.at.as_ref())
                    .is_some_and(|o| o.alternatives.contains(action));
                let advances = game
                    .interactions
                    .iter()
                    .find(|d| &d.id == action)
                    .is_some_and(|d| {
                        d.actions.iter().any(|a| {
                            matches!(
                                a,
                                GameAction::AdvanceQuest {
                                    quest_id, step_id, required_message: Some(_), ..
                                } if quest_id == &quest.id && step_id == &step.id
                            )
                        })
                    });
                if quest.time_limit_ms.is_none() || !offered || !advances {
                    return fail(format!(
                        "Invalid checkpoint action {action} for {}/{}",
                        quest.id, step.id
                    ));
                }
            }
            if step
                .at
                .as_ref()
                .is_some_and(|id| !targets.contains(id.as_str()))
                || step.needs.iter().any(|id| !known.contains(id.as_str()))
                || (step.at.is_none() && !step.needs.is_empty())
            {
                return fail(format!(
                    "Invalid destination or supplies in {}/{}",
                    quest.id, step.id
                ));
            }
        }
        if has_duplicate(quest.steps.iter().map(|step| step.id.as_str())) {
            return fail(format!("Quest '{}' has duplicate step IDs.", quest.id));
        }
    }

    if let Err(reason) = validate_workshops(&game, &world) {
        return fail(reason);
    }
    if let Err(reason) = validate_diary(&game, &world) {
        return fail(reason);
    }
    println!(
        "Content OK: {} diary stamps, {} skills, {} items, {} quests, {} interactions, {} prefabs, {} placed objects.",
        game.diary.len(),
        game.skills.len(),
        game.items.len(),
        game.quests.len(),
        game.interactions.len(),
        prefabs.len(),
        world.objects.len()
    );
    ExitCode::SUCCESS
}

fn validate_station_heights(world: &WorldDefinition) -> Result<(), String> {
    // Allow shallow foundations, but catch stations buried by a hillside.
    for obj in world.objects.iter().filter(|o| o.interaction.is_some()) {
        let [x, y, z] = obj.position;
        let ground = world.height(bevy_math::Vec2::new(x, z));
        if !y.is_finite() || !ground.is_finite() || y + 0.2 < ground {
            return Err(format!(
                "Invalid interaction height for {} at ({x}, {z}): origin {y}, terrain {ground}",
                obj.id
            ));
        }
    }
    Ok(())
}

fn uses_full_pick_area_when_lowered(prefab: &PrefabDefinition, world: &WorldDefinition) -> bool {
    // Resource variants use the visible mesh, including camera cutaways.
    prefab.cutaway_model.is_some()
        && prefab.depleted_model.is_none()
        && prefab.stock.is_none()
        && prefab.cutaway_pick_box.is_none()
        && world
            .objects
            .iter()
            .any(|o| o.prefab == prefab.id && o.interaction.is_some())
}

fn validate_workshops(game: &GameDefinitions, world: &WorldDefinition) -> Result<(), String> {
    for chain in &game.workshop_routes {
        if chain.last().is_none_or(|s| s.needs.is_empty()) {
            return Err("Workshop route needs a final recipe".into());
        }
        let mut known = HashSet::new();
        for supply in chain {
            if !game.items.iter().any(|i| i.id == supply.item)
                || supply.needs.iter().any(|id| !known.contains(id))
                || !known.insert(supply.item.clone())
                || !world
                    .objects
                    .iter()
                    .any(|o| o.id == supply.at && game.producer(o, supply).is_some())
            {
                return Err(format!(
                    "Invalid workshop supply {} at {}",
                    supply.item, supply.at
                ));
            }
        }
    }
    // Every kiln needs its own route, even when it shares the recipe with another town.
    for station in &world.objects {
        for id in station.interaction.iter().chain(&station.alternatives) {
            if game
                .interactions
                .iter()
                .any(|d| d.id == *id && d.batch_recipe())
                && game.recipe_chain(&station.id, id).is_none()
            {
                return Err(format!("Missing workshop route for {id} at {}", station.id));
            }
        }
    }
    Ok(())
}

// Stamps are keyed by action, so every station offering it must be local.
fn validate_diary(game: &GameDefinitions, world: &WorldDefinition) -> Result<(), String> {
    let mut actions = HashSet::new();
    for task in &game.diary {
        let city = world
            .districts
            .iter()
            .find(|d| d.city && d.id == task.city)
            .ok_or_else(|| format!("Unknown diary city {}", task.city))?;
        if !actions.insert(&task.action)
            || task.hint.trim().is_empty()
            || !game
                .interactions
                .iter()
                .any(|d| d.id == task.action && !d.actions.is_empty() && d.spell_icon.is_none())
        {
            return Err(format!("Invalid or duplicate diary action {}", task.action));
        }
        let mut found = false;
        let [l, t, r, b] = city.bounds;
        for obj in world
            .objects
            .iter()
            .filter(|o| game.offers(o, &task.action, |_| true))
        {
            let [x, _, z] = obj.position;
            if !(l..=r).contains(&x) || !(t..=b).contains(&z) {
                return Err(format!(
                    "Diary action {} also offered outside {} at {}",
                    task.action, city.name, obj.id
                ));
            }
            found |= obj.id == task.at;
        }
        if !found {
            return Err(format!(
                "Missing diary action {} at {}",
                task.action, task.at
            ));
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::{Vec2, Vec3, Vec3Swizzles};
    use std::collections::HashMap;

    #[test]
    fn rejects_deposits_buried_by_temple_hill() {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        validate_station_heights(&world).unwrap();
        let id = "seam_temple_crystal_0";
        world
            .objects
            .iter_mut()
            .find(|o| o.id == id)
            .unwrap()
            .position = [111., 0., -524.];
        assert!(validate_station_heights(&world).unwrap_err().contains(id));
    }

    #[test]
    fn interactive_cutaways_account_for_the_visible_click_area() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let mut prefabs: Vec<PrefabDefinition> =
            ron::from_str(include_str!("../../assets/definitions/prefabs.ron")).unwrap();
        for model in &prefabs {
            assert!(
                !uses_full_pick_area_when_lowered(model, &world),
                "{}",
                model.id
            );
        }
        let chest = prefabs.iter_mut().find(|p| p.id == "lotus-chest").unwrap();
        let low = chest.cutaway_pick_box.take().unwrap();
        assert!(low[1] + low[4] < chest.extra_pick_boxes[0][1]);
        assert!(uses_full_pick_area_when_lowered(chest, &world));
        chest.cutaway_model = None;
        assert!(!uses_full_pick_area_when_lowered(chest, &world));
    }

    #[test]
    fn workshop_routes_reject_incomplete_out_of_order_and_wrong_station_sources() {
        let mut game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        validate_workshops(&game, &world).unwrap();
        let mut missing = game.clone();
        missing
            .workshop_routes
            .retain(|chain| !chain.iter().any(|supply| supply.at == "popa_kiln"));
        assert_eq!(
            validate_workshops(&missing, &world).unwrap_err(),
            "Missing workshop route for make_gold_leaf at popa_kiln"
        );
        let recipe = game
            .workshop_routes
            .iter()
            .position(|route| route.last().is_some_and(|step| step.item == "pad_kra_pao"))
            .expect("Pad kra pao requires two ingredients and a wok");
        let original = game.workshop_routes[recipe].clone();
        game.workshop_routes[recipe][0].at = "kiln".into();
        assert!(validate_workshops(&game, &world).is_err());
        game.workshop_routes[recipe] = original.clone();
        game.workshop_routes[recipe].swap(0, 2);
        assert!(validate_workshops(&game, &world).is_err());
        game.workshop_routes[recipe] = original;
        game.workshop_routes[recipe][2].needs.remove(0);
        assert!(validate_workshops(&game, &world).is_err());
    }

    #[test]
    fn diary_covers_every_city_and_rejects_ambiguous_sources() {
        let mut game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        validate_diary(&game, &world).unwrap();
        assert!(
            world
                .districts
                .iter()
                .filter(|d| d.city)
                .all(|d| game.diary.iter().any(|task| task.city == d.id))
        );
        game.diary.push(game.diary[0].clone());
        assert!(validate_diary(&game, &world).is_err());
        game.diary.pop();
        world
            .objects
            .iter_mut()
            .find(|o| o.id == "exchange_counter")
            .unwrap()
            .alternatives
            .push("pick_tea".into());
        assert!(
            validate_diary(&game, &world)
                .unwrap_err()
                .contains("outside")
        );
    }

    #[test]
    fn river_weft_tracks_spare_silk_even_after_dyeing_every_skein() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let quest = game.quests.iter().find(|q| q.id == "river_weft").unwrap();
        let mut pack = HashMap::new();
        assert_eq!(quest.destination(None, 0, &pack), Some("sai"));
        let next = |pack: &HashMap<String, u32>| quest.destination(Some("started"), 0, pack);
        assert_eq!(next(&pack), Some("silk_frame"));
        pack.insert("raw_silk".into(), 2);
        assert_eq!(next(&pack), Some("indigo_vats"));
        pack.insert("river_silk".into(), 1);
        assert_eq!(next(&pack), Some("river_loom"));
        pack.remove("raw_silk");
        assert_eq!(next(&pack), Some("silk_frame"));
        pack.insert("river_sash".into(), 1);
        assert_eq!(next(&pack), Some("sai"));
        assert_eq!(quest.destination(Some("completed"), 1, &pack), None);
    }

    #[test]
    fn quest_guidance_follows_the_pack_and_saved_step() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let q = game.quests.iter().find(|q| q.id == "first_load").unwrap();
        let mut pack = HashMap::new();
        assert_eq!(q.destination(None, 0, &pack), Some("nim"));
        assert_eq!(q.destination(Some("started"), 0, &pack), Some("grain_0"));
        pack.insert("sticky_rice".into(), 1);
        assert_eq!(q.destination(Some("started"), 0, &pack), Some("culm_0"));
        pack.insert("bamboo".into(), 1);
        assert_eq!(q.destination(Some("started"), 0, &pack), Some("hearth_0"));
        pack.clear();
        pack.insert("khao_lam".into(), 1);
        assert_eq!(q.destination(Some("started"), 1, &pack), Some("nim"));
        pack.clear();
        assert_eq!(q.destination(Some("started"), 1, &pack), Some("grain_0"));
        assert_eq!(q.destination(Some("completed"), 1, &pack), None);
        let supper = game
            .quests
            .iter()
            .find(|q| q.id == "orchard_supper")
            .unwrap();
        pack.insert("coconut_milk".into(), 1);
        assert_eq!(
            supper.destination(Some("started"), 2, &pack),
            Some("trap_1")
        );
        pack.insert("river_prawn".into(), 1);
        assert_eq!(
            supper.destination(Some("started"), 2, &pack),
            Some("curry_pot")
        );
    }

    #[test]
    fn walking_between_city_entries_reaches_each_flag() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let cities: Vec<_> = world.districts.iter().filter(|d| d.city).collect();
        for from in &cities {
            for to in &cities {
                if from.id == to.id {
                    continue;
                }
                let mut route = navigation::Route::default();
                let start = Vec2::from_array(from.entry);
                let goal = Vec2::from_array(to.entry);
                route.plan(&world, start, goal);
                assert_eq!(
                    route.points.first(),
                    Some(&goal),
                    "{} to {}",
                    from.id,
                    to.id
                );
                let mut here = start;
                for &point in route.points.iter().rev() {
                    assert!(
                        navigation::clear(&world, here, point),
                        "{} to {}",
                        from.id,
                        to.id
                    );
                    here = point;
                }
            }
        }
    }

    #[test]
    fn all_journal_destinations_are_in_reach_from_every_city() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let mut targets = HashSet::new();
        for q in &game.quests {
            targets.insert(q.start_at.as_ref().unwrap());
            for step in &q.steps {
                targets.insert(step.at.as_ref().unwrap());
            }
            for source in &q.supplies {
                targets.insert(&source.at);
            }
        }
        targets.extend(game.workshop_routes.iter().flatten().map(|s| &s.at));
        targets.extend(world.station_groups.iter().flatten());
        for id in targets {
            let obj = world.objects.iter().find(|o| o.id == *id).unwrap();
            let goal = Vec3::from_array(obj.position).xz();
            let range = game
                .interactions
                .iter()
                .find(|i| Some(&i.id) == obj.interaction.as_ref())
                .unwrap()
                .range(obj.collision_radius);
            for city in world.districts.iter().filter(|d| d.city) {
                let mut route = navigation::Route::default();
                let start = Vec2::from_array(city.entry);
                let approach = navigation::approach(&world, start, goal);
                route.plan(&world, start, approach);
                let end = route.points.first().copied().unwrap_or(start);
                if obj.collision_radius == 0. && navigation::walkable(&world, goal.to_array()) {
                    assert!(
                        end.distance(goal) > 1.,
                        "{} to {id} overlaps the target",
                        city.name
                    );
                }
                assert!(
                    end.distance(goal) <= range,
                    "{} to {id} stopped at {end:?}, expected {goal:?} within {range}",
                    city.name
                );
            }
        }
    }
}
