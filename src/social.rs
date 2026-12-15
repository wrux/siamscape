//! Character-specific friends, ignores and session-scoped conversations.
use crate::{ServerMessage, ServerPlayer, accounts, protocol};
use bevy_math::{Vec3, Vec3Swizzles};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Clone)]
struct Speaker {
    id: u64,
    character: String,
    name: String,
}

impl Speaker {
    fn new(id: u64, player: &ServerPlayer) -> Self {
        Self {
            id,
            character: player.account_id.clone(),
            name: player.name.clone(),
        }
    }
}

// Only remember the identities referenced by recent messages, never the messages.
#[derive(Default)]
pub(crate) struct RecentSpeakers {
    nearby: VecDeque<Speaker>,
    private: VecDeque<Speaker>,
    group: VecDeque<Speaker>,
}

impl RecentSpeakers {
    fn remember(queue: &mut VecDeque<Speaker>, speaker: Speaker) {
        if queue.len() >= 32 {
            queue.pop_front();
        }
        queue.push_back(speaker);
    }
    fn find(&self, id: u64) -> Option<Speaker> {
        self.nearby
            .iter()
            .chain(&self.private)
            .chain(&self.group)
            .find(|speaker| speaker.id == id)
            .cloned()
    }
}

pub(crate) fn within_range(a: [f32; 3], b: [f32; 3]) -> bool {
    Vec3::from_array(a)
        .xz()
        .distance_squared(Vec3::from_array(b).xz())
        <= protocol::CHAT_RANGE.powi(2)
}

pub(crate) fn clean_text(value: &str, limit: usize) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn resolve_peer(players: &HashMap<u64, ServerPlayer>, id: u64, peer: u64) -> Option<Speaker> {
    let actor = &players[&id];
    let other = players.get(&peer).filter(|other| {
        id != peer
            && !other.account_id.is_empty()
            && (actor.contacts.contains(&peer)
                || actor.group.includes(peer)
                || Vec3::from_array(actor.position)
                    .xz()
                    .distance(Vec3::from_array(other.position).xz())
                    <= protocol::FOLLOW_RANGE)
    });
    other
        .map(|other| Speaker::new(peer, other))
        .or_else(|| players[&id].recent.find(peer))
        .filter(|p| !p.character.is_empty() && p.character != actor.account_id)
}

impl protocol::PlayerGameState {
    pub fn set_private_mode(&mut self, mode: protocol::PrivateMode) -> bool {
        let changed = self.private_mode() != mode;
        self.private_chat_off = mode == protocol::PrivateMode::Off;
        self.private_friends_only = mode == protocol::PrivateMode::Friends;
        changed
    }
}

// Apply the recipient's current policy before considering distance, group or prior contact.
pub(crate) fn accepts_private(recipient: &ServerPlayer, sender: &ServerPlayer) -> bool {
    !sender.state.private_chat_off
        && !sender.ignores(&recipient.account_id)
        && !recipient.ignores(&sender.account_id)
        && match recipient.state.private_mode() {
            protocol::PrivateMode::On => true,
            protocol::PrivateMode::Friends => recipient
                .state
                .friends
                .iter()
                .any(|entry| entry.character == sender.account_id),
            protocol::PrivateMode::Off => false,
        }
}

fn mutual(a: &ServerPlayer, b: &ServerPlayer) -> bool {
    a.state.friends.iter().any(|f| f.character == b.account_id)
        && b.state.friends.iter().any(|f| f.character == a.account_id)
}

// Send only the viewer's own slots and live session IDs, never account keys.
// Recompute on social changes and connection transitions, outside the tick loop.
pub(crate) fn refresh_presence(players: &mut HashMap<u64, ServerPlayer>) {
    let changes = {
        let live: HashMap<_, _> = players
            .iter()
            .filter(|(_, p)| !p.account_id.is_empty() && !p.state.private_chat_off)
            .map(|(&id, p)| (p.account_id.as_str(), (id, p)))
            .collect();
        players
            .iter()
            .filter_map(|(&id, p)| {
                let online: Vec<_> = p
                    .state
                    .friends
                    .iter()
                    .filter_map(|f| {
                        let &(peer, other) = live.get(f.character.as_str())?;
                        (!p.state.private_chat_off
                            && mutual(p, other)
                            && !p.ignores(&other.account_id)
                            && !other.ignores(&p.account_id))
                        .then_some((f.slot, peer))
                    })
                    .collect();
                (online != p.online_friends).then_some((id, online))
            })
            .collect::<Vec<_>>()
    };
    for (id, online) in changes {
        let p = players.get_mut(&id).unwrap();
        p.online_friends = online.clone();
        p.updates.push(ServerMessage::FriendPresence { online });
    }
}

