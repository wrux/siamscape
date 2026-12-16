//! Render stationary stacks as a small group. Never move a server position.
use crate::{content::WorldDefinition, navigation::clear, protocol::TICK_MS};
use bevy_math::{Vec2, Vec3, Vec3Swizzles};
use std::collections::HashMap;

const CLEARANCE: f32 = 1.12;
const RING_RADIUS: f32 = 1.25;
const STEP: f32 = 4.2 * TICK_MS as f32 / 1000.;

struct Stand {
    origin: Vec3,
    since: u64,
    seen: u64,
    settled: bool,
    goal: Vec3,
    shown: Vec3,
}

#[derive(Default)]
pub(crate) struct Crowd {
    local: Option<(Vec3, u64)>,
    stands: HashMap<u64, Stand>,
    order: Vec<u64>,
    reserved: Option<Vec2>,
    occupied: Vec<(Vec2, usize)>,
}

impl Crowd {
    // Run at snapshot rate, in stable ID order regardless of packet/ ECS order.
    pub fn update(
        &mut self,
        world: &WorldDefinition,
        tick: u64,
        here: Vec3,
        visitors: impl Iterator<Item = (u64, Vec3)>,
    ) {
        let (last, since) = self.local.get_or_insert((here, tick));
        if *last != here {
            *last = here;
            *since = tick;
        }
        let still = |since| tick.saturating_sub(since) >= 200_u64.div_ceil(u64::from(TICK_MS));
        let reserved = still(*since).then_some(here.xz());
        let mut changed = self.reserved != reserved;
        self.reserved = reserved;
        for (id, point) in visitors {
            if point.distance_squared(here) > 42. * 42. {
                continue;
            }
            let stand = self.stands.entry(id).or_insert(Stand {
                origin: point,
                since: tick,
                seen: tick,
                settled: false,
                goal: point,
                shown: point,
            });
            stand.seen = tick;
            if point != stand.origin {
                stand.since = tick;
                // Carry the remaining visual offset with a moving player,
                // then ease it out independently of their walking speed.
                let delta = point - stand.origin;
                let next = stand.shown + delta;
                if stand.shown != stand.origin
                    && delta.length_squared() <= 2.25
                    && clear(world, stand.shown.xz(), next.xz())
                    && clear(world, next.xz(), point.xz())
                {
                    stand.shown = next;
                } else {
                    stand.shown = point;
                }
                stand.origin = point;
                stand.goal = point;
            }
            // Passing walkers don't displace people waiting at a counter.
            let settled = still(stand.since);
            changed |= stand.settled != settled;
            stand.settled = settled;
        }
        self.stands.retain(|_, s| {
            changed |= s.seen != tick && s.settled;
            s.seen == tick
        });
        if changed {
            self.place(world);
        }
        // Keep easing between slots even when the layout hasn't changed.
        for stand in self.stands.values_mut() {
            if stand.shown == stand.goal {
                continue;
            }
            // Return via the centre if two legal slots straddle a corner.
            let to = if clear(world, stand.shown.xz(), stand.goal.xz()) {
                stand.goal
            } else {
                stand.origin
            };
            let delta = to - stand.shown;
            stand.shown = if delta.length_squared() <= STEP * STEP {
                to
            } else {
                stand.shown + delta.normalize() * STEP
            };
        }
    }

    fn place(&mut self, world: &WorldDefinition) {
        self.order.clear();
        self.occupied.clear();
        self.order.extend(
            self.stands
                .iter()
                .filter_map(|(&id, s)| s.settled.then_some(id)),
        );
        self.order.sort_unstable();
        for id in &self.order {
            let stand = self.stands.get_mut(id).unwrap();
            let origin = stand.origin.xz();
            let vacant = |p: Vec2| {
                self.reserved
                    .is_none_or(|q| q.distance_squared(p) >= CLEARANCE * CLEARANCE)
                    && self
                        .occupied
                        .iter()
                        .all(|(q, _)| q.distance_squared(p) >= CLEARANCE * CLEARANCE)
            };
            let available =
                |p: Vec2| vacant(p) && world.room_to_stand(p) && clear(world, origin, p);
            if vacant(origin) && world.room_to_stand(origin) {
                stand.goal = stand.origin;
            } else if stand.goal == stand.origin || !available(stand.goal.xz()) {
                // Two rings, limited to a few steps even in a packed market.
                stand.goal = [1, 2]
                    .into_iter()
                    .flat_map(|ring| {
                        let n = 6 * ring;
                        (0..n).map(move |i| {
                            let angle = std::f32::consts::TAU * i as f32 / n as f32;
                            origin + Vec2::from_angle(angle) * (RING_RADIUS * ring as f32)
                        })
                    })
                    .find(|&p| available(p))
                    .map_or(stand.origin, |p| Vec3::new(p.x, world.height(p), p.y));
                // Once the rings fill, share a reachable visitor slot. The local
                // character's reserved spot never participates in this choice.
                if stand.goal == stand.origin {
                    if let Some(p) = share_slot(world, origin, &mut self.occupied) {
                        stand.goal = Vec3::new(p.x, world.height(p), p.y);
                    }
                    continue;
                }
            }
            self.occupied.push((stand.goal.xz(), 1));
        }
    }

