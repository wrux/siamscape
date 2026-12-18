mod gestures;
pub(crate) use gestures::gallery;
mod history;
mod layout;
mod overhead;
mod signs;
use crate::{
    game::GameSession,
    network::NetworkClient,
    protocol::{CHAT_DELAY_MS, CHAT_LIMIT, Emote},
    ui::label,
};
use bevy::{
    input::{InputSystems, keyboard::KeyboardInput},
    prelude::*,
    ui::RelativeCursorPosition,
};
pub use history::Channel;
pub(crate) use history::{Destination, Link};
use history::{Draft, History, Peer};
pub(crate) use overhead::{SpeakerTarget, nameplate};
pub(crate) use signs::{Sign, SignTarget};
use std::collections::HashMap;

pub fn install(app: &mut App) {
    app.init_resource::<Chat>()
        .add_systems(Startup, signs::setup)
        .add_systems(
            PostUpdate,
            signs::position
                .after(overhead::position)
                .after(crate::ui::quest_marks::update),
        )
        .add_systems(Startup, configure.after(crate::content::load_definitions))
        .add_systems(PreUpdate, compose.after(InputSystems))
        .add_systems(Update, update_panel.after(crate::game::work_feedback))
        .add_systems(
            PostUpdate,
            overhead::position
                .after(TransformSystems::Propagate)
                .after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
        );
}

fn configure(mut chat: ResMut<Chat>, content: Res<crate::content::ContentDatabase>) {
    chat.history.configure(&content.game);
}

#[derive(Default, Resource)]
pub struct Chat {
    history: History,
    bubbles: HashMap<u64, Entity>,

    draft: Option<Draft>,
    reply: Option<Peer>,
    next_send: f64,
    pub(crate) online_friends: HashMap<u8, u64>,
    pub(crate) members: Vec<(u64, String)>,
    pub(crate) invitation: Option<(u64, String)>,
    pub(crate) revision: u64,
    pub(crate) shared_place: Option<Destination>,
    pub(crate) live: HashMap<u64, Vec2>,
}

#[derive(Component)]
struct Speech {
    owner: u64,
    remaining: f32,
}

impl Chat {
    pub(crate) fn search_log(&mut self, channel: Channel) {
        self.history.start_search(channel);
    }
    pub(crate) fn clear_log(&mut self, channel: Channel) {
        self.history.clear(channel);
    }
    pub(crate) fn overhead_only(&self) -> bool {
        self.history.overhead_only
    }
    pub(crate) fn set_overhead_only(&mut self, enabled: bool) {
        self.history.overhead_only = enabled;
    }

    pub(crate) fn player_role(&self, id: u64) -> crate::chart::local::PlayerRole {
        crate::chart::local::PlayerRole::resolve(id, &self.members, &self.online_friends)
    }

    pub(crate) fn can_invite(&self, actor: u64, id: u64) -> bool {
        self.members.first().is_none_or(|m| m.0 == actor)
            && self.members.len() < crate::protocol::GROUP_LIMIT
            && !self.members.iter().any(|m| m.0 == id)
    }

