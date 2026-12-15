use crate::content::WorldDefinition;
use bevy_math::{IVec2, Rect, Vec2, Vec3, Vec3Swizzles};
use std::{cmp::Reverse, collections::BinaryHeap};

const LIMIT: i32 = 58;
const SIDE: usize = (2 * LIMIT + 1) as usize;
const SPEED: f32 = 4.2;

#[cfg_attr(feature = "client", derive(bevy::prelude::Resource))]
#[derive(Default)]
pub struct Route {
    goal: Option<Vec2>,
    // Reversed so reaching the next waypoint costs one pop.
    pub(crate) points: Vec<Vec2>,
}

pub fn walkable(world: &WorldDefinition, point: [f32; 2]) -> bool {
    let p = Vec2::from_array(point);
    p.is_finite() && clear(world, p, p)
}

fn clear(world: &WorldDefinition, a: Vec2, b: Vec2) -> bool {
    if b.abs().max_element() > LIMIT as f32 {
        return false;
    }
    for [x, z, w, h] in &world.blocked {
        let rect = Rect::new(*x, *z, *w, *h);
        if rect.contains(b) {
            return false;
        }
        if a.x != b.x {
            for edge in [*x, *w] {
                let t = (edge - a.x) / (b.x - a.x);
                if (0.0..=1.0).contains(&t) && (*z..=*h).contains(&a.lerp(b, t).y) {
                    return false;
                }
            }
        }
        if a.y != b.y {
            for edge in [*z, *h] {
                let t = (edge - a.y) / (b.y - a.y);
                if (0.0..=1.0).contains(&t) && (*x..=*w).contains(&a.lerp(b, t).x) {
                    return false;
                }
            }
        }
    }
    let segment = b - a;
    for o in &world.objects {
        if o.collision_radius <= 0.0 {
            continue;
        }
        let center = Vec3::from_array(o.position).xz();
        let t = ((center - a).dot(segment) / segment.length_squared().max(1e-8)).clamp(0., 1.);
        if center.distance_squared(a + t * segment) < (o.collision_radius + 0.42).powi(2) {
            return false;
        }
    }
    true
}

fn tile(i: usize) -> Vec2 {
    Vec2::new((i % SIDE) as f32, (i / SIDE) as f32) - Vec2::splat(LIMIT as f32)
}

impl Route {
    pub fn plan(&mut self, world: &WorldDefinition, start: Vec2, goal: Vec2) {
        self.goal = Some(goal);
        self.points.clear();
        let mut costs = vec![u32::MAX; SIDE * SIDE];
        let mut parent = vec![usize::MAX; SIDE * SIDE];
        let mut open = BinaryHeap::new();
        let heuristic = |p: Vec2| (p.distance(goal) * 10.) as u32;
        let origin = start.round().as_ivec2() + IVec2::splat(LIMIT);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let p = origin + IVec2::new(dx, dz);
                if p.min_element() < 0 || p.max_element() >= SIDE as i32 {
                    continue;
                }
                let i = p.x as usize + p.y as usize * SIDE;
                if clear(world, start, tile(i)) {
                    let cost = (tile(i).distance(start) * 10.) as u32;
                    costs[i] = cost;
                    open.push(Reverse((cost + heuristic(tile(i)), cost, i)));
                }
            }
        }
        // Stop at the closest accessible edge for clicks on solid objects.
        let tolerance = world
            .objects
            .iter()
            .filter(|o| o.collision_radius > 0.)
            .map(|o| o.collision_radius + 0.42 - Vec3::from_array(o.position).xz().distance(goal))
            .fold(0.0_f32, f32::max);
        let mut best = start.distance(goal);
        let mut end = usize::MAX;
        while let Some(Reverse((_, cost, i))) = open.pop() {
            if cost != costs[i] {
                continue;
            }
            let p = tile(i);
            let d = p.distance(goal);
            if d < best {
                best = d;
                end = i;
            }
            if d <= tolerance + 1.45 {
                let mut stop = goal;
                if tolerance > 0. {
                    stop = p + (goal - p).normalize_or_zero() * (d - tolerance - 0.015).max(0.);
                }
                if clear(world, p, stop) {
                    self.points.push(stop);
                    end = i;
                    break;
                }
            }
            for (dx, dz, price) in [
                (-1, 0, 10),
                (1, 0, 10),
                (0, -1, 10),
                (0, 1, 10),
                (-1, -1, 14),
                (1, -1, 14),
                (-1, 1, 14),
                (1, 1, 14),
            ] {
                let q = p + Vec2::new(dx as f32, dz as f32);
                if q.abs().max_element() > LIMIT as f32 {
                    continue;
                }
                let j = (i as i32 + dx + dz * SIDE as i32) as usize;
                let next = cost + price;
                if next >= costs[j] || !clear(world, p, q) {
                    continue;
                }
                costs[j] = next;
                parent[j] = i;
                open.push(Reverse((next + heuristic(q), next, j)));
            }
        }
        while end != usize::MAX {
            self.points.push(tile(end));
            end = parent[end];
        }
        if self.points.len() >= 2 && clear(world, start, self.points[self.points.len() - 2]) {
            self.points.pop();
        }
    }

    pub fn advance(
        &mut self,
        world: &WorldDefinition,
        position: Vec2,
        input: Vec2,
        goal: Option<Vec2>,
        dt: f32,
    ) -> Vec2 {
        let mut left = SPEED * dt;
        let mut p = position;
        if input != Vec2::ZERO || goal.is_none() {
            self.goal = None;
            self.points.clear();
            if input == Vec2::ZERO {
                return p;
            }
            while left > 0. {
                let step = input * left.min(0.15);
                for delta in [Vec2::X * step.x, Vec2::Y * step.y] {
                    if clear(world, p, p + delta) {
                        p += delta;
                    }
                }
                left -= 0.15;
            }
            return p;
        }
        if goal != self.goal {
            self.plan(world, p, goal.unwrap());
        }
        while let Some(&next) = self.points.last() {
            let d = p.distance(next);
            if d > left {
                return p + (next - p) * (left / d);
            }
            p = next;
            left -= d;
            self.points.pop();
        }
        p
    }

    pub fn finished(&self) -> bool {
        self.points.is_empty()
    }
}