    pub fn display(&self, id: u64, actual: Vec3) -> Vec3 {
        self.stands.get(&id).map_or(actual, |stand| stand.shown)
    }
}

fn share_slot(world: &WorldDefinition, origin: Vec2, slots: &mut [(Vec2, usize)]) -> Option<Vec2> {
    // Leave room for coordinate rounding on the outer ring far from Bangkok.
    let radius = RING_RADIUS * 2. + 0.0001;
    let mut best = None;
    let mut min_load = usize::MAX;
    for (point, load) in slots {
        if *load < min_load
            && origin.distance_squared(*point) <= radius * radius
            && clear(world, origin, *point)
        {
            min_load = *load;
            best = Some((*point, load));
            if min_load == 1 {
                break;
            }
        }
    }
    let (point, load) = best?;
    *load += 1;
    Some(point)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> WorldDefinition {
        ron::from_str(r#"(name:"Square",bounds:(-100,-100,100,100))"#).unwrap()
    }

    #[test]
    fn full_market_shares_slots_evenly_and_keeps_the_local_player_visible() {
        let world = world();
        let mut crowd = Crowd::default();
        for tick in 0..30 {
            crowd.update(
                &world,
                tick,
                Vec3::ZERO,
                (1..=90).rev().map(|id| (id, Vec3::ZERO)),
            );
        }
        assert_eq!(crowd.occupied.len(), 18);
        for &(slot, load) in &crowd.occupied {
            assert_eq!(load, 5);
            assert!((CLEARANCE..=2.501).contains(&slot.length()));
            assert_eq!(
                crowd
                    .stands
                    .values()
                    .filter(|s| s.shown.xz() == slot)
                    .count(),
                load
            );
        }
        // Free the original occupants. Remaining visitors must use free space.
        for tick in 30..60 {
            crowd.update(
                &world,
                tick,
                Vec3::ZERO,
                (73..=90).map(|id| (id, Vec3::ZERO)),
            );
        }
        assert_eq!(crowd.occupied.len(), 18);
        assert!(crowd.occupied.iter().all(|(_, load)| *load == 1));
    }

    #[test]
    fn crowded_passage_never_shares_a_slot_through_a_wall() {
        let mut world = world();
        world.blocked.push([0.6, -10., 1.1, 10.]);
        let mut crowd = Crowd::default();
        for tick in 0..30 {
            crowd.update(
                &world,
                tick,
                Vec3::ZERO,
                (1..=80).map(|id| (id, if id < 8 { Vec3::X * 1.5 } else { Vec3::ZERO })),
            );
        }
        for id in 8..=80 {
            let p = crowd.display(id, Vec3::ZERO);
            assert!(p.x < 0.6 && p.length() >= CLEARANCE);
        }
    }

    #[test]
    fn stable_slots_ignore_packet_order_and_release_departures() {
        let world = world();
        let mut crowd = Crowd::default();
        let mut points = vec![Vec3::ZERO];
        for tick in 0..25 {
            crowd.update(
                &world,
                tick,
                Vec3::ZERO,
                (1..=18).rev().map(|id| (id, Vec3::ZERO)),
            );
        }
        for id in 1..=18 {
            let p = crowd.display(id, Vec3::ZERO);
            assert!(points.iter().all(|q| p.distance(*q) >= CLEARANCE));
            points.push(p);
        }
        crowd.update(&world, 25, Vec3::ZERO, (1..=18).map(|id| (id, Vec3::ZERO)));
        for id in 1..=18 {
            assert_eq!(crowd.display(id, Vec3::ZERO), points[id as usize]);
        }
        crowd.update(&world, 26, Vec3::ZERO, std::iter::empty());
        assert!(crowd.stands.is_empty());
    }

    #[test]
    fn moving_players_keep_pace_and_pass_without_displacing_bystanders() {
        let mut crowd = Crowd::default();
        let world = world();
        for tick in 0..40 {
            let p = Vec3::X * (tick as f32 - 20.) * 0.42;
            crowd.update(&world, tick, p, [(1, Vec3::ZERO), (2, p)].into_iter());
            assert_eq!(crowd.display(1, Vec3::ZERO), Vec3::ZERO);
            assert_eq!(crowd.display(2, p), p);
        }
    }

    #[test]
    fn slots_respect_walls_and_reset_on_teleport() {
        let mut world = world();
        world.blocked.push([0.6, -10., 1.1, 10.]);
        let mut crowd = Crowd::default();
        for tick in 0..25 {
            crowd.update(&world, tick, Vec3::ZERO, [(1, Vec3::ZERO)].into_iter());
            let p = crowd.display(1, Vec3::ZERO);
            assert!(p.x < 0.6 && clear(&world, Vec2::ZERO, p.xz()));
        }
        assert!(crowd.display(1, Vec3::ZERO).length() >= CLEARANCE);
        let dest = Vec3::X * 20.;
        crowd.update(&world, 25, Vec3::ZERO, [(1, dest)].into_iter());
        assert_eq!(crowd.display(1, dest), dest);
    }
}
