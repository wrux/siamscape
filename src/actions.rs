use crate::{
    content::{GameAction, GameDefinitions, InteractionDefinition},
    protocol::PlayerGameState,
};

pub const MAX_LEVEL: u8 = 99;

// Index zero is level one. Round each term before dividing the accumulated sum.
pub static LEVEL_XP: std::sync::LazyLock<[u64; MAX_LEVEL as usize]> =
    std::sync::LazyLock::new(|| {
        let mut points = 0;
        std::array::from_fn(|i| {
            if i > 0 {
                points += i as u64 + (300. * 2_f64.powf(i as f64 / 7.)).floor() as u64;
            }
            points / 4
        })
    });

pub fn level_progress(xp: u64) -> (u8, Option<u64>) {
    let level = LEVEL_XP.partition_point(|&threshold| threshold <= xp);
    (level as u8, LEVEL_XP.get(level).map(|&next| next - xp))
}

impl crate::protocol::Run {
    const COST: f32 = 5.;
    pub const MIN_START: f32 = Self::COST;
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled && self.energy >= Self::MIN_START;
    }

    // Share the same collision checks and waypoint traversal at both speeds.
    // At exhaustion only grant the fraction of the step we can afford.
    pub fn movement_time(self, dt: f32) -> f32 {
        if self.enabled {
            dt + dt.min(self.energy / Self::COST)
        } else {
            dt
        }
    }

    #[cfg(any(feature = "client", test))]
    pub fn travel_seconds(self, distance: f32) -> f32 {
        let walk = distance / crate::navigation::SPEED;
        // Each second of running saves one second of walking.
        if self.enabled {
            walk - (walk * 0.5).min(self.energy / Self::COST)
        } else {
            walk
        }
    }

    pub fn update(&mut self, dt: f32, moved: bool, state: &crate::protocol::PlayerGameState) {
        if self.enabled && moved {
            self.energy = (self.energy - dt * Self::COST).max(0.);
            if self.energy == 0. {
                self.enabled = false;
            }
        } else if self.energy < 100. {
            let xp = state.skill_xp.get("agility").copied().unwrap_or_default();
            let level = level_progress(xp).0;
            let rate = 2. + f32::from(level - 1) / 49.;
            self.energy = (self.energy + dt * rate).min(100.);
        }
    }
}

impl PlayerGameState {
    pub fn locked_emote(
        &self,
        game: &GameDefinitions,
        kind: crate::content::Emote,
    ) -> Option<usize> {
        game.quests.iter().position(|q| {
            q.emote == Some(kind)
                && !self.quests.get(&q.id).is_some_and(|s| s == "completed")
                && self.completions.get(&q.id).copied().unwrap_or_default() == 0
        })
    }

    pub fn cancel_trial(&mut self, reason: &str) -> bool {
        let Some(trial) = self.trial.take() else {
            return false;
        };
        let id = trial.quest;
        if self.completions.contains_key(&id) {
            self.quests.insert(id.clone(), "completed".into());
        } else {
            self.quests.remove(&id);
        }
        self.quest_steps.remove(&id);
        self.journal.push(format!("Time trial ended. {reason}"));
        self.journal.drain(..self.journal.len().saturating_sub(32));
        true
    }

    pub fn advance_trial(&mut self, ms: u32) -> bool {
        let Some(trial) = &mut self.trial else {
            return false;
        };
        trial.elapsed_ms = trial.elapsed_ms.saturating_add(ms);
        trial.elapsed_ms >= trial.limit_ms && self.cancel_trial("Time ran out.")
    }
}

impl GameDefinitions {
    /// Choose one eligible tool. Buying a higher tier never bypasses a level gate.
    pub fn packed_tool<'a>(
        &'a self,
        state: &PlayerGameState,
        base: &str,
    ) -> Option<&'a crate::content::ItemDefinition> {
        self.items
            .iter()
            .filter(|item| {
                (item.id == base
                    || item.upgrade.as_ref().is_some_and(|up| {
                        up.base == base
                            && level_progress(state.skill_xp.get(&up.skill).copied().unwrap_or(0)).0
                                >= up.level
                    }))
                    && state.inventory.get(&item.id).copied().unwrap_or(0) > 0
            })
            .min_by_key(|item| item.upgrade.as_ref().map_or(100, |up| up.work_percent))
    }

    pub fn work_ms(&self, state: &PlayerGameState, def: &InteractionDefinition) -> u32 {
        let Some(skill) = &def.mastery else {
            return def.duration_ms;
        };
        let level = level_progress(state.skill_xp.get(skill).copied().unwrap_or(0)).0;
        let gate = def.requirement.as_ref().map_or(1, |(_, level)| *level);
        let bonus = u64::from(level.saturating_sub(gate).min(30)) * 2;
        let percent = def
            .tool
            .as_deref()
            .and_then(|base| self.packed_tool(state, base))
            .and_then(|item| item.upgrade.as_ref())
            .map_or(100, |up| up.work_percent);
        // Multiply before rounding so the client and world agree even at tick boundaries.
        let tick = u64::from(crate::protocol::TICK_MS);
        let numerator = u64::from(def.duration_ms) * (1000 - bonus) * u64::from(percent);
        (numerator.div_ceil(100_000 * tick) * tick).min(u64::from(def.duration_ms)) as u32
    }
}

fn check_requirements(
    state: &PlayerGameState,
    game: &GameDefinitions,
    def: &InteractionDefinition,
) -> Result<(), String> {
    if let Some((id, required)) = &def.requirement {
        let current = level_progress(state.skill_xp.get(id).copied().unwrap_or_default()).0;
        if current < *required {
            let name = game
                .skills
                .iter()
                .find(|s| s.id == *id)
                .map_or(id.as_str(), |s| s.name.as_str());
            return Err(format!("You need level {required} {name} for this."));
        }
    }
    if let Some(id) = &def.tool
        && game.packed_tool(state, id).is_none()
    {
        let item = game
            .items
            .iter()
            .find(|i| i.id == *id)
            .ok_or("Unknown tool.")?;
        let hint = if state.storage.contains_key(id) {
            "Withdraw it from a Lotus Chest."
        } else if item.loan {
            "Right-click the resource to borrow one."
        } else {
            "Carry it in your pack."
        };
        return Err(format!("You need a {}. {hint}", item.name));
    }
    // A player without bait cannot reserve a repeatable spot, even for one cast.
    if def.resource.is_some() && def.repeatable() {
        for action in &def.actions {
            if let GameAction::ConsumeItem { item_id, .. } = action {
                let needed = def.item_cost(item_id);
                if u64::from(state.inventory.get(item_id).copied().unwrap_or_default()) < needed {
                    let item = game
                        .items
                        .iter()
                        .find(|i| &i.id == item_id)
                        .ok_or("Unknown supply.")?;
                    return Err(format!("You need {} x{needed}.", item.name));
                }
            }
        }
    }
    // Reject out-of-order visits before reserving a shared station.
    for action in &def.actions {
        if let GameAction::AdvanceQuest {
            quest_id,
            step_id,
            required_message: Some(message),
            ..
        } = action
        {
            let index = state.quest_steps.get(quest_id).copied().unwrap_or_default();
            if !state.quests.get(quest_id).is_some_and(|s| s == "started")
                || !game
                    .quests
                    .iter()
                    .find(|q| &q.id == quest_id)
                    .and_then(|q| q.steps.get(index))
                    .is_some_and(|step| &step.id == step_id)
            {
                return Err(message.clone());
            }
        }
    }
    Ok(())
}

// Evaluate against a copy so a missing ingredient cannot leave partial rewards.
pub fn apply_interaction(
    state: &mut PlayerGameState,
    game: &GameDefinitions,
    definition: &InteractionDefinition,
) -> bool {
    apply_reward(state, game, definition, None)
}

#[derive(Clone, Copy, Debug)]
pub struct HitProgress {
    health: u16,
    remaining: u16,
    damage: u16,
}

impl HitProgress {
    // Round cumulative XP down, including only actual health lost. The last
    // hit collects the remainder even when the authored XP is indivisible.
    fn range(self, amount: u64) -> (u64, u64) {
        let dealt = self.health - self.remaining;
        let total = |damage: u16| {
            (u128::from(amount) * u128::from(damage) / u128::from(self.health)) as u64
        };
        (total(dealt - self.damage), total(dealt))
    }
}

fn apply_reward(
    state: &mut PlayerGameState,
    game: &GameDefinitions,
    definition: &InteractionDefinition,
    strike: Option<HitProgress>,
) -> bool {
    if strike.is_none_or(|hit| hit.remaining == 0) {
        state.journal.push(definition.prompt.clone());
    }
    let mut next = state.clone();
    let result = check_requirements(state, game, definition).and_then(|_| {
        execute(
            &mut next,
            game,
            &definition.actions,
            definition.bout.is_some(),
            strike,
        )
    });
    let success = result.is_ok();
    match result {
        Ok(()) => {
            if strike.is_none_or(|hit| hit.remaining == 0)
                && game.diary.iter().any(|task| task.action == definition.id)
                && next.diary_stamps.insert(definition.id.clone())
            {
                let earned = game
                    .diary
                    .iter()
                    .filter(|task| next.diary_stamps.contains(&task.action))
                    .count();
                next.journal.push(format!(
                    "City diary {earned}/{} - {}",
                    game.diary.len(),
                    definition.prompt
                ));
                for song in &game.music {
                    if song.stamp.as_ref() == Some(&definition.id) {
                        next.journal
                            .push(format!("Music unlocked - {}", song.title));
                    }
                }
                if earned == game.diary.len() {
                    next.journal
                        .push("City diary complete! You have every stamp.".into());
                }
            }
            if !definition.follow_up.is_empty() {
                let count = next
                    .dialogue_steps
                    .entry(definition.id.clone())
                    .or_default();
                *count = count.saturating_add(1);
                if let Some(line) = definition.response(*count) {
                    next.journal.push(line.into());
                }
            }
            next.sync_pack(game);
            *state = next;
        }
        Err(reason) => state.journal.push(reason),
    }
    state
        .journal
        .drain(..state.journal.len().saturating_sub(32));
    success
}

fn execute(
    state: &mut PlayerGameState,
    game: &GameDefinitions,
    actions: &[GameAction],
    sparring: bool,
    strike: Option<HitProgress>,
) -> Result<(), String> {
    for action in actions {
        // Only top-level XP is earned as damage lands. Other actions, including
        // quest advances and their nested rewards, run once on victory.
        if strike.is_some_and(|hit| hit.remaining != 0)
            && !matches!(
                action,
                GameAction::GrantExperience { .. } | GameAction::GrantStyleExperience { .. }
            )
        {
            continue;
        }
        match action {
            GameAction::WearOutfit { prefab } => state.outfit.clone_from(prefab),
            GameAction::ShowMessage { text } => state.journal.push(text.clone()),
            GameAction::ConsumeItem { item_id, amount }
            | GameAction::GiveItem { item_id, amount } => {
                let item = game
                    .items
                    .iter()
                    .find(|i| i.id == *item_id)
                    .ok_or_else(|| format!("Unknown item {item_id}"))?;
                if item.loan && matches!(action, GameAction::GiveItem { .. }) {
                    if state.storage.contains_key(item_id) {
                        return Err(format!("Your {} is in the Lotus Chest.", item.name));
                    }
                    if state.inventory.contains_key(item_id) {
                        return Err(format!("You already carry a {}.", item.name));
                    }
                }
                let count = state.inventory.entry(item_id.clone()).or_default();
                if matches!(action, GameAction::ConsumeItem { .. }) {
                    *count = count
                        .checked_sub(*amount)
                        .ok_or_else(|| format!("You need {} x{}.", item.name, amount))?;
                    if *count == 0 {
                        state.inventory.remove(item_id);
                    }
                } else {
                    *count = count.checked_add(*amount).ok_or("Your pack is full.")?;
                    state
                        .journal
                        .push(format!("You receive {} x{}.", item.name, amount));
                }
            }
            GameAction::GrantStyleExperience { amount } => {
                let grant = |(id, amount): (&str, u64)| GameAction::GrantExperience {
                    skill_id: id.to_owned(),
                    amount,
                };
                let (start, end) = strike.map_or((0, *amount), |hit| hit.range(*amount));
                if sparring && state.autocast(game).is_some() {
                    execute(
                        state,
                        game,
                        &[grant(("sak_yant", end - start))],
                        sparring,
                        None,
                    )?;
                } else {
                    let (_, style) = state.combat(game).ok_or("No fighting style available")?;
                    for reward in style.reward_range(start, end) {
                        execute(state, game, &[grant(reward)], sparring, None)?;
                    }
                }
            }
            GameAction::GrantExperience { skill_id, amount } => {
                let amount = strike.map_or(*amount, |hit| {
                    let (start, end) = hit.range(*amount);
                    end - start
                });
                if amount == 0 {
                    continue;
                }
                let skill = game
                    .skills
                    .iter()
                    .find(|s| s.id == *skill_id)
                    .ok_or_else(|| format!("Unknown skill {skill_id}"))?;
                let xp = state.skill_xp.entry(skill_id.clone()).or_default();
                let old = level_progress(*xp).0;
                *xp = xp.saturating_add(amount);
                state.journal.push(format!("+{} {} XP", amount, skill.name));
                let new = level_progress(*xp).0;
                if new > old {
                    state
                        .journal
                        .push(format!("Your {} level is now {new}!", skill.name));
                    for entry in game.unlocked_between(skill_id, old, new) {
                        state.unread_unlocks.insert(entry.key());
                        state.journal.push(format!("Unlocked {}", entry.name()));
                    }
                }
            }
            GameAction::StartQuest { quest_id } => {
                let quest = game
                    .quests
                    .iter()
                    .find(|q| q.id == *quest_id)
                    .ok_or_else(|| format!("Unknown quest {quest_id}"))?;
                if let Some(limit_ms) = quest.time_limit_ms {
                    if state.trial.is_some() {
                        return Err("A time trial is already underway.".into());
                    }
                    state.trial = Some(crate::protocol::TimeTrial {
                        quest: quest_id.clone(),
                        elapsed_ms: 0,
                        limit_ms,
                    });
                }
                if let Some(status) = state.quests.get(quest_id)
                    && !(quest.repeatable && status == "completed")
                {
                    continue;
                }
                state.quests.insert(quest_id.clone(), "started".into());
                state.quest_steps.insert(quest_id.clone(), 0);
                state.journal.push(format!("Quest started: {}", quest.name));
                if let Some(step) = quest.steps.first() {
                    state.journal.push(format!("Next: {}", step.description));
                }
            }
            GameAction::AdvanceQuest {
                quest_id,
                step_id,
                on_advance,
                ..
            } => {
                if state.quests.get(quest_id).map(String::as_str) != Some("started") {
                    continue;
                }
                let quest = game
                    .quests
                    .iter()
                    .find(|q| q.id == *quest_id)
                    .ok_or_else(|| format!("Unknown quest {quest_id}"))?;
                if quest.time_limit_ms.is_some()
                    && !state.trial.as_ref().is_some_and(|t| &t.quest == quest_id)
                {
                    return Err("Start a new time trial first.".into());
                }
                let index = state.quest_steps.get(quest_id).copied().unwrap_or_default();
                if !quest.steps.get(index).is_some_and(|s| s.id == *step_id) {
                    continue;
                }
                let next = index + 1;
                state.quest_steps.insert(quest_id.clone(), next);
                if next == quest.steps.len() {
                    state.quests.insert(quest_id.clone(), "completed".into());
                    if quest.repeatable {
                        let count = state.completions.entry(quest_id.clone()).or_default();
                        *count = count.saturating_add(1);
                    }
                }
                execute(state, game, on_advance, sparring, None)?;
                if let Some(step) = quest.steps.get(next) {
                    state.journal.push(format!("Next: {}", step.description));
                } else {
                    state
                        .journal
                        .push(format!("Quest complete: {}", quest.name));
                    if let Some(kind) = quest.emote
                        && state.completions.get(quest_id).copied().unwrap_or_default() <= 1
                    {
                        state
                            .journal
                            .push(format!("Unlocked gesture: {}", kind.name()));
                    }
                    if quest.time_limit_ms.is_some()
                        && let Some(trial) = state.trial.take()
                    {
                        let ms = trial.elapsed_ms;
                        let best = state.best_ms.entry(quest_id.clone()).or_insert(u32::MAX);
                        let record = if ms < *best { "   New best!" } else { "" };
                        *best = (*best).min(ms);
                        state.journal.push(format!(
                            "Lap {:.2}s   Best {:.2}s{record}",
                            ms as f32 / 1000.,
                            *best as f32 / 1000.
                        ));
                    }
                }
            }
            GameAction::RequireFlag {
                name,
                value,
                message,
            } => {
                if state.flags.get(name).copied().unwrap_or_default() != *value {
                    return Err(message.clone());
                }
            }
            GameAction::SetFlag { name, value } => {
                state.flags.insert(name.clone(), *value);
            }
        }
    }
    Ok(())
}

