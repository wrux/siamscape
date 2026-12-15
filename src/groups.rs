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
    revision: u64,
    members: Vec<u64>,
    invitation: Option<Invitation>,
    last_invite: Option<Instant>,
    last_share: Option<Instant>,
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
        g.revision = revision;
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
        && !a.state.private_chat_off
        && !b.state.private_chat_off
        && b.group.members.is_empty()
        && g.members.len() < GROUP_LIMIT
        && g.members.first().is_none_or(|&m| m == leader)
        && (a.position[0] - b.position[0]).hypot(a.position[2] - b.position[2]) <= FOLLOW_RANGE
        && std::iter::once(&leader).chain(&g.members).all(|id| {
            let member = &players[id];
            !member.ignores(&b.account_id) && !b.ignores(&member.account_id)
        })
}

pub(crate) fn expire(players: &mut Players) {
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
        GroupAction::SharePlace {
            revision,
            object_id,
        } => {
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
            // Only named destinations from the shared map index can be sent.
            if !world
                .objects
                .iter()
                .any(|o| o.id == object_id && o.interaction.is_some())
            {
                update(players, id, "Unknown place. Place not shared.".into());
                return;
            }
            let packet = ServerMessage::GroupPlace {
                revision,
                player_id: id,
                object_id,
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
