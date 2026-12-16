//! Build one full snapshot per occupied viewing cell each tick. Clients can drop
//! absent actors immediately, even after a reconnect or a long-distance spawn.
use crate::{
    SharedState, delivery, navigation,
    protocol::{Fighter, Hit, PlayerSnapshot, ServerMessage, Work},
};
use bevy_math::{IVec2, Vec2, Vec3, Vec3Swizzles};
use std::{collections::HashMap, io, sync::Arc};

// The client draws avatars inside 90 units. Give movement a small lead and
// include the entire cell so two players can share a packet at opposite edges.
const RANGE: f32 = 96.;
const CELL: f32 = 16.;

pub fn cell(position: [f32; 3]) -> IVec2 {
    (Vec3::from_array(position).xz() / CELL).floor().as_ivec2()
}

enum Update<'a> {
    Player(PlayerSnapshot),
    Patrol(&'a str),
    Activity(&'a Work),
    Hit(&'a Hit),
}

#[derive(Default)]
struct Grid<'a>(HashMap<IVec2, Vec<(Vec2, Update<'a>)>>);

impl<'a> Grid<'a> {
    fn insert(&mut self, point: Vec2, update: Update<'a>) {
        self.0
            .entry(navigation::chunk(point))
            .or_default()
            .push((point, update));
    }

    fn snapshot(&self, tick: u64, viewer: IVec2) -> ServerMessage {
        let min = viewer.as_vec2() * CELL;
        let max = min + Vec2::splat(CELL);
        let first = navigation::chunk(min - Vec2::splat(RANGE));
        let last = navigation::chunk(max + Vec2::splat(RANGE));
        let mut players = Vec::new();
        let mut npcs = HashMap::new();
        let mut work = Vec::new();
        let mut hits = Vec::new();
        for z in first.y..=last.y {
            for x in first.x..=last.x {
                let Some(entries) = self.0.get(&IVec2::new(x, z)) else {
                    continue;
                };
                for (point, update) in entries {
                    if point.distance_squared(point.clamp(min, max)) > RANGE * RANGE {
                        continue;
                    }
                    match update {
                        Update::Player(p) => players.push(p.clone()),
                        Update::Patrol(id) => {
                            npcs.insert((*id).to_owned(), point.to_array());
                        }
                        Update::Activity(job) => work.push((*job).clone()),
                        Update::Hit(hit) => hits.push((*hit).clone()),
                    }
                }
            }
        }
        ServerMessage::Snapshot {
            tick,
            players,
            npcs,
            work,
            hits,
        }
    }
}

pub fn packets(
    state: &SharedState,
    tick: u64,
    locations: &HashMap<&str, Vec2>,
) -> io::Result<HashMap<IVec2, Arc<Vec<u8>>>> {
    let mut grid = Grid::default();
    let mut viewers = std::collections::HashSet::new();
    for (&id, player) in &state.players {
        if player.account_id.is_empty() {
            continue;
        }
        viewers.insert(cell(player.position));
        grid.insert(
            Vec3::from_array(player.position).xz(),
            Update::Player(PlayerSnapshot {
                can_trade: player.ground.sharing,
                talking_to: player.conversation.as_ref().map(|(id, _)| id.clone()),
                facing: player.state.facing,
                gesture: player.gesture,
                run: player.run,
                id,
                position: player.position,
                name: player.name.clone(),
                outfit: player.state.outfit.clone(),
                worn: player.state.worn.clone(),
            }),
        );
    }
    if viewers.is_empty() {
        return Ok(HashMap::new());
    }
    for (id, patrol) in &state.patrols {
        grid.insert(patrol.position, Update::Patrol(id));
    }
    for hit in &state.hits {
        let position = match &hit.target {
            Fighter::Player(id) => state
                .players
                .get(id)
                .map(|p| Vec3::from_array(p.position).xz()),
            Fighter::Trainer(id) => state
                .patrols
                .get(id)
                .map(|p| p.position)
                .or_else(|| locations.get(id.as_str()).copied()),
        };
        if let Some(point) = position {
            grid.insert(point, Update::Hit(hit));
        }
    }
    for job in &state.work {
        if let Some(actor) = job.owner.filter(|&id| job.casting_for(id)) {
            if let Some(player) = state.players.get(&actor) {
                grid.insert(
                    Vec3::from_array(player.position).xz(),
                    Update::Activity(job),
                );
            }
            continue;
        }
        // A depleted resource remains at its location even after its owner leaves.
        if let Some(point) = state
            .patrols
            .get(&job.object_id)
            .map(|p| p.position)
            .or_else(|| locations.get(job.object_id.as_str()).copied())
        {
            grid.insert(point, Update::Activity(job));
        }
    }
    viewers
        .into_iter()
        .map(|viewer| Ok((viewer, delivery::snapshot(&grid.snapshot(tick, viewer))?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_crosses_negative_chunk_seams_and_culls_distant_activity() {
        let mut grid = Grid::default();
        let viewer = cell([-64.01, 10., -0.01]);
        assert_eq!(viewer, IVec2::new(-5, -1));
        let job = Work {
            work_ms: None,
            gathering: None,
            object_id: "trap".into(),
            interaction_id: "collect".into(),
            owner: None,
            remaining: 1.,
            bout: None,
        };
        let near = Vec2::new(25., -0.01);
        grid.insert(near, Update::Patrol("ferryman"));
        grid.insert(near, Update::Activity(&job));
        let hit = Hit {
            target: Fighter::Player(9),
            amount: 3,
            remaining: 0.35,
        };
        grid.insert(near, Update::Hit(&hit));
        grid.insert(Vec2::new(-176., -16.), Update::Patrol("edge"));
        grid.insert(Vec2::new(32., 80.), Update::Patrol("outside"));
        let ServerMessage::Snapshot {
            npcs, work, hits, ..
        } = grid.snapshot(1, viewer)
        else {
            unreachable!()
        };
        assert_eq!(npcs.len(), 2);
        assert!(npcs.contains_key("edge") && npcs.contains_key("ferryman"));
        assert_eq!(work.len(), 1);
        assert_eq!(hits[0].target, Fighter::Player(9));
        let ServerMessage::Snapshot {
            npcs, work, hits, ..
        } = grid.snapshot(2, cell([-512., 0., -640.]))
        else {
            unreachable!()
        };
        assert!(npcs.is_empty() && work.is_empty() && hits.is_empty());
    }
}
