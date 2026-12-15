//! A follower walks to the leader's starting point, then retraces their steps.
//! The history is per follower, bounded, and never persisted across logins.
use crate::{
    content::WorldDefinition,
    navigation::{self, Route},
};
use bevy_math::Vec2;
use std::collections::VecDeque;

use crate::protocol::FOLLOW_RANGE;
const SPACE: f32 = 1.55;
const MAX_TRAIL: f32 = 64.;

pub struct Trail {
    pub leader: u64,
    pub arrival: u64,
    last: Vec2,
    points: VecDeque<Vec2>,
    length: f32,
}

impl Trail {
    pub fn start(
        leader: u64,
        arrival: u64,
        from: Vec2,
        to: Vec2,
        world: &WorldDefinition,
    ) -> Option<Self> {
        if from.distance(to) > FOLLOW_RANGE {
            return None;
        }
        let mut trail = Self {
            leader,
            arrival,
            last: from,
            points: VecDeque::new(),
            length: 0.,
        };
        trail.extend(world, to).then_some(trail)
    }

    fn push(&mut self, point: Vec2) {
        if point != self.last {
            self.length += self.last.distance(point);
            self.points.push_back(point);
            self.last = point;
        }
    }

    fn extend(&mut self, world: &WorldDefinition, to: Vec2) -> bool {
        if self.last == to {
            return true;
        }
        if navigation::clear(world, self.last, to) {
            self.push(to);
        } else {
            // The initial approach or a corner crossed within one server tick.
            let mut route = Route::default();
            route.plan(world, self.last, to);
            for point in route.points.into_iter().rev() {
                self.push(point);
            }
            if self.last.distance(to) > 0.001 {
                return false;
            }
        }
        self.length <= MAX_TRAIL && self.points.len() <= 512
    }

    pub fn advance(
        &mut self,
        world: &WorldDefinition,
        mut here: Vec2,
        to: Vec2,
        dt: f32,
    ) -> Option<Vec2> {
        if !self.extend(world, to) {
            return None;
        }
        let mut budget = (self.length - SPACE).min(navigation::SPEED * dt);
        while budget > 0. {
            let Some(&next) = self.points.front() else {
                break;
            };
            let distance = next.distance(here);
            let step = distance.min(budget);
            self.length -= step;
            budget -= step;
            if distance > step {
                here += (next - here) * (step / distance);
                break;
            }
            self.points.pop_front();
            here = next;
        }
        Some(here)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_around_the_moat_at_walking_speed() {
        let world: WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let mut pos = Vec2::new(-249., -467.);
        let leader = Vec2::new(-256., -485.);
        let mut trail = Trail::start(7, 0, pos, leader, &world).unwrap();
        let mut bridge = false;
        for _ in 0..150 {
            let next = trail.advance(&world, pos, leader, 0.05).unwrap();
            assert!(navigation::clear(&world, pos, next));
            assert!(pos.distance(next) <= navigation::SPEED * 0.05 + 0.0001);
            if (-479. ..=-471.).contains(&next.y) {
                assert!((next.x + 256.).abs() < 2.52);
                bridge = true;
            }
            pos = next;
        }
        assert!(bridge);
        assert!((pos.distance(leader) - SPACE).abs() < 0.02);
        assert!(Trail::start(7, 0, pos, Vec2::ZERO, &world).is_none());
    }
}