use crate::protocol::{Bout, Work};

impl PlayerGameState {
    pub fn special_bonus(&self, game: &GameDefinitions) -> u16 {
        if self.autocast(game).is_some() {
            return 0;
        }
        self.combat(game).map_or(0, |(kit, _)| kit.special)
    }

    pub fn magic_level(&self) -> u8 {
        level_progress(self.skill_xp.get("sak_yant").copied().unwrap_or_default()).0
    }

    pub fn autocast<'a>(
        &self,
        game: &'a GameDefinitions,
    ) -> Option<&'a crate::content::CombatSpell> {
        let id = self.autocast.as_ref()?;
        game.combat_spells
            .iter()
            .find(|s| s.id == *id && self.magic_level() >= s.level)
    }

    pub fn prayer_level(&self) -> u8 {
        level_progress(self.skill_xp.get("prayer").copied().unwrap_or_default()).0
    }

    pub fn quick_prayer<'a>(
        &self,
        game: &'a GameDefinitions,
    ) -> Option<&'a crate::content::Prayer> {
        self.quick_prayer
            .as_ref()
            .and_then(|id| {
                game.prayers
                    .iter()
                    .find(|p| p.id == *id && self.prayer_level() >= p.level)
            })
            .or_else(|| game.prayers.first())
    }

    #[cfg(any(feature = "client", test))]
    pub fn combat_level(&self) -> u32 {
        let lv = |id: &str| {
            u32::from(level_progress(self.skill_xp.get(id).copied().unwrap_or_default()).0)
        };
        let base = lv("defence") + lv("vitality") + lv("prayer") / 2;
        let offence = (lv("muay_thai") + lv("strength"))
            .max(3 * lv("archery") / 2)
            .max(3 * lv("sak_yant") / 2);
        (10 * base + 13 * offence) / 40
    }

    pub fn combat<'a>(
        &self,
        game: &'a GameDefinitions,
    ) -> Option<(
        &'a crate::content::CombatCategory,
        &'a crate::content::Style,
    )> {
        let category = self
            .worn
            .iter()
            .filter_map(|id| game.equipment(id)?.combat.as_deref())
            .next()
            .unwrap_or("unarmed");
        let kit = game.combat.iter().find(|c| c.id == category)?;
        let active = self
            .combat_styles
            .get(category)
            .and_then(|id| kit.styles.iter().find(|s| &s.id == id))
            .or_else(|| kit.styles.first())?;
        Some((kit, active))
    }
}

// Return true only when the saved character changed. Turn inputs travel in snapshots.
pub fn combat_input(
    game: &GameDefinitions,
    state: &mut PlayerGameState,
    work: &mut [Work],
    actor: u64,
    input: crate::protocol::CombatInput,
) -> bool {
    use crate::protocol::CombatInput::*;
    let bout = work
        .iter_mut()
        .find(|w| w.owner == Some(actor))
        .and_then(|w| w.bout.as_mut());
    match input {
        Autocast { spell } => {
            // Freeze the combat discipline during a bout so damage and XP agree.
            if bout.is_some()
                || state.autocast == spell
                || spell.as_ref().is_some_and(|id| {
                    !game
                        .combat_spells
                        .iter()
                        .any(|s| s.id == *id && state.magic_level() >= s.level)
                })
            {
                return false;
            }
            if spell.is_some() {
                state.opening_special = false;
            }
            state.autocast = spell;
            true
        }
        Prayer { id } => {
            let Some(p) = game
                .prayers
                .iter()
                .find(|p| p.id == id && state.prayer_level() >= p.level)
            else {
                return false;
            };
            if let Some(b) = bout {
                if b.prayer < p.cost {
                    return false;
                }
                b.protected = b.prayer_id != id || !b.protected;
                b.prayer_id.clone_from(&id);
            }
            if state.quick_prayer(game).is_some_and(|old| old.id == id) {
                return false;
            }
            state.quick_prayer = Some(id);
            true
        }
        Style { category, style } => {
            let Some((kit, current)) = state.combat(game) else {
                return false;
            };
            if kit.id != category
                || (state.autocast(game).is_some() && bout.is_some())
                || (current.id == style && state.autocast.is_none())
                || !kit.styles.iter().any(|s| s.id == style)
            {
                return false;
            }
            state.autocast = None;
            state.combat_styles.insert(category, style);
            if let Some(b) = bout {
                b.sync_gear(state, game);
            }
            true
        }
        Auto { enabled } => {
            if state.manual_combat != enabled {
                return false;
            }
            state.manual_combat = !enabled;
            if let Some(b) = bout {
                b.manual = !enabled;
            }
            true
        }
        Strike => {
            if let Some(b) = bout
                && b.manual
            {
                b.queued = true;
            }
            false
        }
        OpeningSpecial { enabled } => {
            // A delayed click from a finished bout must never arm the next one.
            if bout.is_some()
                || enabled == state.opening_special
                || (enabled && state.special_bonus(game) == 0)
            {
                return false;
            }
            state.opening_special = enabled;
            true
        }
        Special => {
            if let Some(b) = bout {
                b.sync_gear(state, game);
                if b.special > 0 {
                    b.charged = !b.charged;
                }
            }
            false
        }
    }
}

/// Full health and prayer charges for a fresh bout.
pub fn bout_capacity(state: &PlayerGameState) -> (u16, u16) {
    let level =
        |id: &str| u16::from(level_progress(state.skill_xp.get(id).copied().unwrap_or(0)).0);
    (11 + level("vitality"), 2 + (level("prayer") - 1) / 2)
}

/// Project the next bout using the same equipment and skill rules as the server.
pub fn bout_stats(state: &PlayerGameState, game: &GameDefinitions) -> (u16, u16) {
    let level =
        |id: &str| u16::from(level_progress(state.skill_xp.get(id).copied().unwrap_or(0)).0);
    let power = if let Some(id) = state
        .combat(game)
        .and_then(|(kit, _)| kit.power_skill.as_deref())
    {
        3 + (level(id) - 1) / 2
    } else {
        3 + (level("muay_thai") + level("strength") - 2) / 3
    };
    let guard = (level("defence") - 1) / 3
        + state
            .worn
            .iter()
            .filter_map(|id| game.equipment(id))
            .map(|e| u16::from(e.guard))
            .sum::<u16>();
    if let Some(spell) = state.autocast(game) {
        (
            spell.power_at(state.magic_level()),
            guard.saturating_add(spell.guard),
        )
    } else {
        (power, guard)
    }
}

impl Bout {
    pub fn sync_gear(&mut self, state: &PlayerGameState, game: &GameDefinitions) {
        let current = state.combat(game);
        let motion = current.map(|(_, s)| s.motion).unwrap_or_default();
        // Gear changes can switch the offensive skill. Keep the starting
        // defence and avoid recalculating attack power every network tick.
        let power_skill = current.and_then(|(kit, _)| kit.power_skill.as_deref());
        if self.spell.is_none() && power_skill != self.power_skill.as_deref() {
            self.power_skill = power_skill.map(str::to_owned);
            self.power = bout_stats(state, game).0;
        }
        self.motion = motion;
        let bonus = if self.spell.is_some() || self.special_spent {
            0
        } else {
            current.map_or(0, |(kit, _)| kit.special)
        };
        if self.special != bonus {
            self.charged = false;
            self.special = bonus;
        }
    }

    pub fn will_strike(&self) -> bool {
        self.turn % 2 == 0 && (self.turn == 0 || !self.manual || self.queued || self.charged)
    }

    fn new(state: &PlayerGameState, game: &GameDefinitions, health: u16) -> Self {
        let (power, guard) = bout_stats(state, game);
        let (maximum, prayer) = bout_capacity(state);
        let spell = state.autocast(game);
        Self {
            motion: state
                .combat(game)
                .map(|(_, s)| s.motion)
                .unwrap_or_default(),
            spell: spell.map(|s| s.id.clone()),
            manual: state.manual_combat,
            queued: false,
            special: state.special_bonus(game),
            special_spent: false,
            power_skill: state
                .combat(game)
                .and_then(|(kit, _)| kit.power_skill.clone()),
            charged: false,
            health: maximum,
            maximum,
            opponent: health,
            power,
            guard,
            prayer,
            protected: false,
            prayer_id: state
                .quick_prayer(game)
                .map(|p| p.id.clone())
                .unwrap_or_default(),
            food_wait: 0,
            turn: 0,
            last_hit: 0,
        }
    }

    pub fn prayer_def<'a>(&self, game: &'a GameDefinitions) -> Option<&'a crate::content::Prayer> {
        game.prayers
            .iter()
            .find(|p| p.id == self.prayer_id)
            .or_else(|| game.prayers.first())
    }

    fn active_prayer<'a>(&self, game: &'a GameDefinitions) -> Option<&'a crate::content::Prayer> {
        self.prayer_def(game)
            .filter(|p| self.protected && self.prayer >= p.cost)
    }

    fn spend(&mut self, cost: u16) {
        self.prayer -= cost;
        self.protected = self.prayer >= cost;
    }

    pub fn incoming(&self, def: &crate::content::BoutDefinition, game: &GameDefinitions) -> u16 {
        let reduction = match self.active_prayer(game).map(|p| p.effect) {
            Some(crate::content::PrayerEffect::Ward(n)) => n,
            _ => 0,
        };
        def.pattern[(self.turn / 2) as usize % def.pattern.len()]
            .saturating_sub(self.guard)
            .max(1)
            .saturating_sub(reduction)
    }

    fn exchange(&mut self, def: &crate::content::BoutDefinition, game: &GameDefinitions) {
        use crate::content::PrayerEffect::*;
        let prayer = self.active_prayer(game);
        if self.turn % 2 == 0 {
            // Starting a bout is itself a request for the first strike.
            let strike = self.will_strike();
            let bonus = if self.charged {
                self.special_spent = true;
                std::mem::take(&mut self.special)
            } else {
                0
            };
            self.queued = false;
            self.charged = false;
            self.last_hit = if strike {
                let mut power = self.power.saturating_add(bonus);
                if let Some(p) = prayer {
                    match p.effect {
                        Focus(n) => {
                            power = power.saturating_add(n);
                            self.spend(p.cost);
                        }
                        Mend(n) if self.health < self.maximum => {
                            self.health = self.health.saturating_add(n).min(self.maximum);
                            self.spend(p.cost);
                        }
                        _ => {}
                    }
                }
                power.min(self.opponent)
            } else {
                0
            };
            self.opponent -= self.last_hit;
        } else {
            let damage = self.incoming(def, game);
            if let Some(p) = prayer
                && matches!(p.effect, Ward(_))
            {
                self.spend(p.cost);
            }
            self.last_hit = damage.min(self.health);
            self.health -= self.last_hit;
        }
        self.food_wait = self.food_wait.saturating_sub(1);
        self.turn += 1;
    }
}

fn take_one(state: &mut PlayerGameState, item_id: &str) -> bool {
    let Some(quantity) = state.inventory.get_mut(item_id).filter(|n| **n > 0) else {
        return false;
    };
    *quantity -= 1;
    if *quantity == 0 {
        state.inventory.remove(item_id);
    }
    true
}

