#[cfg(feature = "client")]
use bevy::prelude::*;
use serde::{Deserialize, de::DeserializeOwned};
use std::{collections::HashMap, path::PathBuf};

#[cfg(feature = "client")]
#[derive(Resource, Default)]
pub struct ContentDatabase {
    pub game: GameDefinitions,
    pub world: WorldDefinition,
    pub prefabs: HashMap<String, PrefabDefinition>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct GameDefinitions {
    #[serde(default)]
    pub prayers: Vec<Prayer>,
    #[serde(default)]
    pub combat_spells: Vec<CombatSpell>,
    #[serde(default)]
    pub combat: Vec<CombatCategory>,
    #[serde(default)]
    pub skills: Vec<SkillDefinition>,
    #[serde(default)]
    pub items: Vec<ItemDefinition>,
    #[serde(default)]
    pub quests: Vec<QuestDefinition>,
    #[serde(default)]
    pub interactions: Vec<InteractionDefinition>,
    #[serde(default)]
    pub diary: Vec<DiaryTask>,
    #[serde(default)]
    pub music: Vec<Song>,
    #[serde(default)]
    pub workshop_routes: Vec<Vec<QuestSupply>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Song {
    pub icon: String,
    pub title: String,
    pub file: String,
    #[serde(default)]
    pub stamp: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DiaryTask {
    pub city: String,
    pub action: String,
    pub at: String,
    pub hint: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkillDefinition {
    #[serde(default)]
    pub short: Option<String>,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub id: String,
    pub name: String,
    #[allow(dead_code)]
    pub color: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Prayer {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub level: u8,
    pub cost: u16,
    pub effect: PrayerEffect,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub enum PrayerEffect {
    Ward(u16),
    Focus(u16),
    Mend(u16),
}

#[derive(Clone, Debug, Deserialize)]
pub struct CombatSpell {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub level: u8,
    pub power: u16,
    pub guard: u16,
}

impl CombatSpell {
    pub fn power_at(&self, level: u8) -> u16 {
        self.power
            .saturating_add(u16::from(level.saturating_sub(1)) / 3)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct CombatCategory {
    pub id: String,
    pub name: String,
    pub styles: Vec<Style>,
    #[serde(default)]
    pub power_skill: Option<String>,
    #[serde(default)]
    pub special: u16,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StyleMotion {
    #[default]
    Straight,
    Kick,
    Hook,
    Guard,
    Mixed,
    Ring,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Style {
    #[serde(default)]
    pub motion: StyleMotion,
    #[serde(default)]
    pub icon: Option<String>,
    pub id: String,
    pub name: String,
    pub skill: String,
    #[serde(default)]
    pub share_with: Vec<String>,
}

impl Style {
    pub fn skills(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.skill.as_str()).chain(self.share_with.iter().map(String::as_str))
    }

    // Keep integer rewards exact. Earlier skills receive the remainder, one XP each.
    pub fn rewards(&self, amount: u64) -> impl Iterator<Item = (&str, u64)> {
        self.reward_range(0, amount)
    }

    // Subtract cumulative shares so dividing a bout into hits never biases the first skill.
    pub fn reward_range(&self, start: u64, end: u64) -> impl Iterator<Item = (&str, u64)> {
        let count = 1 + self.share_with.len() as u64;
        self.skills()
            .enumerate()
            .map(move |(index, id)| {
                let share = |amount| amount / count + u64::from((index as u64) < amount % count);
                (id, share(end) - share(start))
            })
            .filter(|(_, xp)| *xp > 0)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Equipment {
    #[serde(default)]
    pub combat: Option<String>,
    pub slot: EquipmentSlot,
    pub model: String,
    #[serde(default)]
    pub guard: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
pub enum EquipmentSlot {
    Hands,
    Back,
    Waist,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub enum EnergyAction {
    #[default]
    Apply,
    Drink,
    Eat,
}

impl EnergyAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Apply => "Apply",
            Self::Drink => "Drink",
            Self::Eat => "Eat",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct ToolUpgrade {
    pub base: String,
    pub skill: String,
    pub level: u8,
    pub work_percent: u8,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ItemDefinition {
    #[serde(default)]
    pub upgrade: Option<ToolUpgrade>,
    #[serde(default)]
    pub loan: bool,
    #[serde(default)]
    pub energy_action: EnergyAction,
    #[serde(default)]
    pub equipment: Option<Equipment>,
    #[serde(default)]
    pub confirm_use: bool,
    #[serde(default)]
    pub healing: Option<u16>,
    #[serde(default)]
    pub run_energy: Option<u8>,
    #[serde(default)]
    pub market_price: Option<u32>,
    #[serde(default)]
    pub icon: Option<String>,
    pub id: String,
    pub name: String,
    #[allow(dead_code)]
    pub description: String,
    #[allow(dead_code)]
    pub color: String,
    #[serde(default)]
    pub stackable: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emote {
    Wai,
    Wave,
    Cheer,
    Lotus,
    Reel,
    Drum,
}

impl Emote {
    pub const ALL: [Self; 6] = [
        Self::Wai,
        Self::Wave,
        Self::Cheer,
        Self::Lotus,
        Self::Reel,
        Self::Drum,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Wai => "Wai",
            Self::Wave => "Wave",
            Self::Cheer => "Cheer",
            Self::Lotus => "Lotus dance",
            Self::Reel => "Big catch",
            Self::Drum => "Drum roll",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct QuestDefinition {
    #[serde(default)]
    pub emote: Option<Emote>,
    pub id: String,
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub repeatable: bool,
    #[serde(default)]
    pub time_limit_ms: Option<u32>,
    #[serde(default)]
    pub start_at: Option<String>,
    #[serde(default)]
    pub supplies: Vec<QuestSupply>,
    #[serde(default)]
    pub steps: Vec<QuestStepDefinition>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct QuestSupply {
    pub item: String,
    pub at: String,
    #[serde(default)]
    pub needs: Vec<String>,
}

impl QuestDefinition {
    // Supplies are authored in production order. Only visit earlier entries
    // so a bad recipe can never trap the client in a loop.
    pub fn destination(
        &self,
        status: Option<&str>,
        step: usize,
        inventory: &HashMap<String, u32>,
    ) -> Option<&str> {
        match status {
            None => return self.start_at.as_deref(),
            Some("completed") if self.repeatable => return self.start_at.as_deref(),
            Some("started") => (),
            _ => return None,
        }
        self.missing_supply(step, inventory)
            .map(|s| s.at.as_str())
            .or(self.steps.get(step)?.at.as_deref())
    }

    pub fn missing_supply(
        &self,
        step: usize,
        inventory: &HashMap<String, u32>,
    ) -> Option<&QuestSupply> {
        let step = self.steps.get(step)?;
        let mut supply = None;
        let mut needs = &step.needs;
        let mut sources = self.supplies.as_slice();
        while let Some(id) = needs
            .iter()
            .find(|id| inventory.get(*id).copied().unwrap_or(0) == 0)
        {
            let index = sources.iter().position(|source| source.item == *id)?;
            let source = &sources[index];
            supply = Some(source);
            needs = &source.needs;
            sources = &sources[..index];
        }
        supply
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct QuestStepDefinition {
    // Timed courses can temporarily make a secondary interaction the primary click.
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub at: Option<String>,
    #[serde(default)]
    pub needs: Vec<String>,
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum Motion {
    #[default]
    Reach,
    Weave,
    Stir,
    Lift,
    Bow,
    Drill,
    Study,
    Gather,
    Reap,
    Roast,
    Toss,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ActiveRequirement {
    pub interaction: String,
    pub objects: Vec<String>,
    pub label: String,
    pub message: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ShopItem {
    pub item: String,
    /// Unit prices from the player's perspective.
    pub buy: u32,
    pub sell: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum Grip {
    RightWrist,
    Left,
    Right,
    Both,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WorkProp {
    pub model: String,
    pub grip: Grip,
    /// Peak rotation about the crossbar in radians during the work cycle.
    #[serde(default)]
    pub turn: f32,
    #[serde(default)]
    pub pitch: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct InteractionDefinition {
    /// One local sound when the server puts the station into recovery.
    #[serde(default)]
    pub recovery_sound: Option<String>,
    /// Cycle through these lines after successful dialogue actions, keeping choices open.
    #[serde(default)]
    pub follow_up: Vec<String>,
    #[serde(default)]
    pub mastery: Option<String>,
    #[serde(default)]
    pub tool: Option<String>,
    #[serde(default)]
    pub shop: Vec<ShopItem>,
    #[serde(default)]
    pub requires_active: Option<ActiveRequirement>,
    // A spell is a timed interaction attached to its caster instead of a station.
    #[serde(default)]
    pub spell_icon: Option<String>,
    #[serde(default)]
    pub motion: Motion,
    #[serde(default)]
    pub prop: Option<WorkProp>,
    #[serde(default)]
    pub dialogue: Option<Dialogue>,
    #[serde(default)]
    pub requirement: Option<(String, u8)>,
    #[serde(default)]
    pub resource: Option<String>,
    #[serde(default)]
    pub market: bool,
    #[serde(default)]
    pub storage: bool,
    #[serde(default)]
    pub bout: Option<BoutDefinition>,
    pub id: String,
    pub prompt: String,
    #[serde(default)]
    pub duration_ms: u32,
    #[serde(default)]
    pub recovery_ms: u32,
    #[serde(default)]
    pub rounds: u8,
    #[serde(default)]
    pub working: Option<String>,
    #[serde(default)]
    pub actions: Vec<GameAction>,
}

pub fn item_cost(actions: &[GameAction], item: &str) -> u64 {
    actions
        .iter()
        .filter_map(|a| match a {
            GameAction::ConsumeItem { item_id, amount } if item_id == item => {
                Some(u64::from(*amount))
            }
            _ => None,
        })
        .sum()
}

impl InteractionDefinition {
    pub fn response(&self, count: u32) -> Option<&str> {
        let index = (count.checked_sub(1)? as usize).checked_rem(self.follow_up.len())?;
        Some(&self.follow_up[index])
    }

    pub fn repeatable(&self) -> bool {
        (2..=10).contains(&self.rounds)
            && self.duration_ms > 0
            && ((self.recovery_ms > 0 && self.resource.is_some()) || self.batch_recipe())
            && self.bout.is_none()
            && !self.market
            && !self.storage
            && self.dialogue.is_none()
    }

    // Only opt in timed production recipes. Shared resources retain their
    // recovery and handoff rules even if gathering also consumes an item.
    pub fn batch_recipe(&self) -> bool {
        self.rounds > 0
            && self.resource.is_none()
            && self.recovery_ms == 0
            && self
                .actions
                .iter()
                .any(|a| matches!(a, GameAction::ConsumeItem { amount: 1.., .. }))
            && self
                .actions
                .iter()
                .any(|a| matches!(a, GameAction::GiveItem { amount: 1.., .. }))
    }

    pub fn produces(&self, item: &str) -> bool {
        self.actions
            .iter()
            .any(|a| matches!(a,GameAction::GiveItem{item_id,amount:1..} if item_id==item))
    }

    // Match the whole recipe, since alternate actions can produce the same
    // item from different inputs. Quantities come from the selected action.
    pub fn matches_supply(&self, supply: &QuestSupply) -> bool {
        self.produces(&supply.item)
            && supply.needs.iter().all(|id| self.item_cost(id) > 0)
            && self.actions.iter().all(|a| match a {
                GameAction::ConsumeItem {
                    item_id,
                    amount: 1..,
                } => supply.needs.contains(item_id),
                _ => true,
            })
    }

    pub fn item_cost(&self, item: &str) -> u64 {
        item_cost(&self.actions, item)
    }

    pub fn repeat_count(&self, inventory: &HashMap<String, u32>) -> u8 {
        if !self.repeatable() {
            return 0;
        }
        // Shared gathering can consume supplies too, e.g. one bait per cast.
        // Multiple consumption lines for one ingredient count together.
        let mut limit = self.rounds;
        for action in &self.actions {
            if let GameAction::ConsumeItem { item_id, .. } = action {
                let cost = self.item_cost(item_id);
                let stock = u64::from(inventory.get(item_id).copied().unwrap_or_default());
                limit = stock
                    .checked_div(cost)
                    .unwrap_or_default()
                    .min(u64::from(limit)) as u8;
            }
        }
        limit
    }

    pub fn range(&self, radius: f32) -> f32 {
        if self.motion == Motion::Toss {
            4.5
        } else if self.bout.is_some() {
            1.9
        } else if self.duration_ms > 0 {
            // Allow a hand's reach beyond the collision boundary, including
            // clearance for the player and a small network margin.
            (radius + 0.85).clamp(1.8, 4.5)
        } else {
            4.5
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Dialogue {
    pub speaker: String,
    pub text: String,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Choice {
    pub label: String,
    pub reply: Reply,
    #[serde(default)]
    pub when: Option<(String, String)>,
}

impl Choice {
    pub fn visible(&self, quests: &HashMap<String, String>) -> bool {
        self.when
            .as_ref()
            .is_none_or(|(quest, status)| quests.get(quest).map_or("new", String::as_str) == status)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub enum Reply {
    Ask(String),
    Act(String),
}

/// A level gate shared by the journal, XP drops and skill guides.
#[derive(Clone, Copy)]
pub enum Unlock<'a> {
    Tool(&'a ItemDefinition, &'a ToolUpgrade),
    Activity(usize, &'a InteractionDefinition, u8),
    Prayer(&'a Prayer),
    Spell(&'a CombatSpell),
}

impl<'a> Unlock<'a> {
    // Saved markers must survive renamed labels and changes to guide ordering.
    pub fn key(self) -> String {
        match self {
            Self::Tool(item, _) => format!("tool:{}", item.id),
            Self::Activity(_, def, _) => format!("activity:{}", def.id),
            Self::Prayer(p) => format!("prayer:{}", p.id),
            Self::Spell(s) => format!("spell:{}", s.id),
        }
    }

    pub fn level(self) -> u8 {
        match self {
            Self::Tool(_, upgrade) => upgrade.level,
            Self::Activity(_, _, level) => level,
            Self::Prayer(p) => p.level,
            Self::Spell(s) => s.level,
        }
    }

    pub fn name(self) -> &'a str {
        match self {
            Self::Tool(item, _) => &item.name,
            Self::Activity(_, d, _) => &d.prompt,
            Self::Prayer(p) => &p.name,
            Self::Spell(s) => &s.name,
        }
    }
}

impl GameDefinitions {
    // Use the production chain authored for this workshop, even outside a quest.
    // Both the output and station must match. A kiln may offer several recipes.
    pub fn recipe_chain(&self, object: &str, action: &str) -> Option<&[QuestSupply]> {
        let method = self.interactions.iter().find(|a| a.id == action)?;
        self.workshop_routes
            .iter()
            .chain(self.quests.iter().map(|q| &q.supplies))
            .find_map(|chain| {
                let end = chain.iter().position(|s| {
                    s.at == object && !s.needs.is_empty() && method.matches_supply(s)
                })?;
                Some(&chain[..=end])
            })
    }

    pub fn producer(&self, object: &WorldObjectDefinition, supply: &QuestSupply) -> Option<usize> {
        object
            .interaction
            .iter()
            .chain(&object.alternatives)
            .find_map(|id| {
                self.interactions
                    .iter()
                    .position(|d| &d.id == id && d.matches_supply(supply))
            })
    }

    pub fn unlocks(&self, skill: &str) -> Vec<Unlock<'_>> {
        let mut entries = Vec::new();
        for (i, def) in self.interactions.iter().enumerate() {
            if let Some((id, level)) = &def.requirement
                && id == skill
            {
                entries.push(Unlock::Activity(i, def, *level));
            }
        }
        for item in &self.items {
            if let Some(upgrade) = &item.upgrade
                && upgrade.skill == skill
            {
                entries.push(Unlock::Tool(item, upgrade));
            }
        }
        match skill {
            "prayer" => entries.extend(self.prayers.iter().map(Unlock::Prayer)),
            "sak_yant" => entries.extend(self.combat_spells.iter().map(Unlock::Spell)),
            _ => {}
        }
        entries.sort_by_key(|entry| entry.level());
        entries
    }

    pub fn unlocked_between<'a>(
        &'a self,
        skill: &str,
        old: u8,
        new: u8,
    ) -> impl Iterator<Item = Unlock<'a>> {
        self.unlocks(skill)
            .into_iter()
            .filter(move |u| u.level() > old && u.level() <= new)
    }

    // A temporary checkpoint action belongs in the menu only while it is
    // the local primary. Always keep the usual shop or dialogue accessible.
    pub fn menu_actions<'a>(
        &'a self,
        object: &'a WorldObjectDefinition,
        primary: &'a str,
    ) -> impl Iterator<Item = &'a InteractionDefinition> {
        let other = object
            .interaction
            .iter()
            .chain(&object.alternatives)
            .map(String::as_str)
            .filter(move |&id| {
                id != primary
                    && !self.quests.iter().flat_map(|q| &q.steps).any(|step| {
                        step.at.as_ref() == Some(&object.id) && step.action.as_deref() == Some(id)
                    })
            });
        std::iter::once(primary)
            .chain(other)
            .filter_map(|id| self.interactions.iter().find(|def| def.id == id))
    }

    // An option can invoke only an action offered here in this character's quest state.
    pub fn permits(
        &self,
        object: &WorldObjectDefinition,
        id: &str,
        quests: &HashMap<String, String>,
    ) -> bool {
        self.offers(object, id, |c| c.visible(quests))
    }

    pub fn offers(
        &self,
        object: &WorldObjectDefinition,
        id: &str,
        allowed: impl Fn(&Choice) -> bool,
    ) -> bool {
        object
            .interaction
            .iter()
            .chain(&object.alternatives)
            .any(|entry| {
                entry == id
                    || self
                        .interactions
                        .iter()
                        .find(|d| d.id == *entry)
                        .and_then(|d| d.dialogue.as_ref())
                        .is_some_and(|talk| {
                            talk.choices.iter().any(|c| {
                                matches!(&c.reply,Reply::Act(action) if action==id) && allowed(c)
                            })
                        })
            })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct BoutDefinition {
    pub health: u16,
    pub pattern: Vec<u16>,
    pub turn_ms: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub enum GameAction {
    WearOutfit {
        prefab: Option<String>,
    },
    ShowMessage {
        text: String,
    },
    ConsumeItem {
        item_id: String,
        amount: u32,
    },
    GiveItem {
        item_id: String,
        amount: u32,
    },
    GrantStyleExperience {
        amount: u64,
    },
    GrantExperience {
        skill_id: String,
        amount: u64,
    },
    StartQuest {
        quest_id: String,
    },
    AdvanceQuest {
        quest_id: String,
        step_id: String,
        #[serde(default)]
        required_message: Option<String>,
        #[serde(default)]
        on_advance: Vec<GameAction>,
    },
    RequireFlag {
        name: String,
        value: bool,
        message: String,
    },
    SetFlag {
        name: String,
        value: bool,
    },
}

#[cfg(feature = "client")]
#[derive(Clone, Debug, Deserialize)]
pub struct Watercourse {
    /// Successive (z, western bank x, eastern bank x) cross sections.
    pub banks: Vec<[f32; 3]>,
    pub surf: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct WorldDefinition {
    /// Local XZ extents for scenery larger than a small prop, keyed by model path.
    #[cfg(feature = "client")]
    #[serde(default)]
    pub stream_bounds: HashMap<String, [f32; 4]>,
    pub bounds: [i32; 4],
    #[serde(default)]
    pub station_groups: Vec<Vec<String>>,
    #[serde(skip)]
    stations: std::sync::OnceLock<HashMap<usize, Vec<usize>>>,
    #[serde(default)]
    pub hills: Vec<Hill>,
    #[cfg(feature = "client")]
    #[serde(default)]
    pub watercourses: Vec<Watercourse>,
    #[serde(skip)]
    pub spatial: std::sync::OnceLock<crate::navigation::SpatialIndex>,
    #[serde(skip)]
    stationary_residents: Vec<bevy_math::Vec2>,
    #[serde(default)]
    pub districts: Vec<District>,
    #[serde(default)]
    pub blocked: Vec<[f32; 4]>,
    pub name: String,
    #[serde(default)]
    pub objects: Vec<WorldObjectDefinition>,
}

impl WorldDefinition {
    // Soft spacing only. Residents never block a lane or invalidate a saved position.
    pub fn locate_residents(&mut self, prefabs: &[PrefabDefinition]) {
        let people: std::collections::HashSet<_> = prefabs
            .iter()
            .filter(|p| p.character.is_some())
            .map(|p| p.id.as_str())
            .collect();
        self.stationary_residents = self
            .objects
            .iter()
            .filter(|o| o.patrol.is_none() && people.contains(o.prefab.as_str()))
            .map(|o| bevy_math::Vec2::new(o.position[0], o.position[2]))
            .collect();
    }

    pub fn room_to_stand(&self, point: bevy_math::Vec2) -> bool {
        self.stationary_residents
            .iter()
            .all(|p| p.distance_squared(point) >= 1.25 * 1.25)
    }

    // Compile small, local lists once. Distance ties follow content order.
    pub fn alternatives_for(&self, index: usize) -> &[usize] {
        let stations = self.stations.get_or_init(|| {
            let mut stations = HashMap::new();
            let objects: HashMap<_, _> = self
                .objects
                .iter()
                .enumerate()
                .map(|(i, o)| (o.id.as_str(), i))
                .collect();
            for group in &self.station_groups {
                let members: Vec<_> = group
                    .iter()
                    .filter_map(|id| objects.get(id.as_str()).copied())
                    .collect();
                for &i in &members {
                    let [x, _, z] = self.objects[i].position;
                    let mut others: Vec<_> = members.iter().copied().filter(|&j| j != i).collect();
                    let distance = |j: usize| {
                        let [u, _, v] = self.objects[j].position;
                        (x - u).powi(2) + (z - v).powi(2)
                    };
                    others.sort_by(|&a, &b| distance(a).total_cmp(&distance(b)));
                    stations.insert(i, others);
                }
            }
            stations
        });
        stations.get(&index).map_or(&[], Vec::as_slice)
    }

    pub fn validate_stations(&self) -> Result<(), String> {
        let mut seen = std::collections::HashSet::new();
        for group in &self.station_groups {
            if group.len() < 2 {
                return Err("Each station group needs at least two objects".into());
            }
            let mut first = None;
            for id in group {
                if !seen.insert(id) {
                    return Err(format!("Repeated station {id}"));
                }
                let obj = self
                    .objects
                    .iter()
                    .find(|o| o.id == *id)
                    .ok_or_else(|| format!("Unknown station {id}"))?;
                if obj.patrol.is_some() || obj.interaction.is_none() {
                    return Err(format!("Station {id} must be a stationary interaction"));
                }
                let methods = (&obj.interaction, &obj.alternatives);
                if *first.get_or_insert(methods) != methods {
                    return Err(format!(
                        "Station {id} has different actions from {}",
                        group[0]
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Hill {
    pub center: [f32; 2],
    pub radius: f32,
    pub summit: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct District {
    #[serde(default)]
    pub city: bool,
    pub id: String,
    pub name: String,
    pub bounds: [f32; 4],
    pub entry: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
pub struct WorldObjectDefinition {
    pub id: String,
    pub name: String,
    pub prefab: String,
    pub position: [f32; 3],
    #[serde(default)]
    pub yaw: f32,
    pub interaction: Option<String>,
    #[serde(default)]
    pub alternatives: Vec<String>,
    #[serde(default)]
    pub examine: Option<String>,
    #[serde(default)]
    pub collision_radius: f32,
    #[serde(default)]
    pub patrol: Option<PatrolDefinition>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PatrolDefinition {
    pub speed: f32,
    pub pause: f32,
    pub points: Vec<[f32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CharacterRig {
    #[serde(default)]
    pub long_skirt: bool,
    #[serde(default)]
    pub head: Option<String>,
    #[serde(default)]
    pub forearm: Option<String>,
    #[serde(default)]
    pub foot: Option<String>,
    pub body: String,
    pub arm: String,
    pub thigh: String,
    pub shin: String,
}

impl CharacterRig {
    pub fn paths(&self) -> impl Iterator<Item = &String> {
        [&self.body, &self.thigh, &self.shin, &self.arm]
            .into_iter()
            .chain(&self.head)
            .chain(&self.forearm)
            .chain(&self.foot)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum LampKind {
    Paper,
    Window,
    Flame,
    Spirit,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LampDefinition {
    pub kind: LampKind,
    pub position: [f32; 3],
    #[serde(default = "default_size")]
    pub size: f32,
    #[serde(default)]
    pub lumens: f32,
    #[serde(default)]
    pub reflection: bool,
    /// Local X/Z offset to clear a quay or the hull of a boat.
    #[serde(default)]
    pub reflection_offset: [f32; 2],
}

fn default_size() -> f32 {
    1.
}

#[derive(Clone, Debug, Deserialize)]
pub struct StockDefinition {
    pub resource: String,
    pub full: String,
    pub empty: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tether {
    /// A unit-length line extending from the origin to local +Y.
    pub line: String,
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub seconds: f32,
    #[serde(default)]
    pub start_pitch: f32,
}

impl Tether {
    pub fn valid(&self) -> bool {
        use bevy_math::Vec3;
        let from = Vec3::from_array(self.from);
        let to = Vec3::from_array(self.to);
        self.seconds.is_finite()
            && self.seconds > 0.
            && self.start_pitch.is_finite()
            && from.is_finite()
            && to.is_finite()
            && from.dot(to) > 0.
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct IdlePart {
    /// Face the current challenger and animate the server's bout turns.
    #[serde(default)]
    pub duelist: bool,
    #[serde(default)]
    pub lamps: Vec<LampDefinition>,
    #[serde(default)]
    pub tether: Option<Tether>,
    /// Local displacement over one recovery, independent of rocking or spin.
    #[serde(default)]
    pub travel: Option<[f32; 3]>,
    pub model: String,
    pub pivot: [f32; 3],
    #[serde(default)]
    pub radians: [f32; 3],
    /// A full revolution per period, in the model's local coordinates.
    #[serde(default)]
    pub spin_axis: Option<[f32; 3]>,
    pub period: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Hoist {
    pub arm: String,
    pub load: String,
    pub cargo: String,
    pub pivot: [f32; 3],
    pub length: f32,
    /// Local arm angles in radians.
    pub rest: f32,
    pub raised: f32,
    pub return_seconds: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PrefabDefinition {
    #[serde(default)]
    pub hoist: Option<Hoist>,
    #[serde(default)]
    pub idle_parts: Vec<IdlePart>,
    #[serde(default)]
    pub recovery_parts: Vec<IdlePart>,
    #[serde(default)]
    pub stock: Option<StockDefinition>,
    #[serde(default)]
    pub lamps: Vec<LampDefinition>,
    #[serde(default)]
    pub recovery_lamps: Vec<LampDefinition>,
    #[serde(default)]
    pub floating: bool,
    // Local bottom centre (x,y,z) and size (width,height,depth) of each box.
    #[serde(default)]
    pub sight_boxes: Vec<[f32; 6]>,
    #[serde(default)]
    pub cutaway_model: Option<String>,
    #[serde(default)]
    pub cutaway_pick_box: Option<[f32; 6]>,
    #[serde(default)]
    pub depleted_model: Option<String>,
    #[serde(default)]
    pub character: Option<CharacterRig>,
    pub id: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub pick_size: Option<[f32; 3]>,
    // Opt in for open frames and other silhouettes with gaps.
    #[serde(default)]
    pub mesh_pick: bool,
    // Offset parts of a clickable object share the same action and approach point.
    #[serde(default)]
    pub extra_pick_boxes: Vec<[f32; 6]>,
    #[serde(default)]
    pub sprite: Option<String>,
    #[serde(default)]
    pub sprite_size: Option<[f32; 2]>,
    pub parts: Vec<ModelPartDefinition>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ModelPartDefinition {
    pub shape: ShapeDefinition,
    pub color: String,
    pub transform: PartTransform,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct PartTransform {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
pub enum ShapeDefinition {
    Cuboid { size: [f32; 3] },
    Sphere { radius: f32 },
    Cylinder { radius: f32, height: f32 },
    Cone { radius: f32, height: f32 },
    Capsule { radius: f32, length: f32 },
}

#[cfg(feature = "client")]
pub fn load_definitions(mut database: ResMut<ContentDatabase>) {
    let base = definitions_dir();
    database.game = read_ron(base.join("gameplay.ron"));
    database.world = read_ron(base.join("world.ron"));
    database
        .world
        .validate_stations()
        .expect("Invalid station groups in world.ron");
    for district in &database.world.districts {
        debug!("District {} starts at {:?}", district.id, district.entry);
    }
    let prefabs: Vec<PrefabDefinition> = read_ron(base.join("prefabs.ron"));
    database.world.locate_residents(&prefabs);
    database.prefabs = prefabs
        .into_iter()
        .map(|prefab| (prefab.id.clone(), prefab))
        .collect();

    info!(
        "Loaded {} skills, {} items, {} quests, {} interactions, {} world objects, and {} prefabs",
        database.game.skills.len(),
        database.game.items.len(),
        database.game.quests.len(),
        database.game.interactions.len(),
        database.world.objects.len(),
        database.prefabs.len()
    );
}

pub fn definitions_dir() -> PathBuf {
    std::env::var_os("SIAMSCAPE_CONTENT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/definitions"))
}

fn read_ron<T: DeserializeOwned>(path: PathBuf) -> T {
    #[cfg(target_arch = "wasm32")]
    let source = {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            fn siamDefinition(name: &str) -> String;
        }
        siamDefinition(path.file_name().unwrap().to_str().unwrap())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let source = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("Could not read {}: {error}", path.display()));
    ron::from_str(&source)
        .unwrap_or_else(|error| panic!("Could not parse {}: {error}", path.display()))
}

#[cfg(feature = "client")]
pub fn parse_color(hex: &str) -> Color {
    let trimmed = hex.trim_start_matches('#');
    if trimmed.len() == 6 {
        if let Ok(rgb) = u32::from_str_radix(trimmed, 16) {
            return Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
        }
    }
    Color::srgb(0.8, 0.2, 0.8)
}
