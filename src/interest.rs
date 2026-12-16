//! Build one full snapshot per distinct view each tick. Clients can drop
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
struct Grid<'a> {
    chunks: HashMap<IVec2, Vec<usize>>,
    entries: Vec<(Vec2, Update<'a>)>,
}

impl<'a> Grid<'a> {
    fn insert(&mut self, point: Vec2, update: Update<'a>) {
        self.chunks
            .entry(navigation::chunk(point))
            .or_default()
            .push(self.entries.len());
        self.entries.push((point, update));
    }

    fn visible(&self, viewer: IVec2, indices: &mut Vec<usize>) {
        indices.clear();
        let min = viewer.as_vec2() * CELL;
        let max = min + Vec2::splat(CELL);
        let first = navigation::chunk(min - Vec2::splat(RANGE));
        let last = navigation::chunk(max + Vec2::splat(RANGE));
        for z in first.y..=last.y {
            for x in first.x..=last.x {
                let Some(entries) = self.chunks.get(&IVec2::new(x, z)) else {
                    continue;
                };
                for &index in entries {
                    let point = self.entries[index].0;
                    if point.distance_squared(point.clamp(min, max)) <= RANGE * RANGE {
                        indices.push(index);
                    }
                }
            }
        }
    }

    fn encode(
        &self,
        tick: u64,
        viewers: std::collections::HashSet<IVec2>,
    ) -> io::Result<HashMap<IVec2, Arc<Vec<u8>>>> {
        let mut packets = HashMap::with_capacity(viewers.len());
        let mut indices = Vec::new();
        // Ordered chunk traversal gives identical views identical index sequences.
        // Entries and their indices live for one tick only.
        let mut shared = HashMap::<Vec<usize>, Arc<Vec<u8>>>::new();
        let multiple = viewers.len() > 1;
        for viewer in viewers {
            self.visible(viewer, &mut indices);
            if let Some(bytes) = shared.get(&indices) {
                packets.insert(viewer, Arc::clone(bytes));
                continue;
            }
            let bytes = delivery::snapshot(&self.snapshot(tick, &indices))?;
            if multiple {
                shared.insert(std::mem::take(&mut indices), Arc::clone(&bytes));
            }
            packets.insert(viewer, bytes);
        }
        Ok(packets)
    }

    fn snapshot(&self, tick: u64, indices: &[usize]) -> ServerMessage {
        let mut players = Vec::new();
        let mut npcs = HashMap::new();
        let mut work = Vec::new();
        let mut hits = Vec::new();
        for &index in indices {
            let (point, update) = &self.entries[index];
            match update {
                Update::Player(p) => players.push(p.clone()),
                Update::Patrol(id) => {
                    npcs.insert((*id).to_owned(), point.to_array());
                }
                Update::Activity(job) => work.push((*job).clone()),
                Update::Hit(hit) => hits.push((*hit).clone()),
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
    grid.encode(tick, viewers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crowded_cells_share_exact_views_only_within_the_tick() {
        let mut grid = Grid::default();
        let mut viewers = std::collections::HashSet::new();
        for id in 0..256 {
            let point = Vec2::new((id % 4) as f32, ((id / 4) % 4) as f32) * CELL + Vec2::splat(8.);
            let position = [point.x, 0., point.y];
            viewers.insert(cell(position));
            grid.insert(
                point,
                Update::Player(PlayerSnapshot {
                    id,
                    position,
                    name: format!("Visitor{id}"),
                    can_trade: false,
                    talking_to: None,
                    facing: 0,
                    worn: vec![],
                    gesture: None,
                    run: Default::default(),
                    outfit: None,
                }),
            );
        }
        let packets = grid.encode(1, viewers.clone()).unwrap();
        assert_eq!(packets.len(), 16);
        let first = &packets[&IVec2::ZERO];
        assert!(packets.values().all(|bytes| Arc::ptr_eq(bytes, first)));
        let ServerMessage::Snapshot { players, .. } = serde_json::from_slice(first).unwrap() else {
            unreachable!()
        };
        assert_eq!(players.len(), 256);

        // Equal counts with different identities at opposite range boundaries.
        grid.insert(Vec2::new(-96., 8.), Update::Patrol("west"));
        grid.insert(Vec2::new(160., 8.), Update::Patrol("east"));
        let next = grid.encode(2, viewers).unwrap();
        for (x, expected) in [(0, "west"), (3, "east")] {
            let bytes = &next[&IVec2::new(x, 0)];
            let ServerMessage::Snapshot { tick, npcs, .. } = serde_json::from_slice(bytes).unwrap()
            else {
                unreachable!()
            };
            assert_eq!(tick, 2);
            assert_eq!(npcs.len(), 1);
            assert!(npcs.contains_key(expected));
        }
    }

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
        let mut indices = Vec::new();
        grid.visible(viewer, &mut indices);
        let ServerMessage::Snapshot {
            npcs, work, hits, ..
        } = grid.snapshot(1, &indices)
        else {
            unreachable!()
        };
        assert_eq!(npcs.len(), 2);
        assert!(npcs.contains_key("edge") && npcs.contains_key("ferryman"));
        assert_eq!(work.len(), 1);
        assert_eq!(hits[0].target, Fighter::Player(9));
        grid.visible(cell([-512., 0., -640.]), &mut indices);
        let ServerMessage::Snapshot {
            npcs, work, hits, ..
        } = grid.snapshot(2, &indices)
        else {
            unreachable!()
        };
        assert!(npcs.is_empty() && work.is_empty() && hits.is_empty());
    }
}