pub fn restore_energy(
    run: &mut crate::protocol::Run,
    state: &mut PlayerGameState,
    game: &GameDefinitions,
    item_id: &str,
) -> bool {
    let Some(item) = game.items.iter().find(|item| item.id == item_id) else {
        return false;
    };
    let Some(amount) = item.run_energy.filter(|n| *n > 0) else {
        return false;
    };
    if run.energy >= 100. || !take_one(state, item_id) {
        return false;
    }
    state.sync_pack(game);
    let before = run.energy;
    run.energy = (before + f32::from(amount)).min(100.);
    state.journal.push(format!(
        "You {} {}. Run energy rises to {}%.",
        item.energy_action.label().to_lowercase(),
        item.name,
        run.energy.floor() as u8
    ));
    state
        .journal
        .drain(..state.journal.len().saturating_sub(32));
    true
}

pub fn eat(
    work: &mut [Work],
    actor: u64,
    state: &mut PlayerGameState,
    game: &GameDefinitions,
    item_id: &str,
) -> bool {
    let Some(bout) = work
        .iter_mut()
        .find(|w| w.owner == Some(actor))
        .and_then(|w| w.bout.as_mut())
    else {
        return false;
    };
    if bout.health == 0 || bout.health >= bout.maximum || bout.food_wait != 0 {
        return false;
    }
    let Some(item) = game.items.iter().find(|item| item.id == item_id) else {
        return false;
    };
    let Some(heal) = item.healing.filter(|n| *n > 0) else {
        return false;
    };
    if !take_one(state, item_id) {
        return false;
    }
    state.sync_pack(game);
    let restored = heal.min(bout.maximum - bout.health);
    bout.health += restored;
    bout.food_wait = 4;
    state
        .journal
        .push(format!("You eat {} and recover {restored} HP.", item.name));
    state
        .journal
        .drain(..state.journal.len().saturating_sub(32));
    true
}

pub fn toggle_prayer(work: &mut [Work], actor: u64, game: &GameDefinitions) {
    if let Some(bout) = work
        .iter_mut()
        .find(|w| w.owner == Some(actor))
        .and_then(|w| w.bout.as_mut())
        && bout.prayer_def(game).is_some_and(|p| bout.prayer >= p.cost)
    {
        bout.protected = !bout.protected;
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Outcome {
    Completed,
    Hit(HitProgress),
    Defeat,
}

pub fn finish(
    state: &mut PlayerGameState,
    game: &GameDefinitions,
    def: &InteractionDefinition,
    outcome: Outcome,
) -> bool {
    if let Outcome::Hit(hit) = outcome {
        return apply_reward(state, game, def, Some(hit));
    }
    if matches!(outcome, Outcome::Defeat) {
        state
            .journal
            .push("You lost the bout. Rest and try again.".into());
        state
            .journal
            .drain(..state.journal.len().saturating_sub(32));
        return false;
    }
    apply_interaction(state, game, def)
}

pub enum Start {
    Immediate,
    // The new bout took the queued opener. Clear it on the saved character.
    OpeningSpecial,
    TookOver(crate::protocol::Gathering),
    Waiting,
    Unavailable(String),
}

pub fn cancel(work: &mut Vec<Work>, player: u64) {
    work.retain_mut(|job| {
        if job.owner == Some(player) {
            return false;
        }
        if job.gathering_for(player) {
            if job.yielding() {
                return false;
            }
            // A cancelled series must leave the shared resource depleted.
            job.gathering = None;
        }
        true
    });
}

// Crafting benches support independent workers. Only gathering and other
// exclusive activities reserve a station against nearby players.
pub fn occupies(
    game: &GameDefinitions,
    job: &Work,
    def: &InteractionDefinition,
    player: u64,
) -> bool {
    if job.owner != Some(player) && def.batch_recipe() {
        return false;
    }
    job.interaction_id == def.id
        || def.resource.as_ref().is_some_and(|key| {
            game.interactions
                .iter()
                .any(|d| d.id == job.interaction_id && d.resource.as_ref() == Some(key))
        })
}

#[cfg(test)]
pub fn begin(
    game: &GameDefinitions,
    work: &mut Vec<Work>,
    player: u64,
    object: &str,
    def: &InteractionDefinition,
    state: &PlayerGameState,
) -> Start {
    begin_action(game, work, player, object, def, state, false)
}

pub fn blocking_job<'a>(
    game: &GameDefinitions,
    work: &'a [Work],
    player: u64,
    object: &str,
    def: &InteractionDefinition,
) -> Option<&'a Work> {
    work.iter()
        .find(|w| !w.yielding() && w.object_id == object && occupies(game, w, def, player))
}

/// Resolve only authored spells. A client may not cast an arbitrary station action.
pub fn begin_spell(
    game: &GameDefinitions,
    work: &mut Vec<Work>,
    actor: u64,
    state: &PlayerGameState,
    spell: &str,
    repeat: bool,
) -> bool {
    let Some(def) = game
        .interactions
        .iter()
        .find(|d| d.id == spell && d.spell_icon.is_some())
    else {
        return false;
    };
    if work
        .iter()
        .any(|w| w.owner == Some(actor) || w.gathering_for(actor))
        || def.repeat_count(&state.inventory) == 0
    {
        return false;
    }
    matches!(
        begin_action(game, work, actor, "", def, state, repeat),
        Start::Waiting
    )
}