    pub fn group_state(
        &mut self,
        revision: u64,
        members: Vec<(u64, String)>,
        invitation: Option<(u64, String)>,
        text: String,
    ) {
        if revision != self.revision {
            self.shared_place = None;
            self.live.clear();
            self.history.expire_places();
        }
        self.revision = revision;
        self.members = members;
        self.invitation = invitation;
        self.history.push(Channel::Group, text);
        if self
            .draft
            .as_ref()
            .and_then(|d| d.group)
            .is_some_and(|old| old != revision)
        {
            self.draft = None;
            self.history
                .push(Channel::Group, "Group changed. Draft cancelled.".into());
        }
    }
    pub(crate) fn destination_name(
        &self,
        destination: Destination,
        db: &crate::content::ContentDatabase,
    ) -> Option<String> {
        match destination {
            Destination::Live(id) => {
                self.live.get(&id)?;
                let (_, name) = self.members.iter().find(|m| m.0 == id)?;
                Some(format!("{name} (live)"))
            }
            Destination::Object(i) => Some(db.world.objects.get(i)?.name.clone()),
            Destination::Spot { sender, .. } => {
                let (_, name) = self.members.iter().find(|m| m.0 == sender)?;
                Some(format!("{name}'s spot"))
            }
        }
    }
    pub(crate) fn group_live(
        &mut self,
        revision: u64,
        id: u64,
        position: Option<[f32; 2]>,
        outgoing: bool,
    ) {
        if revision != self.revision {
            return;
        }
        let Some((_, name)) = self.members.iter().find(|m| m.0 == id) else {
            return;
        };
        let link = Destination::Live(id);
        if let Some(point) = position {
            if self.live.insert(id, Vec2::from_array(point)).is_none() {
                self.history.share_place(
                    revision,
                    link,
                    format!("{name} shared a live location for 5 min."),
                    outgoing,
                );
            }
        } else if self.live.remove(&id).is_some() {
            self.history.retire_links(Some(link));
            self.history
                .push(Channel::Group, format!("{name} stopped sharing."));
        }
    }
    pub(crate) fn group_place(
        &mut self,
        revision: u64,
        sender: u64,
        destination: Destination,
        name: &str,
        area: &str,
        outgoing: bool,
    ) {
        if revision != self.revision {
            return;
        }
        let Some((_, player)) = self.members.iter().find(|m| m.0 == sender) else {
            return;
        };
        self.shared_place = Some(destination);
        self.history.share_place(
            revision,
            destination,
            format!("{player}  /  {name}  /  {area}"),
            outgoing,
        );
    }

    pub fn group_line(&mut self, id: u64, name: String, text: String, outgoing: bool) {
        self.history.append(
            Channel::Group,
            format!("[Group] {name}  >  {text}"),
            (!outgoing).then_some(Peer { id, name }),
            outgoing,
        );
    }
    pub fn game_notice(&mut self, text: String) {
        self.history.push(Channel::Game, text);
    }

