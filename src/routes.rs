//! Offload click-to-walk searches without sharing the live player table with the worker.
use crate::{ServerPlayer, Vec2, Vec3, Vec3Swizzles, WorldDefinition, navigation::Route};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
    },
    thread,
};

struct Request {
    id: u64,
    start: Vec2,
    goal: Vec2,
}

pub struct Planner {
    jobs: SyncSender<Request>,
    results: Receiver<(Request, Route)>,
}

impl Planner {
    pub fn new(world: Arc<WorldDefinition>) -> std::io::Result<Self> {
        let (jobs, requests) = sync_channel::<Request>(32);
        let (done, results) = sync_channel(32);
        thread::Builder::new()
            .name("pathfinder".into())
            .spawn(move || {
                for request in requests {
                    let mut route = Route::default();
                    route.plan(&world, request.start, request.goal);
                    if done.send((request, route)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self { jobs, results })
    }

    pub fn collect(&self, players: &mut HashMap<u64, ServerPlayer>) {
        for (request, route) in self.results.try_iter() {
            let Some(player) = players.get_mut(&request.id) else {
                continue;
            };
            player.planning = false;
            // A player may have stopped, moved or chosen a different destination.
            if player.destination.map(|p| Vec3::from_array(p).xz()) == Some(request.goal)
                && Vec3::from_array(player.position).xz() == request.start
                && player.following.is_none()
                && player.input == [0.; 2]
            {
                player.route = route;
            }
        }
    }

    pub fn ready(
        &self,
        id: u64,
        player: &mut ServerPlayer,
        world: &WorldDefinition,
        start: Vec2,
    ) -> bool {
        let Some(goal) = player.destination.map(|p| Vec3::from_array(p).xz()) else {
            return true;
        };
        if player.route.ready_or_direct(world, start, goal) {
            return true;
        }
        // One outstanding search per player. Retry the latest click next tick if full.
        if !player.planning {
            match self.jobs.try_send(Request { id, start, goal }) {
                Ok(()) => player.planning = true,
                Err(TrySendError::Full(_)) => {}
                Err(TrySendError::Disconnected(_)) => panic!("pathfinder stopped"),
            }
        }
        false
    }
}