// The interval after successful work is shared by all players. While someone
// is still working, or a batch is handing off, the site is not active yet.
impl crate::content::ActiveRequirement {
    pub(crate) fn active<'a>(&self, work: &'a [Work], object: &str) -> Option<&'a Work> {
        work.iter().find(|w| {
            w.object_id == object
                && w.interaction_id == self.interaction
                && w.owner.is_none()
                && w.gathering.is_none()
                && w.remaining > 0.
        })
    }

    pub fn progress(&self, work: &[Work]) -> (usize, Option<f32>) {
        let mut active = 0;
        let mut remaining = f32::INFINITY;
        for object in &self.objects {
            if let Some(job) = self.active(work, object) {
                active += 1;
                remaining = remaining.min(job.remaining);
            }
        }
        (
            active,
            (active > 0 && active == self.objects.len()).then_some(remaining),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Batch {
    #[default]
    Once,
    Maximum,
    Exact(u8),
}

impl From<bool> for Batch {
    fn from(repeat: bool) -> Self {
        if repeat { Self::Maximum } else { Self::Once }
    }
}

pub fn begin_action(
    game: &GameDefinitions,
    work: &mut Vec<Work>,
    player: u64,
    object: &str,
    def: &InteractionDefinition,
    state: &PlayerGameState,
    batch: impl Into<Batch>,
) -> Start {
    let batch = batch.into();
    if batch != Batch::Once && !def.repeatable() {
        return Start::Unavailable("That action cannot be repeated.".into());
    }
    if let Err(reason) = check_requirements(state, game, def) {
        return Start::Unavailable(reason);
    }
    // Check at the start. A window closing mid-animation honours the accepted action.
    if let Some(condition) = &def.requires_active
        && condition.progress(work).1.is_none()
    {
        return Start::Unavailable(condition.message.clone());
    }
    let total = match batch {
        Batch::Once => 1,
        Batch::Maximum => def.repeat_count(&state.inventory),
        Batch::Exact(n) => {
            if !(2..=def.rounds).contains(&n) {
                return Start::Unavailable("That batch size isn't available.".into());
            }
            if n > def.repeat_count(&state.inventory) {
                return Start::Unavailable(
                    "You no longer have enough supplies for that batch.".into(),
                );
            }
            n
        }
    };
    if total == 0 {
        return Start::Unavailable("You need more ingredients for this recipe.".into());
    }
    if let Some(job) = blocking_job(game, work, player, object, def) {
        return match job.owner {
            Some(id) if id == player => Start::Waiting,
            Some(_) if job.bout.is_some() => {
                Start::Unavailable("Someone else is facing this opponent.".into())
            }
            Some(_) => Start::Unavailable("Someone else is already working here.".into()),
            None => Start::Unavailable("Try again later.".into()),
        };
    }
    cancel(work, player);
    if def.duration_ms == 0 && def.bout.is_none() {
        return Start::Immediate;
    }
    // An explicit click takes priority over a queued round during the open window.
    // Only one gathering series can occupy a resource. cancel() above already
    // removed our own series, so a displaced worker is always another player.
    let displaced = work
        .iter()
        .position(|j| j.yielding() && j.object_id == object && occupies(game, j, def, player))
        .and_then(|index| work.remove(index).gathering);
    let mut bout = def.bout.as_ref().map(|b| Bout::new(state, game, b.health));
    let result = if let Some(b) = &mut bout
        && state.opening_special
        && b.special > 0
    {
        b.charged = true;
        Start::OpeningSpecial
    } else if let Some(series) = displaced {
        Start::TookOver(series)
    } else {
        Start::Waiting
    };
    let duration = game.work_ms(state, def);
    work.push(Work {
        work_ms: (duration != def.duration_ms).then_some(duration),
        gathering: (total > 1).then_some(crate::protocol::Gathering {
            total,
            player,
            completed: 0,
            yielding: false,
        }),
        bout,
        object_id: object.to_owned(),
        interaction_id: def.id.clone(),
        owner: Some(player),
        remaining: def.bout.as_ref().map_or(duration, |b| b.turn_ms) as f32 / 1000.,
    });
    result
}

const HANDOFF_SECONDS: f32 = 1.0;

impl Work {
    // Time to the final payout if no one else takes the resource. No recovery
    // follows the final round from this player's perspective.
    pub fn batch_time(&self, def: &InteractionDefinition) -> Option<(f32, f32)> {
        let series = self.gathering.as_ref()?;
        let duration = self.work_ms.unwrap_or(def.duration_ms) as f32 / 1000.;
        let recovery = def.recovery_ms as f32 / 1000.;
        let gap = if recovery > 0. {
            recovery + HANDOFF_SECONDS
        } else {
            0.
        };
        let cycle = duration + gap;
        let total = duration + cycle * f32::from(series.total.saturating_sub(1));
        let after_next = series.total.saturating_sub(series.completed + 1);
        let until_next = self.remaining
            + if self.owner.is_some() {
                0.
            } else if series.yielding {
                duration
            } else {
                duration + HANDOFF_SECONDS
            };
        Some((until_next + cycle * f32::from(after_next), total))
    }
}

#[cfg(test)]
pub fn advance(
    work: &mut Vec<Work>,
    dt: f32,
    game: &GameDefinitions,
    complete: impl FnMut(u64, &str, &InteractionDefinition, Outcome) -> bool,
) {
    advance_with_hits(work, &mut Vec::new(), dt, game, complete);
}

// Gameplay time comes from the world tick online and Bevy time in solo play.
pub fn advance_with_hits(
    work: &mut Vec<Work>,
    hits: &mut Vec<crate::protocol::Hit>,
    dt: f32,
    game: &GameDefinitions,
    mut complete: impl FnMut(u64, &str, &InteractionDefinition, Outcome) -> bool,
) {
    use crate::protocol::{Fighter, HIT_SECONDS, Hit};
    hits.retain_mut(|hit| {
        hit.remaining -= dt;
        hit.remaining > 0.
    });
    work.retain_mut(|job| {
        job.remaining -= dt;
        if job.remaining > 0.00001 {
            return true;
        }
        let Some(def) = game
            .interactions
            .iter()
            .find(|a| a.id == job.interaction_id)
        else {
            return false;
        };
        let Some(owner) = job.owner else {
            let Some(series) = job.gathering.as_mut() else {
                return false;
            };
            if series.yielding {
                series.yielding = false;
                job.owner = Some(series.player);
                job.remaining = job.work_ms.unwrap_or(def.duration_ms) as f32 / 1000.;
            } else {
                series.yielding = true;
                job.remaining = HANDOFF_SECONDS;
            }
            return true;
        };
        let mut outcome = Outcome::Completed;
        if let (Some(bout), Some(rules)) = (&mut job.bout, &def.bout) {
            let target = if bout.turn % 2 == 1 {
                Some(Fighter::Player(owner))
            } else if bout.will_strike() {
                Some(Fighter::Trainer(job.object_id.clone()))
            } else {
                None
            };
            let before = bout.opponent;
            bout.exchange(rules, game);
            if before > bout.opponent {
                outcome = Outcome::Hit(HitProgress {
                    health: rules.health,
                    remaining: bout.opponent,
                    damage: before - bout.opponent,
                });
            } else if bout.health == 0 {
                outcome = Outcome::Defeat;
            }
            if let Some(target) = target {
                hits.retain(|hit| hit.target != target);
                hits.push(Hit {
                    target,
                    amount: bout.last_hit,
                    remaining: HIT_SECONDS,
                });
            }
            if bout.health > 0 && bout.opponent > 0 {
                job.remaining += rules.turn_ms as f32 / 1000.;
                return !matches!(outcome, Outcome::Hit(_))
                    || complete(owner, &job.object_id, def, outcome);
            }
            job.bout = None;
        }
        if !complete(owner, &job.object_id, def, outcome) {
            return false;
        }
        if let Some(series) = &mut job.gathering {
            series.completed += 1;
            if series.completed >= series.total {
                job.gathering = None;
            } else if def.batch_recipe() {
                job.remaining = def.duration_ms as f32 / 1000.;
                return true;
            }
        }
        if def.recovery_ms == 0 {
            return false;
        }
        job.owner = None;
        job.remaining = def.recovery_ms as f32 / 1000.;
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_tiers_unlock_exactly_and_never_stack() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        for item in game.items.iter().filter(|i| i.upgrade.is_some() || i.loan) {
            state.inventory.insert(item.id.clone(), 2);
        }
        for item in &game.items {
            let Some(up) = &item.upgrade else { continue };
            let gate = LEVEL_XP[up.level as usize - 1];
            state.skill_xp.insert(up.skill.clone(), gate - 1);
            assert_ne!(game.packed_tool(&state, &up.base).unwrap().id, item.id);
            state.skill_xp.insert(up.skill.clone(), gate);
            assert_eq!(game.packed_tool(&state, &up.base).unwrap().id, item.id);
            assert!(
                game.unlocked_between(&up.skill, up.level - 1, up.level)
                    .any(|u| u.name() == item.name)
            );
            state.inventory.remove(&item.id);
            state.storage.insert(item.id.clone(), 2);
            assert_ne!(game.packed_tool(&state, &up.base).unwrap().id, item.id);
            state.storage.remove(&item.id);
            state.inventory.insert(item.id.clone(), 2);
        }
        let action = |id: &str| game.interactions.iter().find(|a| a.id == id).unwrap();
        state.skill_xp.insert("woodcraft".into(), LEVEL_XP[98]);
        let tree = action("cut_tamarind");
        assert_eq!(game.work_ms(&state, tree), 2150); // 3000 * .94 * .75 rounded up
        let mut jobs = vec![];
        begin_action(&game, &mut jobs, 9, "tree", tree, &state, true);
        let work = &jobs[0];
        assert_eq!(work.work_ms, Some(2150));
        let (left, total) = work.batch_time(tree).unwrap();
        assert!((total - (4. * 2.15 + 3. * 10.8)).abs() < 0.001);
        assert!((left - total).abs() < 0.001);
        state.inventory.clear();
        state.inventory.insert("hatchet".into(), 1);
        assert_eq!(game.work_ms(&state, tree), 2850);
        state.skill_xp.insert("woodcraft".into(), LEVEL_XP[44]);
        assert_eq!(game.work_ms(&state, tree), 2850);
        assert_eq!(game.work_ms(&state, action("cut_pine")), 4700);
        state.skill_xp.insert("fishing".into(), LEVEL_XP[98]);
        assert_eq!(game.work_ms(&state, action("fish_prawns")), 2300);
        assert_eq!(game.work_ms(&state, action("burn_tamarind")), 2400);
    }

    #[test]
    fn tools_and_level_thresholds_gate_gathering_and_its_rewards() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let action = |id: &str| game.interactions.iter().find(|a| a.id == id).unwrap();
        for def in game.interactions.iter().filter(|d| d.tool.is_some()) {
            let tool = def.tool.as_ref().unwrap();
            let loan = action(&format!("borrow_{tool}"));
            let mut state = PlayerGameState::default();
            let mut jobs = Vec::new();
            let (skill, level) = def.requirement.clone().unwrap_or_else(|| {
                (
                    if tool == "hatchet" {
                        "woodcraft"
                    } else {
                        "mining"
                    }
                    .into(),
                    1,
                )
            });
            let xp = LEVEL_XP[level as usize - 1];
            state.skill_xp.insert(skill.clone(), xp);
            // Supply ingredients before testing missing tools and level gates.
            for action in &def.actions {
                if let GameAction::ConsumeItem { item_id, amount } = action {
                    *state.inventory.entry(item_id.clone()).or_default() += amount;
                }
            }
            let supplies = state.inventory.clone();
            assert!(matches!(
                begin_action(&game, &mut jobs, 1, "site", def, &state, false),
                Start::Unavailable(_)
            ));
            assert!(jobs.is_empty());
            assert!(apply_interaction(&mut state, &game, loan));
            assert!(!apply_interaction(&mut state, &game, loan));
            assert!(matches!(
                begin_action(&game, &mut jobs, 1, "site", def, &state, false),
                Start::Waiting
            ));
            state
                .storage
                .insert(tool.clone(), state.inventory.remove(tool).unwrap());
            assert!(!apply_interaction(&mut state, &game, def));
            assert!(!apply_interaction(&mut state, &game, loan));
            assert_eq!(state.inventory, supplies);
            assert_eq!(state.skill_xp[&skill], xp);
            state
                .inventory
                .insert(tool.clone(), state.storage.remove(tool).unwrap());
            if level > 1 {
                state.skill_xp.insert(skill.clone(), xp - 1);
                assert!(!apply_interaction(&mut state, &game, def));
                state.skill_xp.insert(skill.clone(), xp);
            }
            assert!(apply_interaction(&mut state, &game, def));
            assert_eq!(state.inventory[tool], 1);
            assert!(state.skill_xp[&skill] > xp);
            if let Some(key) = def.id.strip_prefix("cut_")
                && key != "mulberry"
            {
                let burn = action(&format!("burn_{key}"));
                assert!(!apply_interaction(&mut state, &game, burn));
                state.skill_xp.insert("firemaking".into(), xp);
                assert!(apply_interaction(&mut state, &game, burn));
                assert_eq!(state.inventory.len(), if key == "old_teak" { 2 } else { 1 });
            }
        }
    }

    #[test]
    fn bait_limits_shared_casts_and_is_only_spent_on_success() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let fish = game
            .interactions
            .iter()
            .find(|a| a.id == "catch_silver_barb")
            .unwrap();
        let mut state = PlayerGameState::default();
        state.skill_xp.insert("fishing".into(), LEVEL_XP[4]);
        state.inventory.insert("rod".into(), 1);
        let mut jobs = vec![];
        for repeat in [false, true] {
            assert!(
                matches!(begin_action(&game,&mut jobs,1,"jetty",fish,&state,repeat),Start::Unavailable(reason) if reason.contains("Sticky Rice"))
            );
            assert!(jobs.is_empty());
        }
        state.inventory.insert("sticky_rice".into(), 2);
        assert!(matches!(
            begin_action(&game, &mut jobs, 1, "jetty", fish, &state, true),
            Start::Waiting
        ));
        assert_eq!(jobs[0].gathering.as_ref().unwrap().total, 2);
        cancel(&mut jobs, 1);
        assert_eq!(state.inventory["sticky_rice"], 2);
        assert!(apply_interaction(&mut state, &game, fish));
        assert_eq!(fish.repeat_count(&state.inventory), 1);
        assert!(apply_interaction(&mut state, &game, fish));
        assert!(!apply_interaction(&mut state, &game, fish));
        assert_eq!(state.inventory["rod"], 1);
        assert_eq!(state.inventory["silver_barb"], 2);
        assert_eq!(state.skill_xp["fishing"], LEVEL_XP[4] + 40);
    }

    #[test]
    fn steel_uses_both_inputs_atomically_without_requiring_mining() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|d| d.id == "make_steel_fitting")
            .unwrap();
        let mut state = PlayerGameState::default();
        let gate = LEVEL_XP[29];
        state.skill_xp.insert("smithing".into(), gate);
        state.inventory.insert("work_hammer".into(), 1);
        state.inventory.insert("coal".into(), 3);
        assert_eq!(def.repeat_count(&state.inventory), 0);
        assert!(!apply_interaction(&mut state, &game, def));
        assert_eq!(state.inventory["coal"], 3);
        assert_eq!(state.skill_xp["smithing"], gate);
        state.inventory.insert("iron_fitting".into(), 2);
        assert_eq!(def.repeat_count(&state.inventory), 2);
        for _ in 0..2 {
            assert!(apply_interaction(&mut state, &game, def));
        }
        assert_eq!(state.inventory["coal"], 1);
        assert!(!state.inventory.contains_key("iron_fitting"));
        assert_eq!(state.inventory["steel_fitting"], 2);
        assert_eq!(state.inventory["work_hammer"], 1);
        assert_eq!(state.skill_xp["smithing"], gate + 96);
        assert!(!state.skill_xp.contains_key("mining"));
    }

    #[test]
    fn diary_stamps_require_success_and_announce_completion_once() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let action = |id: &str| game.interactions.iter().find(|a| a.id == id).unwrap();
        assert!(!apply_interaction(
            &mut state,
            &game,
            action("paint_parasol")
        ));
        assert!(!apply_interaction(&mut state, &game, action("tag_indigo")));
        assert!(state.diary_stamps.is_empty());
        state.diary_stamps.extend(
            game.diary
                .iter()
                .filter(|d| d.action != "pick_tea")
                .map(|d| d.action.clone()),
        );
        for _ in 0..2 {
            assert!(apply_interaction(&mut state, &game, action("pick_tea")));
        }
        assert_eq!(state.inventory["tea_tips"], 2);
        assert_eq!(
            state
                .journal
                .iter()
                .filter(|s| s.as_str() == "Music unlocked - Tea Terrace")
                .count(),
            1
        );
        assert_eq!(state.diary_stamps.len(), game.diary.len());
        assert_eq!(
            state
                .journal
                .iter()
                .filter(|s| s.starts_with("City diary complete"))
                .count(),
            1
        );
    }

    #[test]
    fn newly_available_prayers_spells_and_station_actions_are_announced_once() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let grant = |state: &mut PlayerGameState, id: &str, level: usize| {
            let xp = state.skill_xp.get(id).copied().unwrap_or_default();
            execute(
                state,
                &game,
                &[GameAction::GrantExperience {
                    skill_id: id.into(),
                    amount: LEVEL_XP[level - 1] - xp,
                }],
                false,
                None,
            )
            .unwrap();
        };
        grant(&mut state, "prayer", 7);
        grant(&mut state, "prayer", 8);
        grant(&mut state, "sak_yant", 9);
        grant(&mut state, "sak_yant", 10);
        grant(&mut state, "fishing", 2);
        assert_eq!(
            state
                .journal
                .iter()
                .filter_map(|line| line.strip_prefix("Unlocked "))
                .collect::<Vec<_>>(),
            [
                "Tiger Spirit",
                "River Blessing",
                "Hearth Glow",
                "Sun Smelt",
                "Naga Tide",
                "Haul with basket"
            ]
        );
        assert_eq!(
            game.unlocked_between("sak_yant", 32, 99)
                .map(|u| u.level())
                .collect::<Vec<_>>(),
            [40, 52, 65, 78, 96]
        );
        assert!(game.unlocked_between("sak_yant", 96, 99).next().is_none());
        assert_eq!(state.unread_unlocks.len(), 6);
        let seen = vec!["activity:haul_prawns".into(), "prayer:tiger".into()];
        assert!(!state.read_unlocks(&vec!["prayer:tiger".into(); 5]));
        assert!(state.read_unlocks(&seen));
        assert!(!state.read_unlocks(&seen));
        assert_eq!(state.unread_unlocks.len(), 4);
        assert!(state.unread_unlocks.contains("activity:spell_sun"));
    }

    #[test]
    fn equipment_panel_projects_trained_levels_and_next_bout() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        for (skill, level) in [
            ("muay_thai", 13),
            ("strength", 7),
            ("defence", 10),
            ("vitality", 9),
        ] {
            state.skill_xp.insert(skill.into(), LEVEL_XP[level - 1]);
        }
        assert_eq!(bout_stats(&state, &game), (9, 3));
        state.inventory.insert("boxing_wraps".into(), 1);
        assert!(state.set_worn(&game, "boxing_wraps", true));
        let preview = bout_stats(&state, &game);
        assert_eq!(preview, (9, 4));
        let bout = Bout::new(&state, &game, 16);
        assert_eq!(preview, (bout.power, bout.guard));
        assert_eq!(bout.maximum, 20);
    }

    #[test]
    fn prayer_selection_respects_level_ownership_cost_and_turns() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let mut jobs = vec![];
        let choose = |id: &str| crate::protocol::CombatInput::Prayer { id: id.into() };
        for invalid in ["tiger", "missing"] {
            assert!(!combat_input(
                &game,
                &mut state,
                &mut jobs,
                1,
                choose(invalid)
            ));
        }
        assert_eq!(state.quick_prayer(&game).unwrap().id, "lotus");
        state.skill_xp.insert("prayer".into(), LEVEL_XP[11]);
        assert!(combat_input(
            &game,
            &mut state,
            &mut jobs,
            1,
            choose("tiger")
        ));
        let def = game
            .interactions
            .iter()
            .find(|d| d.id == "spar_red")
            .unwrap();
        let rules = def.bout.as_ref().unwrap();
        begin(&game, &mut jobs, 1, "trainer", def, &state);
        toggle_prayer(&mut jobs, 2, &game);
        let b = jobs[0].bout.as_mut().unwrap();
        assert!(!b.protected);
        assert_eq!(b.prayer_id, "tiger");
        b.prayer = 4;
        toggle_prayer(&mut jobs, 1, &game);
        let b = jobs[0].bout.as_mut().unwrap();
        b.exchange(rules, &game);
        assert_eq!((b.last_hit, b.prayer), (5, 3));
        assert!(combat_input(
            &game,
            &mut state,
            &mut jobs,
            1,
            choose("naga")
        ));
        let b = jobs[0].bout.as_mut().unwrap();
        assert_eq!(b.incoming(rules, &game), 0);
        b.exchange(rules, &game);
        assert_eq!((b.last_hit, b.prayer, b.protected), (0, 1, false));
        toggle_prayer(&mut jobs, 1, &game);
        assert!(!jobs[0].bout.as_ref().unwrap().protected);
        assert!(combat_input(
            &game,
            &mut state,
            &mut jobs,
            1,
            choose("river")
        ));
        let b = jobs[0].bout.as_mut().unwrap();
        b.exchange(rules, &game);
        assert_eq!(b.prayer, 1); // No healing at full health.
        b.exchange(rules, &game);
        assert_eq!(b.health, 8);
        b.manual = true;
        b.exchange(rules, &game);
        assert_eq!((b.health, b.prayer), (8, 1)); // No strike queued.
        b.exchange(rules, &game);
        b.queued = true;
        b.exchange(rules, &game);
        assert_eq!((b.health, b.prayer, b.protected), (8, 0, false));
        assert!(!combat_input(
            &game,
            &mut state,
            &mut jobs,
            1,
            choose("lotus")
        ));
        assert_eq!(state.quick_prayer.as_deref(), Some("river"));
    }

    #[test]
    fn seal_levels_gate_inscription_and_casting_independently() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        for (key, rc, rx, magic, mx, input, output, count) in [
            ("wind", 10, 25, 20, 29, "saa_paper", "paper_kite", 1),
            ("tide", 20, 36, 26, 35, "river_prawn", "prawn_curry", 2),
            ("rain", 35, 48, 40, 50, "sticky_rice", "sweet_rice", 3),
            ("dawn", 50, 66, 52, 66, "gold", "gold_leaf", 2),
            ("mountain", 65, 85, 65, 85, "blue_ore", "blue_ingot", 2),
            ("lunar", 80, 105, 78, 106, "silver_wire", "silver_thread", 3),
            (
                "eclipse",
                95,
                135,
                96,
                145,
                "temple_crystal",
                "shrine_chime",
                2,
            ),
        ] {
            let inscribe = game
                .interactions
                .iter()
                .find(|d| d.id == format!("inscribe_{key}"))
                .unwrap();
            let seal = format!("{key}_seal");
            let spell = format!("cast_{key}");
            let mut s = PlayerGameState::default();
            let mut work = vec![];
            let threshold = LEVEL_XP[rc - 1];
            s.skill_xp.insert("runecraft".into(), threshold - 1);
            s.inventory.insert("seal_stylus".into(), 1);
            s.inventory.insert("blank_tablet".into(), 1);
            assert!(!apply_interaction(&mut s, &game, inscribe));
            s.skill_xp.insert("runecraft".into(), threshold);
            s.inventory.remove("seal_stylus");
            assert!(!apply_interaction(&mut s, &game, inscribe));
            s.inventory.insert("seal_stylus".into(), 1);
            assert!(apply_interaction(&mut s, &game, inscribe));
            assert_eq!(s.skill_xp["runecraft"], threshold + rx);
            assert_eq!(s.inventory[&seal], 1);
            assert_eq!(s.inventory["seal_stylus"], 1);
            assert!(!s.inventory.contains_key("blank_tablet"));
            let level = LEVEL_XP[magic - 1];
            s.skill_xp.insert("sak_yant".into(), level - 1);
            s.inventory.insert(input.into(), count);
            assert!(!begin_spell(&game, &mut work, 1, &s, &spell, false));
            s.skill_xp.insert("sak_yant".into(), level);
            assert!(begin_spell(&game, &mut work, 1, &s, &spell, false));
            advance(&mut work, 1., &game, |_, _, _, _| panic!("early cast"));
            cancel(&mut work, 1);
            assert_eq!(s.inventory[&seal], 1);
            assert!(begin_spell(&game, &mut work, 1, &s, &spell, false));
            advance(&mut work, 5., &game, |_, _, d, outcome| {
                finish(&mut s, &game, d, outcome)
            });
            assert_eq!(s.inventory[output], count);
            assert_eq!(s.skill_xp["sak_yant"], level + mx);
            assert!(!s.inventory.contains_key(&seal));
            assert!(!s.inventory.contains_key(input));
            s.inventory.insert(input.into(), count);
            assert!(!begin_spell(&game, &mut work, 1, &s, &spell, false));
        }
    }

    #[test]
    fn spells_are_personal_timed_transactions() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let mut work = Vec::new();
        state.inventory.insert("copper".into(), 6);
        for id in ["smelt", "spell_dew", "spell_sun", "unknown"] {
            assert!(!begin_spell(&game, &mut work, 1, &state, id, false));
        }
        assert!(work.is_empty());
        state.skill_xp.insert("sak_yant".into(), LEVEL_XP[9]);
        assert!(begin_spell(&game, &mut work, 1, &state, "spell_sun", true));
        assert!(!begin_spell(
            &game,
            &mut work,
            1,
            &state,
            "spell_sun",
            false
        ));
        assert!(begin_spell(&game, &mut work, 2, &state, "spell_sun", false));
        assert_eq!(work.len(), 2);
        assert_eq!(work[0].gathering.as_ref().unwrap().total, 3);
        advance(&mut work, 1., &game, |_, _, _, _| panic!("early reward"));
        cancel(&mut work, 2);
        advance(&mut work, 1.3, &game, |owner, _, def, outcome| {
            assert_eq!(owner, 1);
            finish(&mut state, &game, def, outcome)
        });
        assert_eq!(state.inventory["copper"], 4);
        assert_eq!(state.inventory["ingot"], 1);
        assert_eq!(state.skill_xp["sak_yant"], LEVEL_XP[9] + 18);
        assert_eq!(state.pack_slots.iter().flatten().count(), 2);
        // Another transaction consumes one reagent before the cast completes.
        cancel(&mut work, 1);
        state.skill_xp.insert("sak_yant".into(), LEVEL_XP[16]);
        state.inventory.insert("saa_paper".into(), 1);
        assert!(begin_spell(
            &game,
            &mut work,
            1,
            &state,
            "spell_gold",
            false
        ));
        state.inventory.remove("saa_paper");
        advance(&mut work, 3., &game, |_, _, d, outcome| {
            finish(&mut state, &game, d, outcome)
        });
        assert!(work.is_empty());
        assert_eq!(state.inventory["ingot"], 1);
        assert!(!state.inventory.contains_key("baht"));
        assert_eq!(state.skill_xp["sak_yant"], LEVEL_XP[16]);
    }

    #[test]
    fn combat_magic_locks_discipline_and_leaves_melee_training_intact() {
        use crate::protocol::CombatInput::*;
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let find = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let mut state = PlayerGameState::default();
        state.inventory.insert("boxing_wraps".into(), 1);
        assert!(state.set_worn(&game, "boxing_wraps", true));
        let mut work = vec![];
        let spell = |id: &str| Autocast {
            spell: Some(id.into()),
        };
        let hook = || Style {
            category: "wraps".into(),
            style: "hook".into(),
        };
        assert!(combat_input(&game, &mut state, &mut work, 1, hook()));
        for invalid in ["tide", "flare", "spell_dew", "unknown"] {
            assert!(!combat_input(
                &game,
                &mut state,
                &mut work,
                1,
                spell(invalid)
            ));
        }
        assert!(combat_input(
            &game,
            &mut state,
            &mut work,
            1,
            spell("spark")
        ));
        assert_eq!(bout_stats(&state, &game), (3, 1));
        state.skill_xp.insert("sak_yant".into(), LEVEL_XP[9]);
        assert!(combat_input(&game, &mut state, &mut work, 1, spell("tide")));
        assert_eq!(bout_stats(&state, &game), (6, 3));
        assert!(apply_interaction(&mut state, &game, find("practice_bag")));
        assert_eq!(state.skill_xp["strength"], 12);
        begin(&game, &mut work, 1, "kru_dao", find("spar_red"), &state);
        let b = work[0].bout.as_ref().unwrap();
        assert_eq!(b.spell.as_deref(), Some("tide"));
        assert_eq!(b.special, 0);
        for invalid in [hook(), spell("spark"), Autocast { spell: None }] {
            assert!(!combat_input(&game, &mut state, &mut work, 1, invalid));
        }
        for _ in 0..5 {
            advance(&mut work, 1., &game, |_, _, d, outcome| {
                finish(&mut state, &game, d, outcome)
            });
        }
        assert_eq!(state.skill_xp["sak_yant"], LEVEL_XP[9] + 60);
        assert_eq!(state.skill_xp["strength"], 12);
        assert_eq!(state.skill_xp["vitality"], 25);
        assert!(combat_input(&game, &mut state, &mut work, 1, hook()));
        assert!(state.autocast.is_none());
        assert_eq!(state.combat(&game).unwrap().1.id, "hook");
    }

    #[test]
    fn exchanges_report_actual_damage_blocks_skips_and_decisive_hits() {
        use crate::protocol::{Fighter, HIT_SECONDS};
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|d| d.id == "spar_red")
            .unwrap();
        let mut state = PlayerGameState::default();
        state.manual_combat = true;
        let mut work = vec![];
        let mut hits = vec![];
        begin(&game, &mut work, 1, "kru_dao", def, &state);
        toggle_prayer(&mut work, 1, &game);
        let step = |work: &mut Vec<Work>, hits: &mut Vec<crate::protocol::Hit>, dt| {
            advance_with_hits(work, hits, dt, &game, |_, _, _, result| {
                !matches!(result, Outcome::Defeat)
            });
        };
        step(&mut work, &mut hits, 1.);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].target, Fighter::Trainer("kru_dao".into()));
        assert_eq!(hits[0].amount, 3);
        step(&mut work, &mut hits, 1.);
        assert_eq!(hits[0].target, Fighter::Player(1));
        assert_eq!(hits[0].amount, 0);
        step(&mut work, &mut hits, 1.);
        assert!(hits.is_empty()); // Manual turn skipped, no false block.
        work[0].bout.as_mut().unwrap().health = 1;
        step(&mut work, &mut hits, 1.);
        assert!(work.is_empty());
        assert_eq!(hits[0].target, Fighter::Player(1));
        assert_eq!(hits[0].amount, 1);
        step(&mut work, &mut hits, HIT_SECONDS);
        assert!(hits.is_empty());
        begin(&game, &mut work, 1, "kru_dao", def, &state);
        work[0].bout.as_mut().unwrap().opponent = 2;
        step(&mut work, &mut hits, 1.);
        assert!(work[0].bout.is_none());
        assert_eq!(hits[0].amount, 2);
        step(&mut work, &mut hits, HIT_SECONDS);
        assert!(hits.is_empty());
    }

    #[test]
    fn gear_bonus_is_fixed_at_bout_start() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut s = PlayerGameState::default();
        s.inventory.insert("boxing_wraps".into(), 1);
        assert!(s.set_worn(&game, "boxing_wraps", true));
        let bout = Bout::new(&s, &game, 16);
        assert!(s.set_worn(&game, "boxing_wraps", false));
        assert_eq!(bout.guard, 1);
        assert_eq!(Bout::new(&s, &game, 16).guard, 0);
    }

    #[test]
    fn festival_workshops_require_each_level_tool_and_supply_and_keep_the_hammer() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        for (item, level, xp, supplies) in [
            ("bamboo_pins", 10, 18, &["bamboo"][..]),
            ("rain_ribs", 25, 45, &["bamboo_pins", "rain_log"]),
            ("teak_frame", 40, 65, &["bamboo_pins", "teak_log"]),
            (
                "festival_kite",
                55,
                95,
                &["rain_ribs", "pine_log", "saa_paper"],
            ),
            (
                "padauk_canopy",
                70,
                130,
                &["rain_ribs", "padauk_log", "raw_silk"],
            ),
            (
                "ceremonial_fan",
                85,
                175,
                &["teak_frame", "shed_plumes", "river_silk"],
            ),
            (
                "spirit_glider",
                95,
                210,
                &["festival_kite", "agarwood_log", "river_silk"],
            ),
        ] {
            let def = game
                .interactions
                .iter()
                .find(|d| d.id == format!("make_{item}"))
                .unwrap();
            let gate = LEVEL_XP[level - 1];
            let mut state = PlayerGameState::default();
            state.skill_xp.insert("fletching".into(), gate - 1);
            state.inventory.insert("work_hammer".into(), 1);
            for &id in supplies {
                state.inventory.insert(id.into(), 1);
            }
            assert!(matches!(begin(&game, &mut vec![], 1, "test", def, &state),
                Start::Unavailable(reason) if reason.contains(&format!("level {level} Fletching"))));
            state.skill_xp.insert("fletching".into(), gate);
            for &id in supplies.iter().chain(["work_hammer"].iter()) {
                state.inventory.remove(id);
                let before = state.inventory.clone();
                assert!(!apply_interaction(&mut state, &game, def));
                assert_eq!(state.inventory, before);
                assert_eq!(state.skill_xp["fletching"], gate);
                state.inventory.insert(id.into(), 1);
            }
            assert_eq!(def.repeat_count(&state.inventory), 1);
            assert!(apply_interaction(&mut state, &game, def));
            assert_eq!(state.inventory.len(), 2);
            assert_eq!(state.inventory[item], 1);
            assert_eq!(state.inventory["work_hammer"], 1);
            assert_eq!(state.skill_xp["fletching"], gate + xp);
            assert_eq!(state.set_worn(&game, item, true), level >= 55);
        }
    }

    #[test]
    fn temple_herbs_require_exact_levels_and_a_jar_per_finished_round() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        for (key, level, harvest, xp, energy) in [
            ("ginger", 8, 8, 30, 35.),
            ("lemongrass", 18, 11, 42, 40.),
            ("indigo", 30, 14, 58, 50.),
            ("camphor", 45, 18, 85, 60.),
            ("lotus", 60, 23, 115, 70.),
            ("jasmine", 75, 28, 145, 85.),
            ("moon", 90, 36, 190, 100.),
        ] {
            let find = |prefix| {
                game.interactions
                    .iter()
                    .find(|d| d.id == format!("{prefix}_{key}"))
                    .unwrap()
            };
            let pick = find("pick");
            let mix = find("prepare");
            let herb = format!("herb_{key}");
            let product = format!("jar_{key}");
            let mut state = PlayerGameState::default();
            let gate = LEVEL_XP[level - 1];
            state.skill_xp.insert("herblore".into(), gate - 1);
            state.inventory.insert(herb.clone(), 1);
            state.inventory.insert("clay_jar".into(), 1);
            for def in [pick, mix] {
                assert!(matches!(begin(&game, &mut vec![], 1, "test", def, &state),
                    Start::Unavailable(reason) if reason.contains(&format!("level {level} Herblore"))));
            }
            state.skill_xp.insert("herblore".into(), gate);
            assert!(apply_interaction(&mut state, &game, pick));
            assert_eq!(state.skill_xp["herblore"], gate + harvest);
            assert_eq!(mix.repeat_count(&state.inventory), 1);
            assert_eq!(game.recipes_for(&herb, "clay_jar").count(), 1);
            assert!(apply_interaction(&mut state, &game, mix));
            assert!(!apply_interaction(&mut state, &game, mix));
            assert_eq!(state.skill_xp["herblore"], gate + harvest + xp);
            assert_eq!(state.inventory[&herb], 1);
            assert!(!state.inventory.contains_key("clay_jar"));
            let mut run = crate::protocol::Run::default();
            assert!(!restore_energy(&mut run, &mut state, &game, &product));
            assert_eq!(state.inventory[&product], 1);
            run.energy = 0.;
            assert!(restore_energy(&mut run, &mut state, &game, &product));
            assert_eq!(run.energy, energy);
            assert!(!state.inventory.contains_key(&product));
        }
    }

    #[test]
    fn energy_items_require_stock_and_room_to_recover() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let mut run = crate::protocol::Run::default();
        state.inventory.insert("balm".into(), 2);
        state.inventory.insert("baht".into(), 1);
        assert!(!restore_energy(&mut run, &mut state, &game, "balm"));
        assert_eq!(state.inventory["balm"], 2);
        run.energy = 60.;
        assert!(!restore_energy(&mut run, &mut state, &game, "baht"));
        assert!(!restore_energy(&mut run, &mut state, &game, "unknown"));
        assert_eq!(state.inventory["baht"], 1);
        assert!(restore_energy(&mut run, &mut state, &game, "balm"));
        assert_eq!(run.energy, 90.);
        assert_eq!(state.inventory["balm"], 1);
        assert!(restore_energy(&mut run, &mut state, &game, "balm"));
        assert_eq!(run.energy, 100.);
        assert!(!state.inventory.contains_key("balm"));
        run.energy = 10.;
        assert!(!restore_energy(&mut run, &mut state, &game, "balm"));
        assert_eq!(run.energy, 10.);
    }

    #[test]
    fn travel_estimate_counts_turns_and_the_remaining_energy_budget() {
        let mut route = crate::navigation::Route::default();
        route.points = vec![bevy_math::Vec2::new(3., 4.), bevy_math::Vec2::new(3., 0.)];
        assert_eq!(route.remaining_distance(bevy_math::Vec2::ZERO), 7.);
        assert_eq!(route.remaining_distance(bevy_math::Vec2::X), 6.);
        route.points.clear();
        assert_eq!(route.remaining_distance(bevy_math::Vec2::X), 0.);
        let mut run = crate::protocol::Run::default();
        let distance = 10. * crate::navigation::SPEED;
        assert_eq!(run.travel_seconds(distance), 10.);
        run.toggle();
        assert_eq!(run.travel_seconds(distance), 5.);
        run.energy = 10.;
        assert_eq!(run.travel_seconds(distance), 8.);
    }

    #[test]
    fn running_spends_only_while_moving_and_footwork_speeds_recovery() {
        let mut state = PlayerGameState::default();
        let mut run = crate::protocol::Run::default();
        assert_eq!(run.movement_time(1.), 1.);
        run.toggle();
        run.update(10., false, &state);
        assert_eq!(run.energy, 100.);
        assert_eq!(run.movement_time(1.), 2.);
        run.update(19.75, true, &state);
        assert_eq!(run.movement_time(1.), 1.25);
        run.update(1., true, &state);
        assert_eq!(run.energy, 0.);
        assert!(!run.enabled);
        run.update(2., true, &state);
        assert_eq!(run.energy, 4.);
        run.toggle();
        assert!(!run.enabled);
        state.skill_xp.insert("agility".into(), 13_034_431);
        run.update(1., false, &state);
        assert_eq!(run.energy, 8.);
        run.toggle();
        assert!(run.enabled);
        run.update(60., false, &state);
        assert_eq!(run.energy, 100.);
    }

    #[test]
    fn exact_batches_respect_stock_and_the_authored_limit() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|i| i.id == "roast_rice")
            .unwrap();
        let mut state = PlayerGameState::default();
        let mut jobs = vec![];
        state.inventory.insert("bamboo".into(), 14);
        for (stock, count) in [(14, 0), (14, 1), (14, 11), (14, 255), (4, 5)] {
            state.inventory.insert("sticky_rice".into(), stock);
            assert!(matches!(
                begin_action(
                    &game,
                    &mut jobs,
                    1,
                    "bend_fire",
                    def,
                    &state,
                    Batch::Exact(count)
                ),
                Start::Unavailable(_)
            ));
            assert!(jobs.is_empty());
        }
        assert!(matches!(
            begin_action(
                &game,
                &mut jobs,
                1,
                "bend_fire",
                def,
                &state,
                Batch::Exact(3)
            ),
            Start::Waiting
        ));
        for _ in 0..4 {
            advance(&mut jobs, 2.7, &game, |_, _, def, outcome| {
                finish(&mut state, &game, def, outcome)
            });
        }
        assert!(jobs.is_empty());
        assert_eq!(state.inventory["bamboo"], 11);
        assert_eq!(state.inventory["sticky_rice"], 1);
        assert_eq!(state.inventory["khao_lam"], 3);
        assert_eq!(state.skill_xp["street_wok"], 72);
    }

    #[test]
    fn recipe_limits_and_interrupted_batches() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let find = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let recipe = find("fold_lantern");
        let mut state = PlayerGameState::default();
        let mut jobs = vec![];
        state.inventory.insert("bamboo".into(), 23);
        assert!(matches!(
            begin_action(&game, &mut jobs, 1, "table", recipe, &state, true),
            Start::Unavailable(_)
        ));
        assert!(jobs.is_empty());
        assert_eq!(find("weave_basket").repeat_count(&state.inventory), 10);
        state.inventory.insert("bamboo".into(), 5);
        assert_eq!(find("pair_baskets").repeat_count(&state.inventory), 2);
        assert!(matches!(
            begin_action(
                &game,
                &mut jobs,
                1,
                "table",
                find("pair_baskets"),
                &state,
                true
            ),
            Start::Unavailable(_)
        ));
        state.inventory.insert("saa_paper".into(), 3);
        assert_eq!(recipe.repeat_count(&state.inventory), 3);
        let mut combined = recipe.clone();
        combined.actions.push(GameAction::ConsumeItem {
            item_id: "bamboo".into(),
            amount: 2,
        });
        assert_eq!(combined.repeat_count(&state.inventory), 1);
        for player in [1, 2, 1] {
            assert!(matches!(
                begin_action(&game, &mut jobs, player, "table", recipe, &state, true),
                Start::Waiting
            ));
        }
        assert_eq!(jobs.len(), 2);
        advance(&mut jobs, 1., &game, |_, _, _, _| panic!("paid early"));
        cancel(&mut jobs, 2);
        assert_eq!(jobs.len(), 1);
        advance(&mut jobs, 1.5, &game, |id, _, def, outcome| {
            assert_eq!(id, 1);
            finish(&mut state, &game, def, outcome)
        });
        assert_eq!(state.inventory["saa_paper"], 2);
        assert_eq!(state.inventory["bamboo"], 4);
        assert_eq!(jobs[0].gathering.as_ref().unwrap().completed, 1);
        let (left, total) = jobs[0].batch_time(recipe).unwrap();
        let duration = recipe.duration_ms as f32 / 1000.;
        assert_eq!((left, total), (2. * duration, 3. * duration));
        // A change to the pack during work must not leave a partial charge.
        state.inventory.remove("bamboo");
        advance(&mut jobs, 2.5, &game, |_, _, def, outcome| {
            finish(&mut state, &game, def, outcome)
        });
        assert!(jobs.is_empty());
        assert_eq!(state.inventory["saa_paper"], 2);
        assert_eq!(state.inventory["boat_lantern"], 1);
        assert_eq!(state.skill_xp["crafting"], 26);
    }

    #[test]
    fn gathering_pays_once_per_round_and_then_stops() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let trap = game
            .interactions
            .iter()
            .find(|i| i.id == "fish_prawns")
            .unwrap();
        let mut jobs = Vec::new();
        let mut state = PlayerGameState::default();
        begin_action(&game, &mut jobs, 1, "trap", trap, &state, true);
        let timing = |job: &Work, expected: f32| {
            let (left, total) = job.batch_time(trap).unwrap();
            assert!((left - expected).abs() < 0.001);
            assert!((total - 23.6).abs() < 0.001);
        };
        timing(&jobs[0], 23.6);
        for round in 1u32..=3 {
            assert_eq!(jobs[0].owner, Some(1));
            advance(&mut jobs, 2.4, &game, |_, _, def, outcome| {
                finish(&mut state, &game, def, outcome)
            });
            assert_eq!(state.inventory["river_prawn"], round);
            assert_eq!(state.skill_xp["fishing"], u64::from(round) * 15);
            assert_eq!(jobs[0].owner, None);
            if round == 1 {
                timing(&jobs[0], 21.2);
            }
            if round == 3 {
                assert!(jobs[0].batch_time(trap).is_none());
            }
            advance(&mut jobs, 7.2, &game, |_, _, _, _| {
                panic!("paid during recovery")
            });
            if round < 3 {
                assert!(jobs[0].yielding());
                timing(&jobs[0], if round == 1 { 14. } else { 3.4 });
                advance(&mut jobs, 1., &game, |_, _, _, _| {
                    panic!("paid during handoff")
                });
            }
        }
        assert!(jobs.is_empty());
    }

    #[test]
    fn shared_window_needs_both_completed_sites_and_checks_only_at_start() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let method = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let light = method("light_guardian");
        let blessing = method("twin_blessing");
        let state = PlayerGameState::default();
        let mut jobs = Vec::new();
        let offer = |work: &mut Vec<Work>| begin(&game, work, 3, "lotus-altar", blessing, &state);
        let window = blessing.requires_active.as_ref().unwrap();
        assert!(matches!(offer(&mut jobs), Start::Unavailable(_)));
        begin(&game, &mut jobs, 1, "jade_yak", light, &state);
        advance(&mut jobs, 2., &game, |_, _, _, _| true);
        begin(&game, &mut jobs, 2, "indigo_yak", light, &state);
        assert_eq!(window.progress(&jobs), (1, None));
        assert!(matches!(offer(&mut jobs), Start::Unavailable(_)));
        advance(&mut jobs, 2., &game, |_, _, _, _| true);
        assert_eq!(window.progress(&jobs), (2, Some(38.)));
        advance(&mut jobs, 37., &game, |_, _, _, _| true);
        assert!(matches!(offer(&mut jobs), Start::Waiting));
        let mut player = PlayerGameState::default();
        advance(&mut jobs, 3., &game, |id, _, def, _| {
            assert_eq!(id, 3);
            apply_interaction(&mut player, &game, def)
        });
        assert_eq!(player.skill_xp["prayer"], 46);
        assert_eq!(window.progress(&jobs), (0, None));
        jobs.clear();
        assert!(matches!(offer(&mut jobs), Start::Unavailable(_)));
    }

    #[test]
    fn waiting_does_not_reserve_a_resource() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let trap = game
            .interactions
            .iter()
            .find(|i| i.id == "fish_prawns")
            .unwrap();
        let state = PlayerGameState::default();
        let mut jobs = Vec::new();
        let single = game.interactions.iter().find(|i| i.rounds == 0).unwrap();
        assert!(matches!(
            begin_action(&game, &mut jobs, 1, "other", single, &state, true),
            Start::Unavailable(_)
        ));
        begin_action(&game, &mut jobs, 1, "trap", trap, &state, true);
        advance(&mut jobs, 2.4, &game, |_, _, _, _| true);
        let mut stopped = jobs.clone();
        cancel(&mut stopped, 1);
        assert_eq!(stopped[0].remaining, jobs[0].remaining);
        assert!(stopped[0].gathering.is_none());
        advance(&mut jobs, 7.2, &game, |_, _, _, _| unreachable!());
        let mut stopped = jobs.clone();
        cancel(&mut stopped, 1);
        assert!(stopped.is_empty());
        let mut own = jobs.clone();
        assert!(matches!(
            begin(&game, &mut own, 1, "trap", trap, &state),
            Start::Waiting
        ));
        let Start::TookOver(series) = begin(&game, &mut jobs, 2, "trap", trap, &state) else {
            panic!("missing interrupted worker");
        };
        assert_eq!((series.player, series.completed, series.total), (1, 1, 3));
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].owner, Some(2));
        assert!(jobs[0].gathering.is_none());
    }

    #[test]
    fn only_a_successful_action_starts_resource_recovery() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let trap = game
            .interactions
            .iter()
            .find(|i| i.id == "fish_prawns")
            .unwrap();
        let mut jobs = Vec::new();
        begin(
            &game,
            &mut jobs,
            1,
            "trap",
            trap,
            &PlayerGameState::default(),
        );
        advance(&mut jobs, 1., &game, |_, _, _, _| panic!("paid early"));
        let remaining = jobs[0].remaining;
        begin(
            &game,
            &mut jobs,
            1,
            "trap",
            trap,
            &PlayerGameState::default(),
        );
        assert_eq!(remaining, jobs[0].remaining);
        assert!(matches!(
            begin(
                &game,
                &mut jobs,
                2,
                "trap",
                trap,
                &PlayerGameState::default()
            ),
            Start::Unavailable(_)
        ));
        cancel(&mut jobs, 1);
        begin(
            &game,
            &mut jobs,
            2,
            "trap",
            trap,
            &PlayerGameState::default(),
        );
        advance(&mut jobs, 3., &game, |_, _, _, _| false);
        assert!(jobs.is_empty());
        begin(
            &game,
            &mut jobs,
            2,
            "trap",
            trap,
            &PlayerGameState::default(),
        );
        advance(&mut jobs, 3., &game, |id, _, _, _| id == 2);
        assert!(jobs[0].owner.is_none());
        assert!(matches!(
            begin(
                &game,
                &mut jobs,
                1,
                "trap",
                trap,
                &PlayerGameState::default()
            ),
            Start::Unavailable(_)
        ));
        advance(&mut jobs, 8., &game, |_, _, _, _| panic!("double payout"));
        assert!(jobs.is_empty());
    }
}