/// Patrols follow authored segments, including a final leg back home.
/// Reject blocked routes rather than letting a resident walk across water.
#[cfg_attr(feature = "client", derive(bevy::prelude::Component))]
pub struct Patrol {
    pub position: Vec2,
    points: Vec<Vec2>,
    next: usize,
    speed: f32,
    pause: f32,
    waiting: f32,
}

impl Patrol {
    pub fn new(
        world: &WorldDefinition,
        object: &crate::content::WorldObjectDefinition,
    ) -> Result<Option<Self>, String> {
        let Some(path) = &object.patrol else {
            return Ok(None);
        };
        if !(0.1..=3.0).contains(&path.speed)
            || !(0.0..=300.).contains(&path.pause)
            || path.points.is_empty()
            || object.collision_radius != 0.
            || object.interaction.is_none()
        {
            return Err(format!("Invalid patrol settings for {}", object.id));
        }
        let position = Vec3::from_array(object.position).xz();
        if !walkable(world, position.to_array()) {
            return Err(format!("Invalid patrol start for {}", object.id));
        }
        let mut points: Vec<_> = path.points.iter().copied().map(Vec2::from_array).collect();
        points.push(position);
        let mut previous = position;
        for p in &points {
            if !p.is_finite() || previous.distance(*p) < 0.1 || !clear(world, previous, *p) {
                return Err(format!(
                    "Invalid patrol leg for {} from {previous} to {p}",
                    object.id
                ));
            }
            previous = *p;
        }
        Ok(Some(Self {
            position,
            points,
            next: 0,
            speed: path.speed,
            pause: path.pause,
            waiting: 0.,
        }))
    }

    pub fn hold(&mut self, seconds: f32) {
        self.waiting = self.waiting.max(seconds);
    }

    pub fn advance(&mut self, mut dt: f32) {
        while dt > 0. {
            let rest = dt.min(self.waiting);
            self.waiting -= rest;
            dt -= rest;
            let target = self.points[self.next];
            let distance = self.position.distance(target);
            if distance > dt * self.speed {
                self.position = self.position.move_towards(target, dt * self.speed);
                return;
            }
            dt -= distance / self.speed;
            self.position = target;
            self.next = (self.next + 1) % self.points.len();
            self.waiting = self.pause;
        }
    }
}

#[cfg(test)]
mod patrol_tests {
    use super::*;

    #[test]
    fn patrol_includes_return_leg_and_respects_a_conversation() {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let npc = world
            .objects
            .iter()
            .find(|o| o.id == "niran")
            .unwrap()
            .clone();
        let mut path = Patrol::new(&world, &npc).unwrap().unwrap();
        let start = path.position;
        path.advance(1.);
        let moving = path.position;
        assert!(moving.x > start.x);
        path.hold(2.);
        path.advance(2.);
        assert_eq!(path.position, moving);
        let leg = start.distance(path.points[0]) / path.speed;
        path.advance(2. * leg - 1. + path.pause + 0.1);
        assert_eq!(path.position, start);
        world.blocked.push([39., -1., 40., 1.]);
        assert!(Patrol::new(&world, &npc).is_err());
    }
}