    pub fn welcome(&mut self, state: &crate::protocol::PlayerGameState) {
        self.history.welcome(state);
        self.history
            .push(Channel::Game, "Welcome to Siamscape.".into());
    }
    pub fn message(&mut self, id: u64, name: String) {
        self.history.end_search(false);
        self.history.show(Channel::Private);
        let peer = Peer { id, name };
        self.reply = Some(peer.clone());
        self.draft = Some(Draft {
            to: Some(peer),
            group: None,
            text: String::new(),
        });
    }
    pub fn whisper(&mut self, id: u64, name: String, outgoing: bool, text: String) {
        let peer = Peer { id, name };
        let direction = if outgoing { "To" } else { "From" };
        self.history.append(
            Channel::Private,
            format!("{direction} {}  >  {text}", peer.name),
            Some(peer.clone()),
            outgoing,
        );
        self.reply = Some(peer);
    }
    pub fn ignore_notice(&mut self, ignored: Option<u64>, text: String) {
        if let Some(id) = ignored {
            self.history.unlink(id);
            self.bubbles.remove(&id);
            if self.reply.as_ref().is_some_and(|peer| peer.id == id) {
                self.reply = None;
            }
            if self
                .draft
                .as_ref()
                .and_then(|draft| draft.to.as_ref())
                .is_some_and(|peer| peer.id == id)
            {
                self.draft = None;
            }
        }
        let channel = match self.history.filter {
            Channel::All => Channel::Game,
            filter => filter,
        };
        self.history.offset = 0;
        self.history.push(channel, text);
    }
    pub fn unavailable(&mut self, id: u64) {
        if self.reply.as_ref().is_some_and(|p| p.id == id) {
            self.reply = None;
        }
        self.history.push(
            Channel::Private,
            "Private message not sent. That player is unavailable.".into(),
        );
    }
    fn begin(&mut self, private: bool) {
        if self.draft.is_some() || self.history.search().is_some() {
            return;
        }
        if private || self.history.filter == Channel::Private {
            self.history.show(Channel::Private);
            if let Some(peer) = self.reply.clone() {
                self.message(peer.id, peer.name);
            }
        } else {
            if self.history.filter == Channel::Group {
                if !self.members.is_empty() {
                    self.history.show(Channel::Group);
                    self.draft = Some(Draft {
                        group: Some(self.revision),
                        ..default()
                    });
                }
                return;
            }
            self.history.show(if self.history.filter == Channel::Game {
                Channel::Nearby
            } else {
                self.history.filter
            });
            self.draft = Some(Draft::default());
        }
    }
    pub fn receive(
        &mut self,
        commands: &mut Commands,
        owner: u64,
        name: &str,
        text: &str,
        outgoing: bool,
    ) {
        self.history.speech(owner, name, text, outgoing);
        let bubble = commands
            .spawn((
                Speech {
                    owner,
                    remaining: 5.,
                },
                Node {
                    position_type: PositionType::Absolute,
                    max_width: px(304),
                    padding: UiRect::axes(px(9), px(4)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                overhead::anchor(owner),
                BackgroundColor(Color::srgba(0.1, 0.055, 0.03, 0.84)),
                TextLayout::justify(Justify::Center),
                label(text, 17., Color::srgb(1., 0.89, 0.36)),
            ))
            .id();
        self.bubbles.insert(owner, bubble);
    }
}

fn compose(
    atlas: Single<&Node, With<crate::ui::wayfinding::Atlas>>,
    mut events: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut chat: ResMut<Chat>,
    network: Res<NetworkClient>,
    guide: Res<crate::ui::guide::Guide>,
    market: Res<crate::ui::market::Market>,
    talk: Res<crate::ui::dialogue::Conversation>,
    menu: Res<crate::pointer::Menu>,
    time: Res<Time<Real>>,
) {
    if atlas.display != Display::None {
        events.clear();
        return;
    }
    if !network.connected
        || network.paused()
        || guide.open()
        || market.open()
        || talk.open()
        || (menu.root.is_some() && !menu.chat_controls_open())
    {
        chat.draft = None;
        chat.history.end_search(false);
        events.clear();
        return;
    }
    // Leave Escape to the menu, and never submit a draft behind it.
    if menu.root.is_some() {
        events.clear();
        return;
    }
    // Search owns the entire input frame, including the key that closes it.
    // Never send text or submit a suspended draft on the same frame.
    if chat.history.search().is_some() {
        for event in events.read().filter(|ev| ev.state.is_pressed()) {
            match event.key_code {
                KeyCode::Enter | KeyCode::NumpadEnter if !event.repeat => {
                    chat.history.end_search(true)
                }
                KeyCode::Escape => chat.history.end_search(false),
                KeyCode::Backspace => chat.history.edit_search(None),
                _ => {
                    if let Some(text) = &event.text {
                        chat.history.edit_search(Some(text));
                    }
                }
            }
        }
        keys.reset_all();
        return;
    }
    let mut consumed = chat.draft.is_some();
    for event in events.read().filter(|ev| ev.state.is_pressed()) {
        match event.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter if !event.repeat => {
                consumed = true;
                if let Some(draft) = chat.draft.take() {
                    if !draft.text.trim().is_empty() {
                        if time.elapsed_secs_f64() < chat.next_send {
                            chat.draft = Some(draft);
                        } else {
                            if let Some(revision) = draft.group {
                                network.group(crate::protocol::GroupAction::Send {
                                    revision,
                                    text: draft.text,
                                });
                            } else {
                                network.say(draft.to.map(|peer| peer.id), draft.text);
                            }
                            chat.next_send = time.elapsed_secs_f64() + CHAT_DELAY_MS as f64 / 1000.;
                        }
                    }
                } else {
                    chat.begin(keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
                }
            }
            KeyCode::Escape if chat.draft.is_some() => {
                chat.draft = None;
            }
            KeyCode::Backspace => {
                if let Some(draft) = &mut chat.draft {
                    draft.text.pop();
                }
            }
            _ => {
                if let Some(draft) = &mut chat.draft
                    && let Some(text) = &event.text
                {
                    let room = CHAT_LIMIT.saturating_sub(draft.text.chars().count());
                    draft
                        .text
                        .extend(text.chars().filter(|c| !c.is_control()).take(room));
                }
            }
        }
    }
    // Process text before gameplay reads shortcuts, including the frame Enter sends it.
    if consumed {
        keys.reset_all();
    }
}

#[derive(Component, Clone, Copy)]
pub(crate) enum Part {
    Gallery,
    Music,
    Gesture(Emote),
    Filter(Channel),
}

#[derive(Component)]
pub struct LogPanel;
#[derive(Component)]
pub(crate) struct Line {
    index: usize,
    speaker: Option<Peer>,
    private: bool,
    pub(crate) link: Option<Link>,
    pub(crate) trade_token: Option<u64>,
}
impl Line {
    pub(crate) fn peer(&self) -> Option<(u64, &str)> {
        self.speaker.as_ref().map(|p| (p.id, p.name.as_str()))
    }
}
#[derive(Component)]
struct Input;
#[derive(Component)]
struct Track;
#[derive(Component)]
struct Thumb;
#[derive(Component)]
struct Caption(Channel);

const INK: Color = Color::srgb(0.17, 0.094, 0.065);
const TEAL: Color = Color::srgb(0.015, 0.26, 0.28);
const ROWS: usize = 5;

fn tab(assets: &AssetServer, part: Part, title: &str, width: f32) -> impl Bundle {
    (
        part,
        RelativeCursorPosition::default(),
        Node {
            width: px(width),
            height: px(32),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        ImageNode::new(assets.load("ui/hud-tab.png"))
            .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
        children![crate::ui::lettering(
            assets,
            title,
            16.,
            crate::ui::CREAM,
            true
        )],
    )
}
fn channel_tab(assets: &AssetServer, channel: Channel) -> impl Bundle {
    (
        Part::Filter(channel),
        RelativeCursorPosition::default(),
        Node {
            width: px(match channel {
                Channel::Game => 46,
                Channel::Group => 73,
                Channel::Private => 96,
                _ => 85,
            }),
            height: px(32),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        ImageNode::new(assets.load("ui/hud-tab.png"))
            .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
        children![(
            Caption(channel),
            crate::ui::lettering(assets, "", 16., crate::ui::CREAM, true)
        )],
    )
}
fn line(assets: &AssetServer, index: usize) -> impl Bundle {
    (
        Line {
            index,
            speaker: None,
            private: false,
            link: None,
            trade_token: None,
        },
        RelativeCursorPosition::default(),
        Node {
            width: percent(100),
            flex_shrink: 0.,
            ..default()
        },
        bevy::text::LineHeight::Px(18.),
        crate::ui::lettering(assets, "", 16., INK, true),
    )
}

pub fn panel(assets: &AssetServer) -> impl Bundle {
    (
        LogPanel,
        RelativeCursorPosition::default(),
        Node {
            height: px(162),
            width: px(516),
            ..default()
        },
        children![
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(6),
                    top: px(1),
                    width: px(484),
                    height: px(90),
                    overflow: Overflow::clip(),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                },
                children![
                    line(assets, 0),
                    line(assets, 1),
                    line(assets, 2),
                    line(assets, 3),
                    line(assets, 4)
                ]
            ),
            (
                Track,
                RelativeCursorPosition::default(),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(1),
                    top: px(1),
                    width: px(17),
                    height: px(90),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BorderColor::all(INK),
                BackgroundColor(Color::srgb(0.33, 0.22, 0.14)),
                children![(
                    Thumb,
                    ImageNode::new(assets.load("ui/hud-grip.png")),
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(15),
                        height: px(24),
                        ..default()
                    }
                )]
            ),
            (
                Input,
                RelativeCursorPosition::default(),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(97),
                    width: percent(100),
                    height: px(27),
                    padding: UiRect::axes(px(6), px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                TextLayout::no_wrap(),
                crate::ui::lettering(assets, "", 16., TEAL, true),
                BackgroundColor(Color::NONE)
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(0),
                    column_gap: px(2),
                    ..default()
                },
                children![
                    tab(assets, Part::Filter(Channel::All), "All", 36.),
                    channel_tab(assets, Channel::Game),
                    channel_tab(assets, Channel::Nearby),
                    channel_tab(assets, Channel::Private),
                    channel_tab(assets, Channel::Group),
                    tab(assets, Part::Gesture(Emote::Wai), "Wai", 35.),
                    tab(assets, Part::Gesture(Emote::Wave), "Wave", 43.),
                    tab(assets, Part::Music, "Music", 46.),
                    tab(assets, Part::Gallery, "More", 40.)
                ]
            )
        ],
    )
}

fn ink(channel: Channel, text: &str) -> Color {
    if channel == Channel::Group {
        return Color::srgb(0.015, 0.30, 0.22);
    }
    if channel == Channel::Private {
        return Color::srgb(0.43, 0.09, 0.43);
    }
    if channel == Channel::Nearby {
        return Color::srgb(0.065, 0.19, 0.53);
    }
    if (text.contains("   /   +") && text.ends_with(" XP"))
        || text.starts_with('+')
        || text.starts_with("Unlocked")
        || text.contains("level is now")
    {
        return Color::srgb(0.03, 0.31, 0.17);
    }
    if text.starts_with("Chatuchak:")
        || text.starts_with("Next:")
        || text.starts_with("Quest")
        || text.starts_with("Welcome")
    {
        return Color::srgb(0.52, 0.13, 0.05);
    }
    INK
}

fn update_panel(
    mut chat: ResMut<Chat>,
    (session, db): (Res<GameSession>, Res<crate::content::ContentDatabase>),
    mut network: ResMut<NetworkClient>,
    orbit: Res<crate::game::OrbitCamera>,
    target: Res<crate::game::MoveTarget>,
    menu: Res<crate::pointer::Menu>,
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time<Real>>,
    wheel: Res<crate::ui::wheel::Wheel>,
    track: Single<&RelativeCursorPosition, With<Track>>,
    mut thumb: Single<&mut Node, With<Thumb>>,
    trim: Res<crate::ui::Trim>,
    mut tabs: Query<(&Part, &RelativeCursorPosition, &mut ImageNode)>,
    mut lines: Query<(
        &mut Line,
        &RelativeCursorPosition,
        &mut Text,
        &mut TextColor,
    )>,
    (entry, mut captions): (
        Single<
            (&RelativeCursorPosition, &mut Text, &mut BackgroundColor),
            (With<Input>, Without<Line>),
        >,
        Query<(&Caption, &mut Text), (Without<Line>, Without<Input>)>,
    ),
) {
    chat.history.set_compact(session.state.compact_game);
    chat.history.sync(&session.state.journal);
    chat.history.discoveries(&session.state.collected, &db.game);
    let (cursor, mut input, mut bg) = entry.into_inner();
    let click = buttons.just_pressed(MouseButton::Left) && !menu.consumed;
    if click && cursor.cursor_over() && network.connected {
        chat.begin(false);
    }
    for (part, cursor, _) in &tabs {
        let over = cursor.cursor_over();
        if click && over {
            match part {
                Part::Gallery | Part::Music => (),
                Part::Gesture(kind) => {
                    if target.point().is_none()
                        && network.following.is_none()
                        && !session.work.iter().any(|job| {
                            job.owner == Some(session.actor) || job.gathering_for(session.actor)
                        })
                    {
                        network.emote(*kind, None, orbit.yaw);
                    }
                }
                Part::Filter(filter) => {
                    chat.history.show(*filter);
                }
            }
        }
    }
    for (part, cursor, mut art) in &mut tabs {
        let over = cursor.cursor_over();
        let active = match part {
            Part::Gallery | Part::Music => false,
            Part::Gesture(kind) => network
                .gestures
                .get(&session.actor)
                .is_some_and(|g| g.kind == *kind),
            Part::Filter(channel) => chat.history.filter == *channel,
        };
        trim.paint(&mut art, active, over);
    }
    if session.state.private_chat_off {
        chat.reply = None;
        if chat.draft.as_ref().is_some_and(|draft| draft.to.is_some()) {
            chat.draft = None;
        }
    } else if click && chat.draft.is_none() && network.connected {
        for (line, cursor, _, _) in &lines {
            if cursor.cursor_over()
                && line.private
                && let Some(peer) = &line.speaker
            {
                chat.message(peer.id, peer.name.clone());
                break;
            }
        }
    }
    let drafting = chat.draft.is_some();
    let invited = chat.invitation.is_some();
    let grouped = !chat.members.is_empty();
    let sharing_live = chat.live.contains_key(&session.actor);
    let h = &mut chat.history;
    let request = network.swap.as_ref().filter(|v| v.incoming);
    // A live action has its own row. Never infer an invitation from chat text
    // or insert clickable links into saved history and search results.
    let pin = request
        .filter(|_| h.search().is_none() && matches!(h.filter, Channel::All | Channel::Game));
    let max_offset = h.visible().count().saturating_sub(1);
    h.offset = h.offset.min(max_offset);
    if !menu.consumed {
        h.offset = h.offset.saturating_add_signed(wheel.chat).min(max_offset);
    }
    if buttons.pressed(MouseButton::Left)
        && !menu.consumed
        && track.cursor_over()
        && let Some(pos) = track.normalized
    {
        h.offset = ((0.5 - pos.y * 90. / 64.).clamp(0., 1.) * max_offset as f32).round() as usize;
    }
    let top = px(64. * (1. - h.offset as f32 / max_offset.max(1) as f32));
    if thumb.top != top {
        thumb.top = top;
    }
    for (channel, mut caption) in &mut captions {
        let (name, unread) = if channel.0 == Channel::Game {
            (
                if request.is_some() {
                    "Trade!"
                } else if h.compact {
                    "Brief"
                } else {
                    "Game"
                },
                0,
            )
        } else if channel.0 == Channel::Private {
            (
                if session.state.private_chat_off {
                    "Private off"
                } else if session.state.private_friends_only {
                    if h.private_unread > 0 {
                        "Friends"
                    } else {
                        "PM friends"
                    }
                } else {
                    "Private"
                },
                h.private_unread,
            )
        } else {
            if channel.0 == Channel::Group {
                if invited {
                    ("Invite!", 0)
                } else {
                    (if sharing_live { "Live" } else { "Group" }, h.group_unread)
                }
            } else {
                (
                    if h.overhead_only && h.unread > 0 {
                        "Above"
                    } else if h.overhead_only {
                        "Overhead"
                    } else {
                        "Nearby"
                    },
                    h.unread,
                )
            }
        };
        let value = if unread > 0 {
            format!("{name} ({})", unread.min(99))
        } else {
            name.into()
        };
        if caption.0 != value {
            caption.0 = value;
        }
    }
    let pinned = pin.filter(|_| h.offset == 0);
    let shown: [Option<_>; ROWS] = {
        let mut messages = h.rows().rev().skip(h.offset);
        std::array::from_fn(|i| {
            if i == 0 && pinned.is_some() {
                None
            } else {
                messages.next()
            }
        })
    };
    for (mut line, _, mut text, mut color) in &mut lines {
        let row = shown[ROWS - 1 - line.index];
        let link = row.and_then(|(_, link)| link);
        if line.link != link {
            line.link = link;
        }
        let current = row.map(|(msg, _)| msg);
        let request = pinned.filter(|_| line.index == ROWS - 1);
        let token = request.map(|v| v.token);
        if line.trade_token != token {
            line.trade_token = token;
        }
        let private = current.is_some_and(|(channel, ..)| *channel == Channel::Private);
        if line.private != private {
            line.private = private;
        }
        let peer = current.and_then(|(_, _, p)| p.as_ref());
        if line.speaker.as_ref() != peer {
            line.speaker = peer.cloned();
        }
        if let Some(v) = request {
            let prompt = format!("{} wants to trade.   [ Click to review ]", v.name);
            if text.0 != prompt {
                text.0 = prompt;
            }
            color.set_if_neq(TextColor(TEAL));
            continue;
        }
        let (channel, body) = match current {
            Some((c, s, _)) => (*c, s.as_str()),
            None if line.index == ROWS - 1 && h.search().is_some() => (
                Channel::Game,
                "No matching messages. Try another channel or press Esc.",
            ),
            None if line.index == ROWS - 1 && h.filter == Channel::Group && grouped => {
                (Channel::Group, "Press Enter to chat with your group.")
            }
            None if line.index == ROWS - 1 && h.filter == Channel::Group => (
                Channel::Group,
                "Right-click a nearby player to invite them.",
            ),
            None if line.index == ROWS - 1 && h.filter == Channel::Private => (
                Channel::Private,
                if session.state.private_chat_off {
                    "Private messages are off."
                } else if drafting {
                    "Press Enter to send or Escape to cancel."
                } else if session.state.private_friends_only {
                    "Only friends can message you or invite you to groups."
                } else {
                    "Right-click a nearby player and choose Message."
                },
            ),
            None if line.index == ROWS - 1 && h.filter == Channel::Nearby => (
                Channel::Nearby,
                if h.overhead_only {
                    "Nearby speech appears above players only."
                } else {
                    "No messages yet. Press Enter to talk to nearby players."
                },
            ),

            _ => (Channel::Game, ""),
        };
        if text.0 != body {
            text.0 = body.into();
        }
        color.set_if_neq(TextColor(if link.is_some() {
            TEAL
        } else {
            ink(channel, body)
        }));
    }
    bg.set_if_neq(BackgroundColor(if chat.history.search().is_some() {
        Color::srgba(0.93, 0.76, 0.32, 0.45)
    } else if chat.draft.is_some() || cursor.cursor_over() {
        Color::srgba(1., 0.96, 0.73, 0.43)
    } else {
        Color::NONE
    }));
    let name = network.character_name.as_str();
    let value = if network.reconnecting {
        "Reconnecting to the world…".into()
    } else if !network.connected {
        "Nearby chat is available when connected.".into()
    } else if let Some(query) = chat.history.search() {
        let count = chat.history.visible().count();
        let tail = query
            .chars()
            .skip(query.chars().count().saturating_sub(20))
            .collect::<String>();
        format!("Find ({count})   {tail}|     Enter to jump   /   Esc to close")
    } else if let Some(draft) = &chat.draft {
        let prefix = if draft.group.is_some() {
            "Group".into()
        } else if let Some(peer) = &draft.to {
            format!("To {}", peer.name)
        } else {
            "Nearby".into()
        };
        let wait = if time.elapsed_secs_f64() < chat.next_send {
            "Wait · "
        } else {
            ""
        };
        let room = 38usize
            .saturating_sub(prefix.chars().count() + wait.chars().count())
            .max(6);
        let tail = draft
            .text
            .chars()
            .skip(draft.text.chars().count().saturating_sub(room))
            .collect::<String>();
        format!("{wait}{prefix}  >  {tail}|")
    } else if chat.history.filter == Channel::Group {
        if session.state.private_chat_off {
            "Right-click Private to enable invitations".into()
        } else if chat.invitation.is_some() {
            "Right-click Invite! to accept or decline".into()
        } else if chat.members.is_empty() {
            "Right-click a player to start a group".into()
        } else {
            format!(
                "{} members   /   Enter to chat   /   Right-click Group for roster",
                chat.members.len()
            )
        }
    } else if chat.history.filter == Channel::Private {
        if session.state.private_chat_off {
            "Right-click Private to enable messages".into()
        } else if session.state.private_friends_only && chat.reply.is_none() {
            "Friends only   /   Right-click this tab to change privacy".into()
        } else if let Some(peer) = &chat.reply {
            format!(
                "Enter to reply to {}   /   Click a message to reply",
                peer.name
            )
        } else {
            "Choose Message on a nearby player".into()
        }
    } else if chat.history.filter == Channel::Nearby && chat.overhead_only() {
        "Enter to speak   /   Right-click Overhead to restore the log".into()
    } else if chat.reply.is_some() {
        format!("{name}   /   Enter for nearby   /   Shift+Enter to reply")
    } else {
        format!("{name}    /    Press Enter to talk nearby")
    };
    if input.0 != value {
        input.0 = value;
    }
}