#[cfg(test)]
mod skill_tests {
    use super::*;

    #[test]
    fn level_boundaries_and_cap() {
        assert_eq!(level_progress(0), (1, Some(83)));
        assert_eq!(level_progress(82), (1, Some(1)));
        assert_eq!(level_progress(83), (2, Some(91)));
        assert_eq!(LEVEL_XP[9], 1_154);
        assert_eq!(LEVEL_XP[49], 101_333);
        assert_eq!(LEVEL_XP[91], 6_517_253);
        for (i, &xp) in LEVEL_XP.iter().enumerate().skip(1) {
            assert_eq!(level_progress(xp - 1), (i as u8, Some(1)));
            assert_eq!(level_progress(xp).0, i as u8 + 1);
        }
        assert_eq!(level_progress(u64::MAX), (99, None));
        assert_eq!(level_progress(13_034_431), (99, None));
    }

    #[test]
    fn canal_unlocks_share_resources_and_preserve_ingredients() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let action = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let mut jobs = Vec::new();
        let mut state = PlayerGameState::default();
        for (id, skill) in [
            ("cut_stand", "woodcraft"),
            ("pair_baskets", "crafting"),
            ("haul_prawns", "fishing"),
            ("prawn_wok", "street_wok"),
        ] {
            state.skill_xp.insert(skill.into(), 82);
            assert!(matches!(
                begin(&game, &mut jobs, 1, "station", action(id), &state),
                Start::Unavailable(_)
            ));
            assert!(jobs.is_empty());
            assert!(!apply_interaction(&mut state, &game, action(id)));
            state.skill_xp.insert(skill.into(), 83);
            assert!(matches!(
                begin(&game, &mut jobs, 1, "station", action(id), &state),
                Start::Waiting
            ));
            cancel(&mut jobs, 1);
        }
        let run = |s: &mut PlayerGameState, id| apply_interaction(s, &game, action(id));
        assert!(run(&mut state, "cut_stand"));
        assert!(run(&mut state, "pair_baskets"));
        assert_eq!(state.inventory["basket"], 2);
        state.inventory.insert("holy_basil".into(), 1);
        assert!(!run(&mut state, "prawn_wok"));
        assert_eq!(state.inventory["holy_basil"], 1);
        begin(&game, &mut jobs, 1, "trap", action("haul_prawns"), &state);
        let busy = |jobs: &mut Vec<Work>| {
            matches!(
                begin(
                    &game,
                    jobs,
                    2,
                    "trap",
                    action("fish_prawns"),
                    &PlayerGameState::default()
                ),
                Start::Unavailable(_)
            )
        };
        assert!(busy(&mut jobs));
        advance(&mut jobs, 4., &game, |_, _, def, outcome| {
            finish(&mut state, &game, def, outcome)
        });
        assert!(busy(&mut jobs));
        assert_eq!(state.inventory["basket"], 1);
        assert_eq!(state.inventory["river_prawn"], 4);
        assert!(run(&mut state, "prawn_wok"));
        assert_eq!(state.inventory["river_prawn"], 3);
        assert_eq!(state.inventory["pad_kra_pao"], 2);
        assert_eq!(state.skill_xp["street_wok"], 131);
    }

    #[test]
    fn endurance_requires_training_and_meals_belong_to_the_fighter() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let mut jobs = Vec::new();
        let mut state = PlayerGameState::default();
        let meal = "pad_kra_pao";
        state.inventory.insert(meal.into(), 2);
        let challenge = def("spar_master");
        assert!(matches!(
            begin(&game, &mut jobs, 1, "kru_dao", challenge, &state),
            Start::Unavailable(_)
        ));
        state.skill_xp.insert("muay_thai".into(), 83);
        assert!(matches!(
            begin(&game, &mut jobs, 1, "kru_dao", challenge, &state),
            Start::Waiting
        ));
        assert!(matches!(
            begin(&game, &mut jobs, 2, "kru_dao", def("spar_red"), &state),
            Start::Unavailable(_)
        ));
        assert!(!eat(&mut jobs, 1, &mut state, &game, meal));
        for turn in 1..=13 {
            advance(&mut jobs, 0.95, &game, |_, _, d, outcome| {
                finish(&mut state, &game, d, outcome)
            });
            if turn == 2 || turn == 6 {
                assert!(!eat(&mut jobs, 2, &mut state, &game, meal));
                assert!(!eat(&mut jobs, 1, &mut state, &game, "baht"));
                assert!(eat(&mut jobs, 1, &mut state, &game, meal));
                if turn == 2 {
                    assert_eq!(jobs[0].bout.as_ref().unwrap().health, 12);
                }
            }
            if turn == 4 {
                assert!(!eat(&mut jobs, 1, &mut state, &game, meal));
                assert_eq!(state.inventory[meal], 1);
            }
            if turn == 10 {
                toggle_prayer(&mut jobs, 1, &game);
            }
        }
        assert!(!state.inventory.contains_key(meal));
        assert_eq!(state.inventory["baht"], 10);
        assert_eq!(state.skill_xp["muay_thai"], 178);
        assert!(matches!(
            begin(&game, &mut jobs, 2, "kru_dao", def("spar_red"), &state),
            Start::Unavailable(_)
        ));
    }

    #[test]
    fn sparring_keeps_partial_xp_on_defeat_and_only_grants_items_on_victory() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|d| d.id == "spar_red")
            .unwrap();
        let mut jobs = Vec::new();
        let mut state = PlayerGameState::default();
        begin(&game, &mut jobs, 1, "trainer", def, &state);
        cancel(&mut jobs, 1);
        advance(&mut jobs, 20., &game, |_, _, _, _| panic!("cancelled"));
        let mut partial = 0;
        for protected in [false, true] {
            begin(&game, &mut jobs, 1, "trainer", def, &state);
            if protected {
                toggle_prayer(&mut jobs, 1, &game);
            }
            for _ in 0..300 {
                advance(&mut jobs, 0.05, &game, |_, _, d, outcome| {
                    finish(&mut state, &game, d, outcome)
                });
            }
            if !protected {
                partial = state.skill_xp["muay_thai"];
                assert!((1..60).contains(&partial));
                assert!(!state.inventory.contains_key("boxing_wraps"));
            }
        }
        assert_eq!(state.skill_xp["muay_thai"], partial + 60);
        assert_eq!(state.inventory["boxing_wraps"], 1);
    }

    #[test]
    fn saved_batch_tracks_stock_and_yields_to_quest_checkpoints() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let world: crate::content::WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let table = world.objects.iter().find(|o| o.id == "weave_1").unwrap();
        let mut state = PlayerGameState::default();
        let pref = crate::protocol::LeftClick {
            action: "weave_basket".into(),
            repeat: true,
        };
        state.set_left_click(table.id.clone(), Some(pref));
        for (stock, expected) in [(20, 10), (4, 4), (1, 1), (0, 1)] {
            state.inventory.insert("bamboo".into(), stock);
            let (action, rounds) = state
                .preferred_action(&game, table, "weave_basket")
                .unwrap();
            assert_eq!(action.id, "weave_basket");
            assert_eq!(rounds, expected);
        }
        assert!(state.preferred_action(&game, table, "checkpoint").is_none());
        state.set_left_click(table.id.clone(), None);
        assert!(
            state
                .preferred_action(&game, table, "weave_basket")
                .is_none()
        );
    }

    #[test]
    fn checkpoint_menu_preserves_normal_actions_and_hides_inactive_tokens() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let world: crate::content::WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let course = game.quests.iter().find(|q| q.id == "magpie_run").unwrap();
        for step in &course.steps {
            let obj = world
                .objects
                .iter()
                .find(|o| Some(&o.id) == step.at.as_ref())
                .unwrap();
            let normal = obj.interaction.as_deref().unwrap();
            let action = step.action.as_deref().unwrap();
            let menu = |primary: &str| {
                game.menu_actions(obj, primary)
                    .map(|d| d.id.clone())
                    .collect::<Vec<_>>()
            };
            let base = menu(normal);
            assert_eq!(base[0], normal);
            assert!(!base.iter().any(|id| id == action));
            let active = menu(action);
            assert_eq!(active[0], action);
            assert_eq!(active[1..], base);
        }
    }

    #[test]
    fn stall_stock_is_shared_across_grades_and_unlocks_at_the_exact_level() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let def = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        for (item, level, xp) in [
            ("coconut", 2, 14),
            ("saa_paper", 3, 20),
            ("raw_silk", 5, 28),
            ("river_silk", 10, 42),
        ] {
            let action = def(&format!("lift_{item}_stall"));
            let threshold = LEVEL_XP[level - 1];
            state.skill_xp.insert("streetwise".into(), threshold - 1);
            assert!(!apply_interaction(&mut state, &game, action));
            assert!(!state.inventory.contains_key(item));
            state.skill_xp.insert("streetwise".into(), threshold);
            assert!(apply_interaction(&mut state, &game, action));
            assert_eq!(state.inventory[item], 1);
            assert_eq!(state.skill_xp["streetwise"], threshold + xp);
        }
        let mut jobs = vec![];
        let raw = def("lift_raw_silk_stall");
        let blue = def("lift_river_silk_stall");
        assert!(matches!(
            begin(&game, &mut jobs, 1, "stall_04", raw, &state),
            Start::Waiting
        ));
        assert!(matches!(
            begin(&game, &mut jobs, 2, "stall_04", blue, &state),
            Start::Unavailable(_)
        ));
        advance(&mut jobs, 2., &game, |_, _, _, _| true);
        assert!(blocking_job(&game, &jobs, 2, "stall_04", blue).is_some());
        assert!(blocking_job(&game, &jobs, 2, "stall_02", raw).is_none());
        advance(&mut jobs, 9., &game, |_, _, _, _| true);
        assert!(blocking_job(&game, &jobs, 2, "stall_04", blue).is_none());
    }

    #[test]
    fn festival_tokens_gate_exactly_and_trade_as_a_complete_set() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let act = |s: &mut PlayerGameState, id: &str| {
            apply_interaction(
                s,
                &game,
                game.interactions.iter().find(|d| d.id == id).unwrap(),
            )
        };
        assert!(act(&mut state, "join_feathers"));
        for (key, level, xp) in [
            ("spice", 15, 48),
            ("silk", 25, 60),
            ("jade", 40, 85),
            ("gold", 55, 115),
            ("palace", 70, 150),
            ("mask", 85, 190),
            ("moon", 95, 235),
        ] {
            if key == "moon" {
                let before = state.inventory.clone();
                assert!(!act(&mut state, "finish_feathers"));
                assert_eq!(state.inventory, before);
                assert_eq!(state.quests["seven_feathers"], "started");
            }
            let action = format!("lift_{key}_token");
            let threshold = LEVEL_XP[level - 1];
            state.skill_xp.insert("streetwise".into(), threshold - 1);
            assert!(!act(&mut state, &action));
            state.skill_xp.insert("streetwise".into(), threshold);
            assert!(act(&mut state, &action));
            assert_eq!(state.inventory[&format!("{key}_token")], 1);
            assert_eq!(state.skill_xp["streetwise"], threshold + xp);
        }
        state.inventory.insert("spice_token".into(), 2);
        assert!(act(&mut state, "finish_feathers"));
        assert_eq!(state.inventory["spice_token"], 1);
        assert_eq!(state.inventory["magpie_sash"], 1);
        assert_eq!(state.quests["seven_feathers"], "completed");
        assert!(state.set_worn(&game, "magpie_sash", true));
        assert!(act(&mut state, "join_feathers"));
        assert_eq!(state.quests["seven_feathers"], "started");
    }

    #[test]
    fn regional_laps_gate_the_start_and_pay_once_after_every_flag() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        for (course, threshold, reward) in [("canal", 1154, 95), ("wall", 7842, 180)] {
            let mut state = PlayerGameState::default();
            let act = |s: &mut PlayerGameState, id: &str| {
                apply_interaction(
                    s,
                    &game,
                    game.interactions.iter().find(|d| d.id == id).unwrap(),
                )
            };
            let start = format!("start_{course}_lap");
            let finish = format!("tag_{course}_finish");
            state.skill_xp.insert("agility".into(), threshold - 1);
            assert!(!act(&mut state, &start));
            assert!(state.trial.is_none());
            state.skill_xp.insert("agility".into(), threshold);
            assert!(act(&mut state, &start));
            assert!(!act(&mut state, &finish));
            let quest = game
                .quests
                .iter()
                .find(|q| q.id == format!("{course}_lap"))
                .unwrap();
            for step in &quest.steps {
                assert_eq!(state.skill_xp["agility"], threshold);
                assert!(!state.advance_trial(1500));
                assert!(act(&mut state, &format!("tag_{course}_{}", step.id)));
            }
            assert!(state.trial.is_none());
            assert!(!act(&mut state, &finish));
            assert_eq!(state.skill_xp["agility"], threshold + reward);
            assert_eq!(state.completions[&quest.id], 1);
        }
    }

    #[test]
    fn timed_laps_expire_and_keep_only_the_fastest_finish() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let act = |s: &mut PlayerGameState, id: &str| {
            apply_interaction(
                s,
                &game,
                game.interactions.iter().find(|d| d.id == id).unwrap(),
            )
        };
        assert!(act(&mut state, "start_circuit"));
        assert!(!state.advance_trial(59999));
        assert!(!act(&mut state, "start_circuit"));
        assert!(state.advance_trial(1));
        assert!(!state.quests.contains_key("drum_run"));
        assert!(!act(&mut state, "tag_indigo"));
        assert!(state.best_ms.is_empty() && state.skill_xp.is_empty());
        for (time, best) in [(14000, 14000), (18000, 14000), (9100, 9100)] {
            assert!(act(&mut state, "start_circuit"));
            assert!(!state.advance_trial(time));
            for id in ["tag_ruby", "tag_sun", "tag_jade", "tag_indigo"] {
                assert!(act(&mut state, id));
            }
            assert!(!act(&mut state, "tag_indigo"));
            assert_eq!(state.best_ms["drum_run"], best);
        }
        assert!(act(&mut state, "start_circuit"));
        assert!(state.advance_trial(60000));
        assert_eq!(state.quests["drum_run"], "completed");
        assert_eq!(state.completions["drum_run"], 3);
        assert_eq!(state.skill_xp["agility"], 216);
        assert_eq!(state.best_ms["drum_run"], 9100);
    }

    #[test]
    fn gestures_use_saved_quest_progress_and_survive_replays() {
        use crate::content::Emote;
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut s = PlayerGameState::default();
        for kind in [Emote::Wai, Emote::Wave, Emote::Cheer] {
            assert!(s.locked_emote(&game, kind).is_none());
        }
        for kind in [Emote::Lotus, Emote::Reel, Emote::Drum] {
            let quest = &game.quests[s.locked_emote(&game, kind).unwrap()];
            s.quests.insert(quest.id.clone(), "completed".into());
            assert_eq!(s.locked_emote(&game, kind), None);
            if quest.repeatable {
                s.quests.insert(quest.id.clone(), "started".into());
                s.completions.insert(quest.id.clone(), 1);
                assert_eq!(s.locked_emote(&game, kind), None);
            }
        }
    }

    #[test]
    fn repeatable_patrol_resets_steps_but_not_rewards() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut s = PlayerGameState::default();
        let action = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let act = |s: &mut PlayerGameState, id: &str| apply_interaction(s, &game, action(id));
        let q = game.quests.iter().find(|q| q.id == "pond_watch").unwrap();
        let mut work = Vec::new();
        for count in 1..=2 {
            assert!(act(&mut s, "take_watch"));
            assert!(matches!(
                begin(&game, &mut work, 1, "dawn_owl", action("wake_dawn"), &s),
                Start::Unavailable(_)
            ));
            assert!(work.is_empty());
            assert!(act(&mut s, "wake_dusk"));
            assert!(!act(&mut s, "wake_dusk"));
            assert!(act(&mut s, "take_watch"));
            assert_eq!(
                q.destination(Some("started"), s.quest_steps[&q.id], &s.inventory),
                Some("dawn_owl")
            );
            assert!(act(&mut s, "wake_dawn"));
            assert!(act(&mut s, "finish_watch"));
            assert!(!act(&mut s, "finish_watch"));
            assert_eq!(
                q.destination(Some("completed"), 3, &s.inventory),
                Some("lin_warden")
            );
            assert_eq!(s.completions[&q.id], count);
            assert_eq!(s.inventory["baht"], 12 * count);
            assert_eq!(s.skill_xp["warden"], 48 * u64::from(count));
        }
    }

    #[test]
    fn a_delivery_requires_the_item_and_pays_only_once() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let perform = |state: &mut PlayerGameState, id: &str| {
            apply_interaction(
                state,
                &game,
                game.interactions.iter().find(|d| d.id == id).unwrap(),
            )
        };
        assert!(perform(&mut state, "talk_niran"));
        assert!(!perform(&mut state, "talk_mali"));
        assert_eq!(state.quests["petals"], "started");
        assert!(perform(&mut state, "cut_bamboo"));
        assert!(perform(&mut state, "weave_basket"));
        assert!(perform(&mut state, "talk_mali"));
        assert!(perform(&mut state, "talk_mali"));
        assert!(perform(&mut state, "talk_niran"));
        assert_eq!(state.quests["petals"], "completed");
        assert_eq!(state.inventory["baht"], 12);
        assert_eq!(state.skill_xp["crafting"], 84);
        assert!(!state.inventory.contains_key("basket"));
    }
}

