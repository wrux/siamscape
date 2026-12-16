use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

pub const TICK_MS: u32 = 50;
pub const TRADE_RANGE: f32 = 6.;
pub const FOLLOW_RANGE: f32 = 24.;
pub const GROUP_LIMIT: usize = 5;
pub const CHAT_LIMIT: usize = 80;
pub const CHAT_DELAY_MS: u64 = 900;
pub const RALLY_DELAY_MS: u64 = 3000;
pub const RALLY_DURATION_MS: u64 = 12000;
pub const CHAT_RANGE: f32 = 18.;
pub const PICKUP_REACH: f32 = 1.6;
pub const PRIVATE_SECONDS: u64 = 20;
pub const DROP_SECONDS: u64 = 120;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GroundItem {
    pub id: u64,
    pub item: String,
    pub quantity: u32,
    pub position: [f32; 2],
    pub public: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GroundAction {
    Drop {
        slot: usize,
        item: String,
        expected: u32,
        quantity: u32,
    },
    Take {
        id: u64,
    },
}

pub use crate::content::Emote;

impl Emote {
    pub fn duration(self) -> f32 {
        match self {
            Self::Wai => 2.6,
            Self::Wave => 2.25,
            Self::Cheer => 2.4,
            Self::Lotus => 4.2,
            Self::Reel => 3.4,
            Self::Drum => 3.2,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Gesture {
    pub kind: Emote,
    pub elapsed: f32,
    pub yaw: f32,
}

impl Gesture {
    pub fn new(kind: Emote, yaw: f32) -> Self {
        Self {
            kind,
            elapsed: 0.,
            yaw: yaw.rem_euclid(std::f32::consts::TAU),
        }
    }

    pub fn advance(&mut self, dt: f32) -> bool {
        self.elapsed += dt;
        self.elapsed < self.kind.duration()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GroupAction {
    Invite { player_id: u64 },
    Respond { token: u64, accept: bool },
    Leave { revision: u64 },
    Transfer { revision: u64, player_id: u64 },
    Remove { revision: u64, player_id: u64 },
    SharePlace { revision: u64, object_id: String },
    ShareSpot { revision: u64 },
    LiveMap { revision: u64, enabled: bool },
    Send { revision: u64, text: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SwapAction {
    Invite {
        player_id: u64,
    },
    Set {
        revision: u64,
        item: String,
        quantity: u32,
    },
    Accept {
        revision: u64,
    },
    Confirm {
        revision: u64,
    },
    Decline {
        token: u64,
    },
}

pub type Basket = std::collections::BTreeMap<String, u32>;
pub const SWAP_SLOTS: usize = 5;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SwapView {
    pub token: u64,
    pub revision: u64,
    pub peer: u64,
    pub name: String,
    pub incoming: bool,
    pub waiting: bool,
    pub review: bool,
    pub mine: Basket,
    pub theirs: Basket,
    pub ready: bool,
    pub peer_ready: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Ground {
        action: GroundAction,
    },
    Swap {
        action: SwapAction,
    },
    Shop {
        object_id: String,
        order: Option<ShopOrder>,
    },
    SetQuickItem {
        item_id: String,
        enabled: bool,
    },
    SetLeftClick {
        object: String,
        choice: Option<LeftClick>,
    },
    Bookmark {
        edit: BookmarkEdit,
    },
    SetCompactGame {
        enabled: bool,
    },
    SetTabHud {
        settings: TabHud,
    },
    Group {
        action: GroupAction,
    },
    Storage {
        object_id: String,
        order: StorageOrder,
    },
    Emote {
        kind: Emote,
        #[serde(default)]
        toward: Option<u64>,
        #[serde(default)]
        yaw: f32,
    },
    CloseMarket,
    Market {
        object_id: String,
        order: MarketOrder,
    },
    Eat {
        item_id: String,
    },
    SetPin {
        pin: Option<MapPin>,
    },
    ReadUnlocks {
        keys: Vec<String>,
    },
    SetXpHud {
        settings: XpHud,
    },
    SetGoal {
        skill: Option<String>,
        level: u8,
    },
    Combat {
        input: CombatInput,
    },
    TogglePrayer,
    Rally {
        point: [f32; 2],
    },
    Whisper {
        player_id: u64,
        text: String,
    },
    AddFriend {
        player_id: u64,
    },
    RemoveFriend {
        slot: u8,
    },
    Ignore {
        player_id: u64,
    },
    Unignore {
        slot: u8,
    },
    SetPrivateChat {
        enabled: bool,
    },
    SetPrivateAudience {
        mode: PrivateMode,
    },
    Say {
        text: String,
    },
    Join {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ticket: Option<String>,
        #[serde(default)]
        name: String,
        #[serde(default)]
        account_id: String,
        #[serde(default)]
        start: Option<String>,
    },
    Compare {
        player_id: u64,
    },
    Follow {
        player_id: Option<u64>,
    },
    Teleport {
        city: String,
    },
    TeleportToResident {
        object_id: String,
    },
    TeleportTo {
        point: [f32; 2],
    },
    SetWorn {
        item_id: String,
        worn: bool,
    },
    RestoreEnergy {
        item_id: String,
    },
    MoveItem(SlotMove),
    ToggleRun,
    MoveTo {
        destination: [f32; 3],
    },
    MoveInput {
        direction: [f32; 2],
    },
    EndDialogue,
    StopWalking,
    StopGathering,
    Cast {
        spell: String,
        #[serde(default)]
        repeat: bool,
    },
    Interact {
        #[serde(default)]
        repeat: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rounds: Option<u8>,
        object_id: String,
        interaction_id: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Ground {
        items: Vec<GroundItem>,
    },
    Swap {
        view: Option<SwapView>,
        notice: String,
    },
    Shop {
        object_id: String,
        notice: String,
    },
    GroupState {
        revision: u64,
        members: Vec<(u64, String)>,
        invitation: Option<(u64, String)>,
        text: String,
    },
    GroupLive {
        revision: u64,
        player_id: u64,
        position: Option<[f32; 2]>,
    },
    GroupSpot {
        revision: u64,
        player_id: u64,
        position: [f32; 2],
    },
    GroupPlace {
        revision: u64,
        player_id: u64,
        object_id: String,
    },
    GroupChat {
        player_id: u64,
        player_name: String,
        text: String,
    },
    Storage {
        object_id: String,
        notice: String,
    },
    Sales {
        offers: Vec<Offer>,
        reminder: bool,
    },
    MarketUpdate {
        change: MarketChange,
    },
    Market {
        offers: Vec<Offer>,
        notice: String,
    },
    Comparison {
        player_id: u64,
        name: String,
        levels: HashMap<String, u8>,
    },
    Following {
        leader: Option<(u64, String)>,
    },
    JoinRejected {
        reason: String,
    },
    Welcome {
        player_id: u64,
        state: PlayerGameState,
    },
    PlayerState {
        player_id: u64,
        state: PlayerGameState,
    },
    Snapshot {
        tick: u64,
        #[serde(default)]
        npcs: HashMap<String, [f32; 2]>,
        #[serde(default)]
        work: Vec<Work>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hits: Vec<Hit>,
        players: Vec<PlayerSnapshot>,
    },
    Rally {
        player_id: u64,
        player_name: String,
        point: [f32; 2],
    },
    Whisper {
        peer_id: u64,
        peer_name: String,
        outgoing: bool,
        text: String,
    },
    FriendPresence {
        online: Vec<(u8, u64)>,
    },
    IgnoreNotice {
        ignored: Option<u64>,
        text: String,
    },
    WhisperUnavailable {
        peer_id: u64,
    },
    Speech {
        player_id: u64,
        player_name: String,
        text: String,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Run {
    pub enabled: bool,
    pub energy: f32,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            enabled: false,
            energy: 100.,
        }
    }
}

impl Run {
    fn rested(&self) -> bool {
        !self.enabled && self.energy == 100.
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SlotMove {
    pub from: usize,
    pub to: usize,
    pub item_id: String,
    pub swap: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub insert: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MapPin {
    Quest(String),
    Training {
        object: String,
        action: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        supplies: bool,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TimeTrial {
    pub quest: String,
    pub elapsed_ms: u32,
    pub limit_ms: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum XpSource {
    #[default]
    Total,
    Session,
    Skill(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum XpPosition {
    Left,
    Center,
    #[default]
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum XpSize {
    Compact,
    #[default]
    Normal,
    Large,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct XpHud {
    pub visible: bool,
    pub source: XpSource,
    pub mute_drops: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub detailed_drops: bool,
    pub position: XpPosition,
    pub size: XpSize,
}

impl XpHud {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpellKind {
    #[default]
    All,
    Combat,
    Utility,
}

impl SpellKind {
    fn is_all(&self) -> bool {
        *self == Self::All
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorldLabels {
    #[default]
    Nearby,
    Expanded,
    Off,
}

impl WorldLabels {
    fn nearby(&self) -> bool {
        *self == Self::Nearby
    }
    #[cfg(feature = "client")]
    pub fn next(self) -> Self {
        match self {
            Self::Nearby => Self::Expanded,
            Self::Expanded => Self::Off,
            Self::Off => Self::Nearby,
        }
    }
}

/// Digits in Skills, Pack, Quests, Combat, Gear, Prayer, Spells order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabHud {
    #[serde(skip_serializing_if = "WorldLabels::nearby")]
    pub labels: WorldLabels,
    pub digits: [u8; 7],
    pub bottom: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub insert_stacks: bool,
    #[serde(skip_serializing_if = "SpellKind::is_all")]
    pub spells: SpellKind,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ready_only: bool,
}
impl Default for TabHud {
    fn default() -> Self {
        Self {
            labels: WorldLabels::Nearby,
            digits: [1, 2, 3, 4, 5, 6, 7],
            bottom: false,
            insert_stacks: false,
            spells: SpellKind::All,
            ready_only: false,
        }
    }
}
impl TabHud {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(&self) -> bool {
        self.digits
            .iter()
            .enumerate()
            .all(|(i, d)| *d <= 9 && !self.digits[..i].contains(d))
    }
    #[cfg(any(feature = "client", test))]
    pub fn bind(mut self, tab: usize, digit: u8) -> Self {
        if let Some(other) = self.digits.iter().position(|&d| d == digit) {
            self.digits.swap(tab, other);
        } else {
            self.digits[tab] = digit;
        }
        self
    }
}
#[cfg(test)]
#[test]
fn tab_shortcuts_swap_and_reuse_free_numbers() {
    let mut layout = TabHud::default();
    for tab in 0..7 {
        for digit in 0..=9 {
            let before = layout;
            layout = layout.bind(tab, digit);
            assert!(layout.valid());
            assert_eq!(layout.digits[tab], digit);
            assert_eq!(layout.bind(tab, before.digits[tab]), before);
        }
    }
    assert!(!layout.bind(0, 10).valid());
    layout.digits[2] = layout.digits[3];
    assert!(!layout.valid());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivateMode {
    On,
    Friends,
    Off,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeftClick {
    pub action: String,
    pub repeat: bool,
}

impl LeftClick {
    // Only ordinary station menu actions can become permanent defaults.
    pub fn definition<'a>(
        &self,
        game: &'a crate::content::GameDefinitions,
        object: &'a crate::content::WorldObjectDefinition,
    ) -> Option<&'a crate::content::InteractionDefinition> {
        let primary = object.interaction.as_deref()?;
        game.menu_actions(object, primary)
            .find(|d| d.id == self.action && (!self.repeat || d.repeatable()))
    }
}

pub const BOOKMARK_SLOTS: usize = 6;
pub const BOOKMARK_LENGTH: usize = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub slot: usize,
    pub name: String,
    pub point: [f32; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BookmarkEdit {
    Save { slot: usize, name: String },
    Remove { expected: Bookmark },
}

impl PlayerGameState {
    pub fn bookmark(&self, slot: usize) -> Option<&Bookmark> {
        self.bookmarks.iter().find(|b| b.slot == slot)
    }

    // Capture the host's position, never a coordinate supplied by a client.
    // Removing an old row must not erase a later replacement in that slot.
    pub fn edit_bookmark(&mut self, edit: BookmarkEdit, point: [f32; 2]) -> bool {
        match edit {
            BookmarkEdit::Save { slot, name } => {
                let name = name.trim();
                if slot >= BOOKMARK_SLOTS
                    || self.bookmark(slot).is_some()
                    || name.is_empty()
                    || name.chars().count() > BOOKMARK_LENGTH
                    || name.chars().any(char::is_control)
                    || !point.iter().all(|n| n.is_finite())
                {
                    return false;
                }
                self.bookmarks.push(Bookmark {
                    slot,
                    name: name.into(),
                    point,
                });
            }
            BookmarkEdit::Remove { expected } => {
                let Some(i) = self.bookmarks.iter().position(|b| b == &expected) else {
                    return false;
                };
                self.bookmarks.remove(i);
            }
        }
        true
    }

    pub fn read_unlocks(&mut self, keys: &[String]) -> bool {
        if keys.len() > 4 {
            return false;
        }
        let before = self.unread_unlocks.len();
        for key in keys {
            self.unread_unlocks.remove(key);
        }
        before != self.unread_unlocks.len()
    }

    pub fn preferred_action<'a>(
        &self,
        game: &'a crate::content::GameDefinitions,
        object: &'a crate::content::WorldObjectDefinition,
        primary: &str,
    ) -> Option<(&'a crate::content::InteractionDefinition, u8)> {
        // A temporary quest checkpoint always takes precedence.
        if object.interaction.as_deref() != Some(primary) {
            return None;
        }
        let pref = self.left_clicks.get(&object.id)?;
        let def = pref.definition(game, object)?;
        let rounds = if pref.repeat {
            def.repeat_count(&self.inventory).max(1)
        } else {
            1
        };
        Some((def, rounds))
    }

    pub fn set_left_click(&mut self, object: String, choice: Option<LeftClick>) -> bool {
        if let Some(choice) = choice {
            if self.left_clicks.get(&object) == Some(&choice) {
                return false;
            }
            self.left_clicks.insert(object, choice);
            true
        } else {
            self.left_clicks.remove(&object).is_some()
        }
    }

    pub fn private_mode(&self) -> PrivateMode {
        if self.private_chat_off {
            PrivateMode::Off
        } else if self.private_friends_only {
            PrivateMode::Friends
        } else {
            PrivateMode::On
        }
    }
}

pub const FRIEND_LIMIT: u8 = 12;
pub const IGNORE_LIMIT: u8 = 16;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SocialEntry {
    pub slot: u8,
    pub name: String,
    // Only present in the server save. Never send character keys over the wire.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub character: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PlayerGameState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub dialogue_steps: HashMap<String, u32>,
    /// Degrees about +Y, measured from +Z. Older saves and snapshots face south.
    #[serde(default)]
    pub facing: i16,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub left_clicks: HashMap<String, LeftClick>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub quick_items: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "TabHud::is_default")]
    pub tab_hud: TabHud,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compact_game: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocast: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_prayer: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignored: Vec<SocialEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub friends: Vec<SocialEntry>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private_chat_off: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private_friends_only: bool,
    #[serde(default, skip_serializing_if = "XpHud::is_default")]
    pub xp_hud: XpHud,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub unread_unlocks: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub combat_styles: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub manual_combat: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub opening_special: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial: Option<TimeTrial>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub best_ms: HashMap<String, u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub worn: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_pin: Option<MapPin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub training_goal: Option<(String, u8, u64)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub run_enabled: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pack_slots: Vec<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outfit: Option<String>,
    pub skill_xp: HashMap<String, u64>,
    pub inventory: HashMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub collected: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub storage: HashMap<String, u32>,
    // Ordered item IDs only. An absent quantity represents a reserved slot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chest_slots: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_slots: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub diary_stamps: std::collections::BTreeSet<String>,
    pub quests: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub completions: HashMap<String, u32>,
    pub quest_steps: HashMap<String, usize>,
    pub flags: HashMap<String, bool>,
    pub journal: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerSnapshot {
    /// Trading capability only. Never include account IDs or privacy settings.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_trade: bool,
    /// Transient attention only. Replies and quest state remain private.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub talking_to: Option<String>,
    /// Degrees about +Y, measured from +Z. Older saves and snapshots face south.
    #[serde(default)]
    pub facing: i16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub worn: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gesture: Option<Gesture>,
    #[serde(default, skip_serializing_if = "Run::rested")]
    pub run: Run,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outfit: Option<String>,
    pub id: u64,
    pub name: String,
    pub position: [f32; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gathering {
    pub player: u64,
    pub completed: u8,
    pub total: u8,
    pub yielding: bool,
}

/// Recent exchanges stay in snapshots briefly, even when a bout has ended.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Fighter {
    Player(u64),
    Trainer(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hit {
    pub target: Fighter,
    pub amount: u16,
    pub remaining: f32,
}

pub const HIT_SECONDS: f32 = 0.85;

// A reserved resource has an owner. A recovering one has no owner.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Work {
    /// Per-round time fixed by the server at reservation, including mastery and tools.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gathering: Option<Gathering>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bout: Option<Bout>,
    pub object_id: String,
    pub interaction_id: String,
    pub owner: Option<u64>,
    pub remaining: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bout {
    #[serde(default)]
    pub motion: crate::content::StyleMotion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell: Option<String>,
    pub manual: bool,
    pub queued: bool,
    pub special: u16,
    // Only the simulation needs to distinguish spent energy from missing gear.
    #[serde(skip)]
    pub special_spent: bool,
    #[serde(skip)]
    pub power_skill: Option<String>,
    pub charged: bool,
    pub health: u16,
    pub maximum: u16,
    pub opponent: u16,
    pub power: u16,
    pub guard: u16,
    pub prayer: u16,
    pub protected: bool,
    #[serde(default)]
    pub prayer_id: String,
    #[serde(default)]
    pub food_wait: u8,
    pub turn: u32,
    pub last_hit: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StorageOrder {
    Browse,
    Deposit { item: String, quantity: u32 },
    Withdraw { item: String, quantity: u32 },
    StoreSpare,
    KeepSlots { enabled: bool },
    ReleaseSlot { item: String },
    WithdrawSpare { item: String },
}

pub const MAX_PRICE: u32 = 9999;
pub const MAX_LOT: u32 = 99;
pub const MAX_OFFERS: usize = 6;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MarketOrder {
    Browse,
    List {
        item: String,
        quantity: u32,
        price: u32,
    },
    Buy {
        id: i64,
    },
    Cancel {
        id: i64,
    },
    Collect {
        id: i64,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Offer {
    pub id: i64,
    pub item: String,
    pub quantity: u32,
    pub price: u32,
    pub mine: bool,
    pub sold: bool,
}

impl Work {
    // Station IDs are nonempty. A spell travels with the caster in snapshots.
    pub fn casting_for(&self, actor: u64) -> bool {
        self.object_id.is_empty() && self.owner == Some(actor)
    }

    pub fn yielding(&self) -> bool {
        self.gathering.as_ref().is_some_and(|g| g.yielding)
    }

    pub fn gathering_for(&self, player: u64) -> bool {
        self.gathering.as_ref().is_some_and(|g| g.player == player)
    }
}

/// Public ledger changes never carry a seller, buyer or private receipt.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MarketChange {
    Listed { offer: Offer },
    Removed { id: i64 },
}

impl MarketChange {
    // Match the database order (own rows first, then total price and ID).
    // Used both for pending server replies and live client views.
    pub fn apply(&self, rows: &mut Vec<Offer>) -> bool {
        match self {
            Self::Listed { offer } => {
                if offer.mine || offer.sold || rows.iter().any(|o| o.id == offer.id) {
                    return false;
                }
                let index =
                    rows.partition_point(|o| o.mine || (o.price, o.id) < (offer.price, offer.id));
                rows.insert(index, offer.clone());
                true
            }
            Self::Removed { id } => {
                let before = rows.len();
                rows.retain(|o| o.mine || o.id != *id);
                rows.len() != before
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CombatInput {
    Autocast { spell: Option<String> },
    Prayer { id: String },
    Style { category: String, style: String },
    Auto { enabled: bool },
    Strike,
    OpeningSpecial { enabled: bool },
    Special,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShopOrder {
    pub item: String,
    pub quantity: u32,
    pub buy: bool,
    pub unit_price: u32,
}