pub(crate) fn add_friend(players: &mut HashMap<u64, ServerPlayer>, id: u64, peer: u64) -> bool {
    let target = resolve_peer(players, id, peer);
    let actor = players.get_mut(&id).unwrap();
    let Some(Speaker {
        character, name, ..
    }) = target
    else {
        actor.notice(None, "Choose a nearby player or a recent speaker.".into());
        return false;
    };
    if actor.ignores(&character) {
        actor.notice(
            None,
            "Remove that character from your ignore list first.".into(),
        );
        return false;
    }
    if actor.state.friends.iter().any(|f| f.character == character) {
        actor.notice(None, format!("{name} is already on your friends list."));
        return false;
    }
    let Some(slot) =
        (1..=protocol::FRIEND_LIMIT).find(|n| !actor.state.friends.iter().any(|f| f.slot == *n))
    else {
        actor.notice(
            None,
            "Friends list full. Right-click Private to manage it.".into(),
        );
        return false;
    };
    actor.notice(
        None,
        format!("Added {name}. Both players must add each other for online status."),
    );
    actor.state.friends.push(protocol::SocialEntry {
        slot,
        name,
        character,
    });
    true
}

pub(crate) fn ignore_player(
    players: &mut HashMap<u64, ServerPlayer>,
    id: u64,
    peer: u64,
    store: &Mutex<accounts::Store>,
) {
    let Some(Speaker {
        character, name, ..
    }) = resolve_peer(players, id, peer)
    else {
        players
            .get_mut(&id)
            .unwrap()
            .notice(None, "That player is no longer in reach.".into());
        return;
    };
    // A player can reconnect under a new session ID before the listener acts.
    let live = players
        .iter()
        .find_map(|(&id, p)| (p.account_id == character).then_some(id));
    let actor = players.get_mut(&id).unwrap();
    if let Some(entry) = actor
        .state
        .ignored
        .iter()
        .find(|entry| entry.character == character)
    {
        actor.notice(
            Some(peer),
            format!("{name} is already ignored (entry {}).", entry.slot),
        );
        return;
    }
    let Some(slot) = (1..=protocol::IGNORE_LIMIT)
        .find(|slot| !actor.state.ignored.iter().any(|entry| entry.slot == *slot))
    else {
        actor.notice(
            None,
            "Ignore list full. Right-click Private to remove an entry.".into(),
        );
        return;
    };
    actor.state.friends.retain(|f| f.character != character);
    actor.state.ignored.push(protocol::SocialEntry {
        slot,
        name: name.clone(),
        character,
    });
    if let Some(live) = live {
        actor.contacts.remove(&live);
        if actor
            .following
            .as_ref()
            .is_some_and(|trail| trail.leader == live)
        {
            actor.stop_following();
        }
        actor.speech.retain(|msg| match msg {
            ServerMessage::Speech { player_id, .. } | ServerMessage::Rally { player_id, .. } => {
                *player_id != live
            }
            _ => true,
        });
    }
    actor.persist(&mut store.lock().unwrap());
    actor.queue_state(id);
    actor.notice(
        Some(peer),
        format!("Ignoring {name} (entry {slot}). Right-click Private to undo."),
    );
    if live.is_some_and(|peer| actor.group.includes(peer)) {
        crate::groups::leave(players, id);
    }
    let Some(other) = live.and_then(|live| players.get_mut(&live)) else {
        return;
    };
    other.contacts.remove(&id);
    if other
        .following
        .as_ref()
        .is_some_and(|trail| trail.leader == id)
    {
        other.stop_following();
    }
}

pub(crate) fn forget_contacts(
    players: &mut HashMap<u64, ServerPlayer>,
    id: u64,
    contacts: HashSet<u64>,
) {
    for peer in contacts {
        if let Some(other) = players.get_mut(&peer) {
            other.contacts.remove(&id);
        }
    }
}