#[cfg(test)]
mod combat_tests {
    use super::*;
    use crate::protocol::CombatInput::*;

    #[test]
    fn festival_bands_switch_power_and_share_only_the_style_reward() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let find = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        let mut state = PlayerGameState::default();
        assert!(!apply_interaction(&mut state, &game, find("buy_bands")));
        assert!(state.inventory.is_empty());
        state.inventory.insert("baht".into(), 8);
        assert!(apply_interaction(&mut state, &game, find("buy_bands")));
        state.skill_xp.insert("archery".into(), LEVEL_XP[16]);
        let mut bout = Bout::new(&state, &game, 12);
        assert_eq!(bout.power, 3);
        assert!(state.set_worn(&game, "festival_bands", true));
        bout.sync_gear(&state, &game);
        assert_eq!(bout.motion, crate::content::StyleMotion::Ring);
        assert_eq!(bout.power, 11);
        assert_eq!(bout.special, 0);
        assert!(apply_interaction(&mut state, &game, find("practice_bag")));
        assert_eq!(state.skill_xp["archery"], LEVEL_XP[16] + 12);
        assert!(combat_input(
            &game,
            &mut state,
            &mut [],
            1,
            Style {
                category: "festival".into(),
                style: "shelter".into()
            }
        ));
        assert!(apply_interaction(&mut state, &game, find("spar_green")));
        assert_eq!(state.skill_xp["archery"], LEVEL_XP[16] + 29);
        assert_eq!(state.skill_xp["defence"], 17);
        assert_eq!(state.skill_xp["vitality"], 17);
        assert!(state.set_worn(&game, "festival_bands", false));
        bout.sync_gear(&state, &game);
        assert_eq!(bout.power, 3);
        assert_eq!(bout.motion, crate::content::StyleMotion::Straight);
    }

    #[test]
    fn shared_training_conserves_xp_and_respects_autocast() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        let select = || Style {
            category: "wraps".into(),
            style: "balanced".into(),
        };
        assert!(!combat_input(&game, &mut state, &mut [], 1, select()));
        state.inventory.insert("boxing_wraps".into(), 1);
        assert!(state.set_worn(&game, "boxing_wraps", true));
        assert!(combat_input(&game, &mut state, &mut [], 1, select()));
        let (_, style) = state.combat(&game).unwrap();
        for amount in [0, 1, 2, 3, 12, 34, 60, 95, u64::MAX] {
            assert_eq!(style.rewards(amount).map(|(_, xp)| xp).sum::<u64>(), amount);
        }
        let find = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        assert!(apply_interaction(&mut state, &game, find("spar_green")));
        assert_eq!(
            (
                state.skill_xp["muay_thai"],
                state.skill_xp["strength"],
                state.skill_xp["defence"],
                state.skill_xp["vitality"]
            ),
            (12, 11, 11, 12)
        );
        assert!(combat_input(
            &game,
            &mut state,
            &mut [],
            1,
            Autocast {
                spell: Some("spark".into())
            }
        ));
        assert!(apply_interaction(&mut state, &game, find("spar_red")));
        assert_eq!(state.skill_xp["sak_yant"], 60);
        assert!(apply_interaction(&mut state, &game, find("practice_bag")));
        assert_eq!(
            (
                state.skill_xp["muay_thai"],
                state.skill_xp["strength"],
                state.skill_xp["defence"],
                state.skill_xp["vitality"]
            ),
            (16, 15, 15, 37)
        );
    }

    #[test]
    fn styles_are_per_category_and_pay_the_correct_skill() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut s = PlayerGameState::default();
        let train = game
            .interactions
            .iter()
            .find(|a| a.id == "practice_bag")
            .unwrap();
        let style = |kit: &str, id: &str| Style {
            category: kit.into(),
            style: id.into(),
        };
        assert!(!combat_input(
            &game,
            &mut s,
            &mut [],
            1,
            style("wraps", "hook")
        ));
        assert!(!combat_input(
            &game,
            &mut s,
            &mut [],
            1,
            style("unarmed", "unknown")
        ));
        for (name, id) in [
            ("punch", "muay_thai"),
            ("kick", "strength"),
            ("block", "defence"),
        ] {
            combat_input(&game, &mut s, &mut [], 1, style("unarmed", name));
            assert!(apply_interaction(&mut s, &game, train));
            assert_eq!(s.skill_xp[id], 12);
        }
        assert_eq!(s.skill_xp["vitality"], 15);
        s.inventory.insert("boxing_wraps".into(), 1);
        assert!(s.set_worn(&game, "boxing_wraps", true));
        assert_eq!(s.combat(&game).unwrap().1.id, "jab");
        assert!(combat_input(
            &game,
            &mut s,
            &mut [],
            1,
            style("wraps", "hook")
        ));
        assert!(apply_interaction(&mut s, &game, train));
        assert_eq!(s.skill_xp["strength"], 24);
        assert!(s.set_worn(&game, "boxing_wraps", false));
        assert_eq!(s.combat(&game).unwrap().1.id, "block");
        for skill in &game.skills {
            s.skill_xp.insert(skill.id.clone(), 13_034_431);
        }
        assert_eq!(s.combat_level(), 126);
    }

    #[test]
    fn switching_styles_pays_only_future_hits_and_cancelling_keeps_earned_xp() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|a| a.id == "spar_green")
            .unwrap();
        let mut state = PlayerGameState::default();
        let mut jobs = vec![];
        begin(&game, &mut jobs, 1, "somchai", def, &state);
        let step = |jobs: &mut Vec<Work>, state: &mut PlayerGameState| {
            advance(jobs, 0.95, &game, |_, _, d, outcome| {
                finish(state, &game, d, outcome)
            });
        };
        step(&mut jobs, &mut state);
        assert_eq!(state.skill_xp["muay_thai"], 8);
        assert_eq!(state.skill_xp["vitality"], 3);
        assert!(combat_input(
            &game,
            &mut state,
            &mut jobs,
            1,
            Style {
                category: "unarmed".into(),
                style: "kick".into()
            }
        ));
        step(&mut jobs, &mut state);
        assert!(!state.skill_xp.contains_key("strength"));
        assert_eq!(
            jobs[0].bout.as_ref().unwrap().motion,
            crate::content::StyleMotion::Kick
        );
        step(&mut jobs, &mut state);
        assert_eq!(state.skill_xp["muay_thai"], 8);
        assert_eq!(state.skill_xp["strength"], 9);
        assert_eq!(state.skill_xp["vitality"], 6);
        cancel(&mut jobs, 1);
        assert!(jobs.is_empty());
        assert_eq!(state.skill_xp.values().sum::<u64>(), 23);
        assert!(!state.journal.iter().any(|s| s.contains("You win")));
    }

    #[test]
    fn balanced_hit_shares_are_exact_even_with_overkill_and_rounding() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|a| a.id == "spar_green")
            .unwrap();
        for power in 1..=15 {
            let mut state = PlayerGameState::default();
            state.inventory.insert("boxing_wraps".into(), 1);
            assert!(state.set_worn(&game, "boxing_wraps", true));
            state
                .combat_styles
                .insert("wraps".into(), "balanced".into());
            let mut jobs = vec![];
            begin(&game, &mut jobs, 1, "somchai", def, &state);
            let bout = jobs[0].bout.as_mut().unwrap();
            bout.power = power;
            bout.guard = 20;
            for _ in 0..24 {
                advance(&mut jobs, 0.95, &game, |_, _, d, outcome| {
                    finish(&mut state, &game, d, outcome)
                });
            }
            for (id, total) in [
                ("muay_thai", 12),
                ("strength", 11),
                ("defence", 11),
                ("vitality", 12),
            ] {
                assert_eq!(state.skill_xp[id], total, "power {power} skill {id}");
            }
        }
    }

    #[test]
    fn queued_opener_waits_for_a_valid_bout_and_cannot_be_recharged_by_swapping() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|d| d.id == "spar_master")
            .unwrap();
        let mut state = PlayerGameState::default();
        let mut jobs = Vec::new();
        let arm = OpeningSpecial { enabled: true };
        assert!(!combat_input(&game, &mut state, &mut jobs, 1, arm.clone()));
        state.inventory.insert("boxing_wraps".into(), 1);
        assert!(state.set_worn(&game, "boxing_wraps", true));
        assert!(combat_input(&game, &mut state, &mut jobs, 1, arm.clone()));
        assert!(matches!(
            begin(&game, &mut jobs, 1, "kru_dao", def, &state),
            Start::Unavailable(_)
        ));
        assert!(state.opening_special);
        state.skill_xp.insert("muay_thai".into(), 83);
        assert!(matches!(
            begin(&game, &mut jobs, 1, "kru_dao", def, &state),
            Start::OpeningSpecial
        ));
        state.opening_special = false;
        assert!(!combat_input(&game, &mut state, &mut jobs, 1, arm.clone()));
        let b = jobs[0].bout.as_mut().unwrap();
        assert!(b.charged);
        b.exchange(def.bout.as_ref().unwrap(), &game);
        assert_eq!(b.last_hit, 7);
        for worn in [false, true] {
            assert!(state.set_worn(&game, "boxing_wraps", worn));
            b.sync_gear(&state, &game);
            assert_eq!(b.special, 0);
            assert!(!b.charged);
        }
        cancel(&mut jobs, 1);
        assert!(combat_input(&game, &mut state, &mut jobs, 1, arm.clone()));
        state.set_worn(&game, "boxing_wraps", false);
        assert!(!state.opening_special);
        state.set_worn(&game, "boxing_wraps", true);
        assert!(combat_input(&game, &mut state, &mut jobs, 1, arm));
        assert!(combat_input(
            &game,
            &mut state,
            &mut jobs,
            1,
            Autocast {
                spell: Some("spark".into())
            }
        ));
        assert!(!state.opening_special);
    }

    #[test]
    fn swapping_wraps_during_manual_bouts_changes_special_availability() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut state = PlayerGameState::default();
        state.inventory.insert("boxing_wraps".into(), 1);
        let mut bout = Bout::new(&state, &game, 12);
        assert_eq!(bout.special, 0);
        for worn in [true, false, true] {
            assert!(state.set_worn(&game, "boxing_wraps", worn));
            bout.sync_gear(&state, &game);
            assert_eq!(bout.special, if worn { 4 } else { 0 });
            assert!(!bout.charged);
            assert_eq!(bout.guard, 0);
            bout.charged = worn;
        }
    }

    #[test]
    fn manual_turns_and_once_per_bout_special_are_owner_only() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let def = game
            .interactions
            .iter()
            .find(|a| a.id == "spar_master")
            .unwrap();
        let mut state = PlayerGameState::default();
        state.skill_xp.insert("muay_thai".into(), 83);
        state.inventory.insert("boxing_wraps".into(), 1);
        state.set_worn(&game, "boxing_wraps", true);
        let mut jobs = vec![];
        combat_input(&game, &mut state, &mut jobs, 1, Auto { enabled: false });
        begin(&game, &mut jobs, 1, "kru_dao", def, &state);
        let turn = |jobs: &mut Vec<Work>| {
            advance(jobs, 0.95, &game, |_, _, _, outcome| {
                assert!(matches!(
                    outcome,
                    Outcome::Hit(HitProgress { remaining: 1.., .. })
                ));
                true
            });
            jobs[0].bout.as_ref().unwrap().opponent
        };
        assert_eq!(turn(&mut jobs), 18);
        turn(&mut jobs);
        combat_input(&game, &mut state, &mut jobs, 2, Special);
        assert_eq!(turn(&mut jobs), 18);
        combat_input(&game, &mut state, &mut jobs, 1, Special);
        turn(&mut jobs);
        assert_eq!(turn(&mut jobs), 11);
        combat_input(&game, &mut state, &mut jobs, 1, Special);
        combat_input(&game, &mut state, &mut jobs, 1, Strike);
        turn(&mut jobs);
        assert_eq!(turn(&mut jobs), 8);
        combat_input(&game, &mut state, &mut jobs, 1, Auto { enabled: true });
        turn(&mut jobs);
        assert_eq!(turn(&mut jobs), 5);
    }
}
