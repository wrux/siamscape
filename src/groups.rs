//! Session-only parties. The first member leads. Every membership change
//! replaces the audience token, including a disband followed by a reunion.
use crate::{
    ServerMessage, ServerPlayer,
    protocol::{FOLLOW_RANGE, GROUP_LIMIT, GroupAction},
    social::accept_speech,
};
use std::{
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

type Players = HashMap<u64, ServerPlayer>;

fn token() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

struct Invitation {
    token: u64,
    leader: u64,
    revision: u64,
    sent: Instant,
}

#[derive(Default)]
pub(crate) struct Group {
    joined: u64,
    revision: u64,
    members: Vec<u64>,
    invitation: Option<Invitation>,
    last_invite: Option<Instant>,
    last_share: Option<Instant>,
    live: Option<Beacon>,
    last_start: Option<Instant>,
}

impl Group {
    pub(crate) fn includes(&self, id: u64) -> bool {
        self.members.contains(&id)
    }
}

fn update(players: &mut Players, id: u64, text: String) {
    let g = &players[&id].group;
    let packet = ServerMessage::GroupState {
        revision: g.revision,
        members: g
            .members
            .iter()
            .map(|&m| (m, players[&m].name.clone()))
            .collect(),
        invitation: g
            .invitation
            .as_ref()
            .and_then(|i| players.get(&i.leader).map(|p| (i.token, p.name.clone()))),
        text,
    };
    players.get_mut(&id).unwrap().updates.push(packet);
}

fn roster(players: &mut Players, members: Vec<u64>, text: String) {
    let revision = token();
    for &id in &members {
        let g = &mut players.get_mut(&id).unwrap().group;
        g.invitation = None;
        if g.members.is_empty() {
            g.joined = token();
        }
        g.revision = revision;
        g.live = None;
        g.members = if members.len() > 1 {
            members.clone()
        } else {
            vec![]
        };
        update(players, id, text.clone());
    }
}

pub(crate) fn leave(players: &mut Players, id: u64) {
    let Some(player) = players.get(&id) else {
        return;
    };
    let mut rest = player.group.members.clone();
    if rest.is_empty() && player.group.invitation.is_none() {
        return;
    }
    let text = format!("{} left the group.", player.name);
    rest.retain(|&m| m != id);
    roster(players, vec![id], "You left group chat.".into());
    roster(players, rest, text);
}

fn eligible(players: &Players, leader: u64, guest: u64) -> bool {
    let (Some(a), Some(b)) = (players.get(&leader), players.get(&guest)) else {
        return false;
    };
    let g = &a.group;
    leader != guest
        && !a.account_id.is_empty()
        && !b.account_id.is_empty()
        && crate::social::accepts_private(b, a)
        && b.group.members.is_empty()
        && g.members.len() < GROUP_LIMIT
        && g.members.first().is_none_or(|&m| m == leader)
        && (a.position[0] - b.position[0]).hypot(a.position[2] - b.position[2]) <= FOLLOW_RANGE
        && std::iter::once(&leader).chain(&g.members).all(|id| {
            let member = &players[id];
            !member.ignores(&b.account_id) && !b.ignores(&member.account_id)
        })
}

struct Beacon {
    started: Instant,
    sent: Instant,
    point: [f32; 2],
}

impl Beacon {
    // Outer None suppresses unchanged samples. Inner None retires the marker.
    fn sample(&mut self, now: Instant, point: [f32; 2]) -> Option<Option<[f32; 2]>> {
        if now.duration_since(self.started) >= Duration::from_secs(300) {
            return Some(None);
        }
        if self.point == point || now.duration_since(self.sent) < Duration::from_millis(500) {
            return None;
        }
        self.sent = now;
        self.point = point;
        Some(Some(point))
    }
}

fn broadcast_live(players: &mut Players, id: u64, position: Option<[f32; 2]>) {
    let group = &players[&id].group;
    let packet = ServerMessage::GroupLive {
        revision: group.revision,
        player_id: id,
        position,
    };
    for peer in group.members.clone() {
        players.get_mut(&peer).unwrap().updates.push(packet.clone());
    }
}

pub(crate) fn expire(players: &mut Players) {
    let now = Instant::now();
    let mut changes = Vec::new();
    for (&id, p) in players.iter_mut() {
        let Some(beacon) = &mut p.group.live else {
            continue;
        };
        let [x, _, z] = p.position;
        if let Some(point) = beacon.sample(now, [x, z]) {
            if point.is_none() {
                p.group.live = None;
            }
            changes.push((id, point));
        }
    }
    for (id, point) in changes {
        broadcast_live(players, id, point);
    }
    let expired: Vec<_> = players
        .iter()
        .filter_map(|(&id, p)| {
            let i = p.group.invitation.as_ref()?;
            (i.sent.elapsed() >= Duration::from_secs(30)
                || players
                    .get(&i.leader)
                    .is_none_or(|a| a.group.revision != i.revision)
                || !eligible(players, i.leader, id))
            .then_some(id)
        })
        .collect();
    for id in expired {
        players.get_mut(&id).unwrap().group.invitation = None;
        update(players, id, "Group invitation expired.".into());
    }
}

pub(crate) fn handle(
    players: &mut Players,
    id: u64,
    action: GroupAction,
    world: &crate::content::WorldDefinition,
) {
    let actor = players.get_mut(&id).unwrap();
    match action {
        GroupAction::Invite { player_id: guest } => {
            if actor
                .group
                .last_invite
                .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
            {
                return;
            }
            actor.group.last_invite = Some(Instant::now());
            let revision = actor.group.revision;
            let name = actor.name.clone();
            if players.values().any(|p| {
                p.group.invitation.as_ref().is_some_and(|i| {
                    i.leader == id
                        && i.revision == revision
                        && i.sent.elapsed() < Duration::from_secs(30)
                })
            }) {
                update(players, id, "Another group invitation is pending.".into());
                return;
            }
            if !eligible(players, id, guest) || players[&guest].group.invitation.is_some() {
                update(
                    players,
                    id,
                    "That player is unavailable for group chat.".into(),
                );
                return;
            }
            let target = players.get_mut(&guest).unwrap();
            let confirmation = format!("Invited {} to group chat.", target.name);
            target.group.invitation = Some(Invitation {
                token: token(),
                leader: id,
                revision,
                sent: Instant::now(),
            });
            update(
                players,
                guest,
                format!("{name} invited you. Right-click Group to respond."),
            );
            update(players, id, confirmation);
        }
        GroupAction::Respond { token, accept } => {
            if !actor
                .group
                .invitation
                .as_ref()
                .is_some_and(|i| i.token == token)
            {
                return;
            }
            let i = actor.group.invitation.take().unwrap();
            if !accept {
                update(players, id, "Group invitation declined.".into());
                return;
            }
            if i.sent.elapsed() >= Duration::from_secs(30)
                || !eligible(players, i.leader, id)
                || players[&i.leader].group.revision != i.revision
            {
                update(players, id, "Group invitation expired.".into());
                return;
            }
            let mut members = players[&i.leader].group.members.clone();
            if members.is_empty() {
                members.push(i.leader);
            }
            members.push(id);
            roster(
                players,
                members,
                format!("{} joined the group.", players[&id].name),
            );
        }
        GroupAction::Leave { revision } => {
            if revision == actor.group.revision {
                leave(players, id);
            }
        }
        GroupAction::Transfer {
            revision,
            player_id,
        }
        | GroupAction::Remove {
            revision,
            player_id,
        } => {
            let group = &actor.group;
            if group.revision != revision
                || group.members.first() != Some(&id)
                || player_id == id
                || !group.includes(player_id)
            {
                update(
                    players,
                    id,
                    "Group unchanged. Check the roster and your role.".into(),
                );
                return;
            }
            let mut members = group.members.clone();
            members.retain(|&m| m != player_id);
            let name = &players[&player_id].name;
            if matches!(action, GroupAction::Transfer { .. }) {
                // Preserve automatic succession by seniority across repeated handoffs.
                members.sort_by_key(|m| players[m].group.joined);
                members.insert(0, player_id);
                roster(players, members, format!("{name} now leads the group."));
            } else {
                let text = if members.len() == 1 {
                    format!("{name} removed. Group closed.")
                } else {
                    format!("{name} was removed from the group.")
                };
                roster(
                    players,
                    vec![player_id],
                    "You were removed from the group.".into(),
                );
                roster(players, members, text);
            }
        }
        GroupAction::LiveMap { revision, enabled } => {
            let g = &mut actor.group;
            if revision != g.revision || g.members.is_empty() || g.live.is_some() == enabled {
                return;
            }
            if enabled {
                let now = Instant::now();
                if g.last_start
                    .is_some_and(|t| now.duration_since(t) < Duration::from_secs(3))
                {
                    update(players, id, "Wait a moment before sharing again.".into());
                    return;
                }
                let [x, _, z] = actor.position;
                let point = [x, z];
                g.last_start = Some(now);
                g.live = Some(Beacon {
                    started: now,
                    sent: now,
                    point,
                });
                broadcast_live(players, id, Some(point));
            } else {
                // A stop never waits behind a rate limit.
                g.live = None;
                broadcast_live(players, id, None);
            }
        }
        GroupAction::SharePlace { revision, .. } | GroupAction::ShareSpot { revision } => {
            if actor
                .group
                .last_share
                .is_some_and(|t| t.elapsed() < Duration::from_secs(3))
            {
                return;
            }
            actor.group.last_share = Some(Instant::now());
            if revision != actor.group.revision || actor.group.members.is_empty() {
                update(players, id, "Group changed. Place not shared.".into());
                return;
            }
            let packet = if let GroupAction::SharePlace { object_id, .. } = action {
                if !world
                    .objects
                    .iter()
                    .any(|o| o.id == object_id && o.interaction.is_some())
                {
                    update(players, id, "Unknown place. Place not shared.".into());
                    return;
                }
                ServerMessage::GroupPlace {
                    revision,
                    player_id: id,
                    object_id,
                }
            } else {
                // Capture one authoritative position. Never accept a client-supplied point.
                let [x, _, z] = actor.position;
                ServerMessage::GroupSpot {
                    revision,
                    player_id: id,
                    position: [x, z],
                }
            };
            for peer in actor.group.members.clone() {
                players.get_mut(&peer).unwrap().updates.push(packet.clone());
            }
        }
        GroupAction::Send { revision, text } => {
            let Some(text) = accept_speech(&text, &mut actor.last_speech, Instant::now()) else {
                return;
            };
            if actor.group.revision != revision || actor.group.members.is_empty() {
                update(players, id, "Group changed. Message not sent.".into());
                return;
            }
            let members = actor.group.members.clone();
            crate::social::group_line(players, id, members, text);
        }
    }
}

#[test]
fn live_map_coalesces_movement_and_expires_even_at_rest() {
    let start = Instant::now();
    let mut beacon = Beacon {
        started: start,
        sent: start,
        point: [1., 2.],
    };
    let at = |ms| start + Duration::from_millis(ms);
    assert_eq!(beacon.sample(at(499), [3., 4.]), None);
    assert_eq!(beacon.sample(at(500), [5., 6.]), Some(Some([5., 6.])));
    assert_eq!(beacon.sample(at(299999), [5., 6.]), None);
    assert_eq!(beacon.sample(at(300000), [5., 6.]), Some(None));
}