// Mutual friends and teammates may start conversations across cities. A connection ID is never reused
// during the lifetime of the world, even if the same character signs in again.
pub(crate) fn whisper(
    players: &mut HashMap<u64, ServerPlayer>,
    sender: u64,
    peer: u64,
    text: &str,
) {
    let Some(actor) = players.get_mut(&sender) else {
        return;
    };
    let Some(text) = accept_speech(text, &mut actor.last_speech, Instant::now()) else {
        return;
    };
    let actor = &players[&sender];
    let recipient = players.get(&peer).filter(|other| {
        peer != sender
            && !other.account_id.is_empty()
            && accepts_private(other, actor)
            && (mutual(actor, other)
                || actor.group.includes(peer)
                || actor.contacts.contains(&peer) && other.contacts.contains(&sender)
                || Vec3::from_array(actor.position)
                    .xz()
                    .distance(Vec3::from_array(other.position).xz())
                    <= protocol::FOLLOW_RANGE)
    });
    let Some(other) = recipient else {
        players
            .get_mut(&sender)
            .unwrap()
            .updates
            .push(ServerMessage::WhisperUnavailable { peer_id: peer });
        return;
    };
    let participants = [
        (sender, Speaker::new(peer, other)),
        (peer, Speaker::new(sender, actor)),
    ];
    for (id, speaker) in participants {
        let player = players.get_mut(&id).unwrap();
        player.contacts.insert(speaker.id);
        RecentSpeakers::remember(&mut player.recent.private, speaker.clone());
        player.updates.push(ServerMessage::Whisper {
            peer_id: speaker.id,
            peer_name: speaker.name,
            outgoing: id == sender,
            text: text.clone(),
        });
    }
}

pub(crate) fn group_line(
    players: &mut HashMap<u64, ServerPlayer>,
    sender: u64,
    members: Vec<u64>,
    text: String,
) {
    let speaker = Speaker::new(sender, &players[&sender]);
    for member in members {
        let recipient = players.get_mut(&member).unwrap();
        if member != sender {
            RecentSpeakers::remember(&mut recipient.recent.group, speaker.clone());
        }
        recipient.updates.push(ServerMessage::GroupChat {
            player_id: sender,
            player_name: speaker.name.clone(),
            text: text.clone(),
        });
    }
}

pub(crate) fn broadcast_nearby(
    players: &mut HashMap<u64, ServerPlayer>,
    sender: u64,
    origin: [f32; 3],
    message: ServerMessage,
) {
    let speaker = Speaker::new(sender, &players[&sender]);
    for listener in players.values_mut() {
        if !listener.account_id.is_empty()
            && within_range(origin, listener.position)
            && !listener.ignores(&speaker.character)
        {
            if listener.account_id != speaker.character
                && matches!(message, ServerMessage::Speech { .. })
            {
                RecentSpeakers::remember(&mut listener.recent.nearby, speaker.clone());
            }
            if listener.speech.len() >= 16 {
                listener.speech.pop_front();
            }
            listener.speech.push_back(message.clone());
        }
    }
}

pub(crate) fn accept_speech(
    text: &str,
    last: &mut Option<Instant>,
    now: Instant,
) -> Option<String> {
    if last.is_some_and(|previous| {
        now.duration_since(previous) < Duration::from_millis(protocol::CHAT_DELAY_MS)
    }) {
        return None;
    }
    let line = clean_text(text, protocol::CHAT_LIMIT);
    if line.is_empty() {
        return None;
    }
    *last = Some(now);
    Some(line)
}

#[cfg(test)]
mod chat_tests {
    use super::*;
    #[test]
    fn local_speech_is_bounded_and_rate_limited() {
        let now = Instant::now();
        let mut last = None;
        assert!(accept_speech("  \n\t", &mut last, now).is_none());
        assert_eq!(
            accept_speech("  nice\n   day!\u{202e}", &mut last, now).unwrap(),
            "nice day!"
        );
        assert!(accept_speech("again", &mut last, now).is_none());
        assert_eq!(
            accept_speech(&"ก".repeat(90), &mut last, now + Duration::from_secs(1))
                .unwrap()
                .chars()
                .count(),
            protocol::CHAT_LIMIT
        );
        assert!(within_range([0.; 3], [protocol::CHAT_RANGE, 0., 0.]));
        assert!(!within_range([0.; 3], [protocol::CHAT_RANGE, 0., 1.]));
    }

    #[test]
    fn recent_speakers_are_bounded_per_channel() {
        let mut recent = RecentSpeakers::default();
        let peer = |id| Speaker {
            id,
            character: id.to_string(),
            name: "Mali".into(),
        };
        RecentSpeakers::remember(&mut recent.private, peer(2));
        for id in 3..=40 {
            RecentSpeakers::remember(&mut recent.nearby, peer(id));
        }
        assert_eq!(recent.nearby.len(), 32);
        assert_eq!(recent.find(2).unwrap().character, "2");
        assert_eq!(recent.find(40).unwrap().character, "40");
        assert!(recent.find(3).is_none());
    }
}
