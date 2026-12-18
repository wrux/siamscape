use crate::content::WorldDefinition;
use bevy_math::{IVec2, Rect, Vec2, Vec3, Vec3Swizzles};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub const CHUNK: f32 = 128.;
const SIDE: usize = 16;
const CELL: f32 = SIDE as f32;
const LOCAL_TILE_LIMIT: usize = 32_000;
// A crossing can be several search pages upstream. Allow space to find it
// after settling tiles (the Lotus Spire to Mekong jetty walk visits ~36k).
const REGIONAL_TILE_LIMIT: usize = 64_000;
// Weighted regional searches can revisit the same tile many times when a
// river forces a detour. Allow refinements for the first part of the search,
// then settle each tile on expansion so a single walk cannot stall the queue.
const REFINEMENT_BUDGET: usize = 4_096;

pub fn chunk(p: Vec2) -> IVec2 {
    (p / CHUNK + Vec2::splat(0.5)).floor().as_ivec2()
}

#[derive(Clone, Debug)]
enum Shape {
    Water(Rect),
    Circle(Vec2, f32),
}

#[derive(Clone, Debug, Default)]
pub struct SpatialIndex(HashMap<IVec2, Vec<Shape>>);

fn cells(a: Vec2, b: Vec2) -> impl Iterator<Item = IVec2> {
    let min = (a.min(b) / CELL).floor().as_ivec2();
    let max = (a.max(b) / CELL).floor().as_ivec2();
    (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
}

// Search alternating sides of the preferred angle in 1/32 turns.
fn around(offset: Vec2, step: u32) -> Vec2 {
    let angle = step.div_ceil(2) as f32 * if step % 2 == 0 { -11.25 } else { 11.25 };
    bevy_math::Rot2::degrees(angle) * offset
}

impl WorldDefinition {
    pub fn city_arrival(&self, id: &str) -> Option<Vec3> {
        let [x, z] = self.districts.iter().find(|d| d.city && d.id == id)?.entry;
        self.arrival([x, z])
    }

    pub fn arrival(&self, point: [f32; 2]) -> Option<Vec3> {
        walkable(self, point)
            .then(|| Vec3::new(point[0], self.height(Vec2::from_array(point)), point[1]))
    }

    // One chart pixel spans several world units. Search only near the click
    // when it lands inside a wall, tree or waterway.
    #[cfg(any(feature = "client", test))]
    pub fn chart_landing(&self, p: Vec2) -> Option<Vec3> {
        if !p.is_finite() || p != self.clamp_point(p) {
            return None;
        }
        if let Some(point) = self.arrival(p.to_array()) {
            return Some(point);
        }
        for radius in 1..=12 {
            let samples = radius * 8;
            for i in 0..samples {
                let angle = std::f32::consts::TAU * i as f32 / samples as f32;
                let candidate = p + Vec2::from_angle(angle) * radius as f32;
                if let Some(point) = self.arrival(candidate.to_array()) {
                    return Some(point);
                }
            }
        }
        None
    }

    // Keep enough space to see the target while landing within interaction
    // range. Prefer the side facing the traveller, then try around the object.
    pub fn beside(&self, here: Vec2, goal: Vec2, radius: f32) -> Option<Vec3> {
        let distance = (radius + 0.56).max(1.45);
        let facing = (here - goal).normalize_or(Vec2::Y);
        let mut fallback = None;
        // Some merchants stand inside the collision volume of their stall.
        for distance in [distance, 1.64, 2., 2.5, 3., 3.5, 4., 4.35] {
            for step in 0..32 {
                let side = around(facing, step);
                if let Some(p) = self.arrival((goal + side * distance).to_array()) {
                    if self.room_to_stand(p.xz()) {
                        return Some(p);
                    }
                    fallback.get_or_insert(p);
                }
            }
            // Keep a usable, crowded spot over a wider ring outside action range.
            if fallback.is_some() {
                break;
            }
        }
        fallback
    }

    pub fn clamp_point(&self, p: Vec2) -> Vec2 {
        let [x, z, r, b] = self.bounds.map(|v| v as f32);
        p.clamp(Vec2::new(x, z), Vec2::new(r, b))
    }

    pub fn height(&self, p: Vec2) -> f32 {
        self.hills
            .iter()
            .map(|h| {
                let d = (p - Vec2::from_array(h.center)).abs().max_element();
                h.height * ((h.radius - d) / (h.radius - h.summit)).clamp(0., 1.)
            })
            .fold(0., f32::max)
    }

    /// First contact along origin + direction * t. The direction can also be
    /// a whole segment, in which case t runs from zero to one.
    #[cfg(any(feature = "client", test))]
    pub fn terrain_hit(&self, origin: Vec3, direction: Vec3, limit: f32) -> Option<f32> {
        let mut hit = (direction.y < 0.)
            .then(|| -origin.y / direction.y)
            .filter(|&t| (0.0..=limit).contains(&t));
        let end = origin + direction * hit.unwrap_or(limit);
        let min = origin.xz().min(end.xz());
        let max = origin.xz().max(end.xz());
        for hill in &self.hills {
            let center = Vec2::from_array(hill.center);
            if (center - center.clamp(min, max)).abs().max_element() > hill.radius {
                continue;
            }
            // height() describes a square frustum. Clip against its summit
            // and four sloping faces, including rays parallel to a face.
            let p = origin.xz() - center;
            let slope = (hill.radius - hill.summit) / hill.height;
            let width = hill.radius - slope * origin.y;
            let dy = slope * direction.y;
            let mut enter = 0.0_f32;
            let mut exit = hit.unwrap_or(limit);
            for (room, speed) in [
                (hill.height - origin.y, direction.y),
                (width - p.x, dy + direction.x),
                (width + p.x, dy - direction.x),
                (width - p.y, dy + direction.z),
                (width + p.y, dy - direction.z),
            ] {
                if speed < 0. {
                    enter = enter.max(room / speed);
                } else if speed > 0. {
                    exit = exit.min(room / speed);
                } else if room < 0. {
                    exit = -1.;
                    break;
                }
            }
            if enter <= exit {
                hit = Some(enter);
            }
        }
        hit
    }

    #[cfg(any(feature = "client", test))]
    pub fn terrain_blocks(&self, eye: Vec3, point: Vec3) -> bool {
        self.terrain_hit(eye, point - eye, 1.)
            .is_some_and(|t| t < 1.)
    }

    fn water_at(&self, point: Vec2) -> Option<Rect> {
        self.index()
            .0
            .get(&(point / CELL).floor().as_ivec2())?
            .iter()
            .find_map(|shape| match shape {
                Shape::Water(rect) if rect.contains(point) => Some(*rect),
                _ => None,
            })
    }

    fn index(&self) -> &SpatialIndex {
        self.spatial.get_or_init(|| {
            let mut grid = SpatialIndex::default();
            for &[x, z, w, h] in &self.blocked {
                let r = Rect::new(x, z, w, h);
                for cell in cells(r.min, r.max) {
                    grid.0.entry(cell).or_default().push(Shape::Water(r));
                }
            }
            for o in &self.objects {
                if o.collision_radius <= 0. {
                    continue;
                }
                let p = Vec3::from_array(o.position).xz();
                let radius = o.collision_radius + 0.42;
                for cell in cells(p - Vec2::splat(radius), p + Vec2::splat(radius)) {
                    grid.0
                        .entry(cell)
                        .or_default()
                        .push(Shape::Circle(p, radius));
                }
            }
            grid
        })
    }
}

pub(crate) const SPEED: f32 = 4.2;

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

pub(crate) fn clear(world: &WorldDefinition, a: Vec2, b: Vec2) -> bool {
    if !b.is_finite() || world.clamp_point(b) != b {
        return false;
    }
    let segment = b - a;
    let index = world.index();
    for cell in cells(a, b) {
        let Some(shapes) = index.0.get(&cell) else {
            continue;
        };
        if !clear_shapes(shapes, a, segment) {
            return false;
        }
    }
    true
}

fn clear_shapes(shapes: &[Shape], a: Vec2, segment: Vec2) -> bool {
    for shape in shapes {
        match *shape {
            Shape::Circle(center, radius) => {
                let t =
                    ((center - a).dot(segment) / segment.length_squared().max(1e-8)).clamp(0., 1.);
                if center.distance_squared(a + t * segment) < radius * radius {
                    return false;
                }
            }
            Shape::Water(r) => {
                let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
                for axis in 0..2 {
                    if segment[axis] == 0. {
                        if a[axis] < r.min[axis] || a[axis] > r.max[axis] {
                            hi = -1.;
                        }
                    } else {
                        let u = (r.min[axis] - a[axis]) / segment[axis];
                        let v = (r.max[axis] - a[axis]) / segment[axis];
                        lo = lo.max(u.min(v));
                        hi = hi.min(u.max(v));
                    }
                }
                if lo <= hi {
                    return false;
                }
            }
        }
    }
    true
}

/// For journal and skill guide walks, leave space to see and click the
/// resident. Solid scenery already has a stopping radius in Route::plan.
pub fn approach(world: &WorldDefinition, start: Vec2, goal: Vec2) -> Vec2 {
    if !clear(world, goal, goal) {
        return goal;
    }
    let toward_player = (start - goal).normalize_or(Vec2::Y);
    let mut fallback = None;
    for turns in [0, 1, -1, 2, -2, 3, -3, 4] {
        let point = goal + bevy_math::Rot2::degrees(45. * turns as f32) * toward_player * 1.45;
        if clear(world, goal, point) {
            if world.room_to_stand(point) {
                return point;
            }
            fallback.get_or_insert(point);
        }
    }
    fallback.unwrap_or(goal)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub primary: usize,
    pub chosen: usize,
    pub action: usize,
}

#[cfg_attr(feature = "client", derive(bevy::prelude::Resource))]
#[derive(Default)]
pub struct MoveTarget {
    pub pickup: Option<(u64, f32)>,
    pub station: Option<Stop>,
    point: Option<Vec3>,
    // Walking to a resident stops nearby without invoking their interaction.
    resident: Option<(String, Vec2)>,
}

impl MoveTarget {
    pub fn point(&self) -> Option<Vec3> {
        self.point
    }

    pub fn set(&mut self, point: Option<Vec3>) {
        self.pickup = None;
        self.station = None;
        self.point = point;
        self.resident = None;
    }

    #[cfg(feature = "client")]
    pub fn take(&mut self, id: u64, position: [f32; 2]) {
        self.set(Some(Vec3::new(position[0], 0., position[1])));
        self.pickup = Some((id, 0.));
    }

    pub fn visit(
        &mut self,
        world: &WorldDefinition,
        here: Vec2,
        goal: Vec2,
        resident: Option<&str>,
    ) {
        let stop = approach(world, here, goal);
        self.set(Some(Vec3::new(stop.x, world.height(stop), stop.y)));
        self.resident = resident.map(|id| (id.to_owned(), goal));
    }

    // Replan only when the change is large enough to matter. A remote NPC
    // may be outside the snapshot until the player gets close to the district.
    pub fn refresh(
        &mut self,
        world: &WorldDefinition,
        here: Vec2,
        position: impl FnOnce(&str) -> Option<Vec2>,
    ) {
        if let Some((id, last)) = &mut self.resident
            && let Some(goal) = position(id)
            && goal.distance(*last) > 0.65
        {
            let stop = approach(world, here, goal);
            self.point = Some(Vec3::new(stop.x, world.height(stop), stop.y));
            *last = goal;
        }
    }
}

// Keep one sparse set of search pages per plan. Most of the eight neighbours
// share the current page, avoiding a hash probe per edge. Page boundaries
// still use the full multi-cell trace, including diagonal corner crossings.
const STEPS: [(i32, i32, u32); 8] = [
    (-1, 0, 10),
    (1, 0, 10),
    (0, -1, 10),
    (0, 1, 10),
    (-1, -1, 14),
    (1, -1, 14),
    (-1, 1, 14),
    (1, 1, 14),
];

fn page(p: IVec2) -> IVec2 {
    IVec2::new(p.x.div_euclid(SIDE as i32), p.y.div_euclid(SIDE as i32))
}

fn slot(p: IVec2) -> usize {
    p.y.rem_euclid(SIDE as i32) as usize * SIDE + p.x.rem_euclid(SIDE as i32) as usize
}

struct SearchPage<'a> {
    shapes: &'a [Shape],
    costs: [u32; SIDE * SIDE],
    // Direction from the previous tile, or None at a seed.
    parents: [Option<u8>; SIDE * SIDE],
}

#[derive(Default)]
struct Search<'a> {
    by_cell: HashMap<IVec2, usize>,
    pages: Vec<Box<SearchPage<'a>>>,
    visited: usize,
}

impl<'a> Search<'a> {
    fn locate(&mut self, index: &'a SpatialIndex, cell: IVec2) -> usize {
        *self.by_cell.entry(cell).or_insert_with(|| {
            let id = self.pages.len();
            self.pages.push(Box::new(SearchPage {
                shapes: index.0.get(&cell).map_or(&[], Vec::as_slice),
                costs: [u32::MAX; SIDE * SIDE],
                parents: [None; SIDE * SIDE],
            }));
            id
        })
    }
}

impl Route {
    /// Keep short, unobstructed clicks on the current tick without starting a grid search.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ready_or_direct(&mut self, world: &WorldDefinition, start: Vec2, goal: Vec2) -> bool {
        if self.goal == Some(goal) {
            return true;
        }
        if start.distance_squared(goal) <= 16. * 16. && clear(world, start, goal) {
            self.goal = Some(goal);
            self.points.clear();
            self.points.push(goal);
            return true;
        }
        false
    }

    pub fn plan(&mut self, world: &WorldDefinition, start: Vec2, goal: Vec2) {
        self.goal = Some(goal);
        self.points.clear();
        if !start.is_finite() || !goal.is_finite() {
            return;
        }
        let mut goal = world.clamp_point(goal);
        // Curved banks share edges between adjacent water strips. Only project
        // onto exposed banks, never into the next strip or beyond the map.
        if let Some(rect) = world.water_at(goal) {
            let candidates = [
                Vec2::new(rect.min.x - 0.06, goal.y),
                Vec2::new(rect.max.x + 0.06, goal.y),
                Vec2::new(goal.x, rect.min.y - 0.06),
                Vec2::new(goal.x, rect.max.y + 0.06),
            ];
            goal = candidates
                .into_iter()
                .filter(|&p| p == world.clamp_point(p) && world.water_at(p).is_none())
                .min_by(|a, b| {
                    (a.distance(goal) + a.distance(start) * 0.12)
                        .total_cmp(&(b.distance(goal) + b.distance(start) * 0.12))
                })
                .unwrap_or(start);
        }
        // Preserve sub-tile clicks, even in a gap with no reachable grid vertex.
        if clear(world, start, goal) {
            self.points.push(goal);
            return;
        }
        let tolerance = world
            .index()
            .0
            .get(&(goal / CELL).floor().as_ivec2())
            .into_iter()
            .flatten()
            .filter_map(|s| match s {
                Shape::Circle(p, r) => Some(r - p.distance(goal)),
                _ => None,
            })
            .fold(0.0_f32, f32::max);
        // Sparse octile A*. A local click allocates only visited tiles, independent of world size.
        let mut search = Search::default();
        let index = world.index();
        let mut open = BinaryHeap::new();
        // On regional walks favour progress toward the destination over exploring
        // every equally short approach to a distant bridge. Local routes retain
        // the unweighted octile heuristic for precise movement around stalls.
        let long_walk = start.distance(goal) > CHUNK;
        let tile_limit = if long_walk {
            REGIONAL_TILE_LIMIT
        } else {
            LOCAL_TILE_LIMIT
        };
        let key = |p: IVec2, cost: u32| {
            let d = (p.as_vec2() - goal).abs();
            let h = (d.max_element() * 10. + d.min_element() * 4.) as u32;
            Reverse((
                cost + h + if long_walk { h / 3 } else { 0 },
                h,
                cost,
                p.x,
                p.y,
            ))
        };
        let origin = start.round().as_ivec2();
        for dz in -1..=1 {
            for dx in -1..=1 {
                let p = origin + IVec2::new(dx, dz);
                if clear(world, start, p.as_vec2()) {
                    let cost = (p.as_vec2().distance(start) * 10.) as u32;
                    let id = search.locate(index, page(p));
                    search.pages[id].costs[slot(p)] = cost;
                    search.visited += 1;
                    open.push(key(p, cost));
                }
            }
        }
        let mut best = start.distance(goal);
        let mut end = None;
        let mut expansions = 0;
        while let Some(Reverse((_, _, cost, x, y))) = open.pop() {
            let i = IVec2::new(x, y);
            let cell = page(i);
            let id = search.by_cell[&cell];
            if search.pages[id].costs[slot(i)] != cost {
                continue;
            }
            expansions += 1;
            if long_walk && expansions > REFINEMENT_BUDGET {
                // Every incoming edge has positive cost, so zero prevents
                // another relaxation without losing the parent direction.
                search.pages[id].costs[slot(i)] = 0;
            }
            let p = i.as_vec2();
            let d = p.distance(goal);
            if d < best {
                best = d;
                end = Some(i)
            }
            if d <= tolerance + 1.45 {
                let stop = if tolerance > 0. {
                    p + (goal - p).normalize_or_zero() * (d - tolerance - 0.015).max(0.)
                } else {
                    goal
                };
                if clear(world, p, stop) {
                    // Keep the same reach at a counter. Slide the last step along
                    // the rim only if its normal endpoint overlaps a resident.
                    let landing = if tolerance > 0. && !world.room_to_stand(stop) {
                        (1..=16)
                            .map(|step| goal + around(stop - goal, step))
                            .find(|&candidate| {
                                world.room_to_stand(candidate) && clear(world, p, candidate)
                            })
                            .unwrap_or(stop)
                    } else {
                        stop
                    };
                    self.points.push(landing);
                    end = Some(i);
                    break;
                }
            }
            // Bound work for completely enclosed or unreachable clicks.
            if search.visited > tile_limit {
                break;
            }
            for (direction, (dx, dz, price)) in STEPS.into_iter().enumerate() {
                let j = i + IVec2::new(dx, dz);
                let next = cost + price;
                let neighbour = page(j);
                let same = cell == neighbour;
                let dest = if same {
                    id
                } else {
                    search.locate(index, neighbour)
                };
                let target = &mut search.pages[dest];
                let at = slot(j);
                if next >= target.costs[at] {
                    continue;
                }
                let free = if same {
                    let q = j.as_vec2();
                    world.clamp_point(q) == q && clear_shapes(target.shapes, p, q - p)
                } else {
                    clear(world, p, j.as_vec2())
                };
                if !free {
                    continue;
                }
                if target.costs[at] == u32::MAX {
                    search.visited += 1;
                }
                target.costs[at] = next;
                target.parents[at] = Some(direction as u8);
                open.push(key(j, next));
            }
        }
        while let Some(i) = end {
            self.points.push(i.as_vec2());
            let current = &search.pages[search.by_cell[&page(i)]];
            end = current.parents[slot(i)].map(|dir| {
                let (dx, dz, _) = STEPS[dir as usize];
                i - IVec2::new(dx, dz)
            });
        }
        // Pull the path taut around corners. Only skip waypoints when the
        // whole shortcut is clear. Bound the spatial query on long roads.
        self.points.reverse();
        let mut from = start;
        let mut read = 0;
        let mut write = 0;
        while read < self.points.len() {
            let limit = (read + 32).min(self.points.len());
            read += 1;
            while read < limit && clear(world, from, self.points[read]) {
                read += 1;
            }
            from = self.points[read - 1];
            self.points[write] = from;
            write += 1;
        }
        self.points.truncate(write);
        self.points.reverse();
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
            #[cfg(target_arch = "wasm32")]
            crate::browser::siamRouteStart();
            self.plan(world, p, goal.unwrap());
            #[cfg(target_arch = "wasm32")]
            crate::browser::siamRouteEnd(self.points.len());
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

    // Points are stored in reverse travel order. Include the partial leg
    // from the avatar, even when there is just one point left.
    #[cfg(any(feature = "client", test))]
    pub fn remaining_distance(&self, position: Vec2) -> f32 {
        let mut from = position;
        self.points
            .iter()
            .rev()
            .map(|&point| {
                let distance = from.distance(point);
                from = point;
                distance
            })
            .sum()
    }

    /// Sample a trail in world units, carrying the distance to the next
    /// dot across corners. The chart starts at the flag, the minimap at
    /// the player. Neither needs one waypoint per tile.
    #[cfg(any(feature = "client", test))]
    pub fn trail<const N: usize>(&self, here: Vec2, chart: bool) -> [Option<Vec2>; N] {
        let mut dots = [None; N];
        if self.points.is_empty() || N == 0 {
            return dots;
        }
        let spacing = if chart {
            (self.remaining_distance(here) / N as f32).ceil().max(8.)
        } else {
            3.
        };
        let mut until = if chart { 0. } else { spacing };
        let mut from = if chart { self.points[0] } else { here };
        let mut count = 0;
        for i in 0..self.points.len() {
            let to = if chart {
                self.points.get(i + 1).copied().unwrap_or(here)
            } else {
                self.points[self.points.len() - 1 - i]
            };
            let length = from.distance(to);
            while until < length {
                dots[count] = Some(from.lerp(to, until / length));
                count += 1;
                if count == N {
                    return dots;
                }
                until += spacing;
            }
            until -= length;
            from = to;
        }
        dots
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
        world.spatial.take();
        world.blocked.push([39., -1., 40., 1.]);
        assert!(Patrol::new(&world, &npc).is_err());
    }
}

#[cfg(test)]
mod region_tests {
    use super::*;
    #[test]
    fn regional_walk_detours_across_mekong_to_east_bank_jetty() {
        let world = region();
        let start = Vec2::from_array(
            world
                .districts
                .iter()
                .find(|d| d.id == "bud_court")
                .unwrap()
                .entry,
        );
        let jetty = world
            .objects
            .iter()
            .find(|o| o.id == "fish_giant_prawn_1")
            .unwrap();
        let goal = Vec3::from_array(jetty.position).xz();
        let mut route = Route::default();
        route.plan(&world, start, goal);
        let mut from = start;
        for &to in route.points.iter().rev() {
            assert!(clear(&world, from, to));
            from = to;
        }
        assert!(from.distance(goal) < 0.1, "stopped at {from:?}");
    }

    #[test]
    fn mixed_walks_cross_search_pages_without_clipping() {
        let world = region();
        let mut route = Route::default();
        let mut samples = Vec::new();
        for i in 0..640 {
            let pos = |k: usize| Vec2::from_array(world.districts[k % world.districts.len()].entry);
            let a = pos(i);
            let b = match i % 4 {
                0 => pos(i * 37 + 8),
                1 => a + Vec2::new(8.35, -5.27),
                2 => a + Vec2::new(-38.26, 21.85),
                _ => Vec3::from_array(world.objects[i * 137 % world.objects.len()].position).xz(),
            };
            let t = std::time::Instant::now();
            route.plan(&world, a, b);
            samples.push(t.elapsed().as_micros());
            let mut from = a;
            for &to in route.points.iter().rev() {
                assert!(
                    clear(&world, from, to),
                    "walk {i} from {a:?} to {b:?} crosses an obstacle at {from:?} -> {to:?}"
                );
                from = to;
            }
            if i % 4 == 0 {
                assert!(from.distance(b) < 0.1, "missed district entry on walk {i}");
            }
        }
        samples.sort();
        println!(
            "640 routes, total {} us, median {} us, p95 {} us, max {} us",
            samples.iter().sum::<u128>(),
            samples[320],
            samples[608],
            samples[639]
        );
    }
    fn region() -> WorldDefinition {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let prefabs: Vec<crate::content::PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        world.locate_residents(&prefabs);
        world
    }
    #[test]
    fn lift_net_cove_keeps_its_levers_on_land_and_mesh_over_water() {
        check_district_access("net_cove", 3, 1);
        let world = region();
        let prefabs: Vec<crate::content::PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        let rig = prefabs
            .iter()
            .find(|p| p.id == "yo-yak")
            .unwrap()
            .hoist
            .as_ref()
            .unwrap();
        let mut count = 0;
        for object in world.objects.iter().filter(|o| o.prefab == "yo-yak") {
            let base = Vec3::from_array(object.position).xz();
            assert!(walkable(&world, (base - Vec2::X * 1.45).to_array()));
            for angle in [rig.rest, rig.raised] {
                let centre = base + Vec2::X * (rig.pivot[0] + angle.cos() * rig.length);
                for corner in [-3.15, 3.15] {
                    assert!(world.water_at(centre + Vec2::new(-3.15, corner)).is_some());
                }
            }
            count += 1;
        }
        assert_eq!(count, 2);
    }

    #[test]
    fn painted_shore_has_a_dry_route_to_both_jetties_and_floating_boats() {
        let w = region();
        let path = [
            (-128., 383.),
            (-120., 382.28),
            (-117., 382.69),
            (-114., 384.32),
            (-110., 385.09),
            (-107., 385.18),
            (-104., 384.79),
        ]
        .map(|(x, z)| Vec2::new(x, z));
        for leg in path.windows(2) {
            assert!(clear(&w, leg[0], leg[1]), "{leg:?}");
        }
        for z in [385., 389.] {
            assert!(clear(&w, path[6], Vec2::new(-103., z)));
            assert!(w.water_at(Vec2::new(-100., z)).is_some());
        }
        let mut boats = 0;
        for o in w.objects.iter().filter(|o| o.prefab.starts_with("kolae-")) {
            assert!(w.water_at(Vec3::from_array(o.position).xz()).is_some());
            boats += 1;
        }
        assert_eq!(boats, 3);
    }

    #[test]
    fn coast_and_confluence_landings() {
        let world = region();
        for (l, r, z) in [
            (83., 103., -512.),
            (156., 168., -512.),
            (-208., -196., -512.),
            (-562., -546., -640.),
        ] {
            assert!(clear(&world, Vec2::new(l, z), Vec2::new(r, z)));
            assert!(!walkable(&world, [(l + r) / 2., z + 6.]));
        }
        assert!(clear(&world, Vec2::new(-105., 341.), Vec2::new(-79., 341.)));
        // Both lips of the Shell Bay sandbar steepen beside the landing.
        assert!(clear(&world, Vec2::new(-82., 346.), Vec2::new(-82., 341.)));
        for (x, z) in [(-80.5, 336.5), (-84.5, 347.5), (-65., 342.)] {
            assert!(walkable(&world, [x - 0.3, z]));
            assert!(!walkable(&world, [x + 0.3, z]));
        }
        assert_eq!(world.height(Vec2::new(-334., -513.)), 30.);
        assert!(clear(
            &world,
            Vec2::new(-308., -513.),
            Vec2::new(-334., -513.)
        ));
        let mut route = Route::default();
        route.plan(&world, Vec2::new(-95., 490.), Vec2::new(-54., 490.5));
        let end = route.points.first().unwrap();
        assert!((end.x + 85.).abs() < 0.2 && walkable(&world, end.to_array()));
    }

    #[test]
    fn lotus_court_links_khan_point_to_the_north_stair() {
        let world = region();
        let entrance = Vec2::new(137., -546.);
        let lane = Vec2::new(129.25, -546.);
        let stair = Vec2::new(128., -545.);
        assert!(clear(&world, Vec2::new(129.25, -557.), lane));
        assert!(clear(&world, lane, stair));
        assert!(clear(&world, stair, Vec2::new(128., -528.)));
        assert!(walkable(&world, entrance.to_array()));
        assert!(!clear(&world, entrance, Vec2::new(137., -559.)));
        for x in [132., 142.] {
            assert!(walkable(&world, [x, -558.]));
        }
        for x in [135., 137., 139.] {
            assert!(!walkable(&world, [x, -553.]));
        }
    }

    #[test]
    fn temple_hill_blocks_far_targets_and_picks_the_first_surface() {
        let world = region();
        let eye = Vec3::new(128., 5., -493.);
        // At half height the near face is 14 units from the summit center.
        assert_eq!(world.terrain_hit(eye, Vec3::NEG_Z, 90.), Some(16.));
        assert!(!world.terrain_blocks(eye, eye - Vec3::Z * 15.9));
        assert!(world.terrain_blocks(eye, eye - Vec3::Z * 40.));
        assert!(!world.terrain_blocks(eye, Vec3::new(128., 12., -523.)));
        assert_eq!(world.terrain_hit(eye, Vec3::Y, 90.), None);
        assert_eq!(world.terrain_hit(eye, Vec3::NEG_Y, 90.), Some(5.));
        for x in [106., 110.3, 125., 134., 139.9, 149.5, 154.] {
            let above = Vec3::new(x, 20., -523.);
            let t = world.terrain_hit(above, Vec3::NEG_Y, 90.).unwrap();
            assert!((20. - t - world.height(above.xz())).abs() < 0.0001);
        }
    }

    #[test]
    fn fresh_limes_leaves_room_for_mae_som() {
        let world = region();
        let position = |id: &str| {
            Vec3::from_array(world.objects.iter().find(|o| o.id == id).unwrap().position).xz()
        };
        let stall = position("stall_07");
        let resident = position("mae_som");
        assert!(!world.room_to_stand(resident));
        assert!(world.arrival(resident.to_array()).is_some());
        let mut route = Route::default();
        for start in [
            Vec2::new(2.3, 9.65),
            Vec2::new(0., 10.),
            Vec2::new(0., 12.),
            Vec2::new(0., 8.),
            Vec2::new(0., 0.),
        ] {
            let mut here = start;
            let mut first = None;
            for _ in 0..200 {
                here = route.advance(&world, here, Vec2::ZERO, Some(stall), 0.05);
                if here.distance(stall) <= 4.5 {
                    first.get_or_insert(here);
                }
                if route.finished() {
                    break;
                }
            }
            for point in [
                first.unwrap(),
                here,
                world.beside(start, stall, 3.8).unwrap().xz(),
            ] {
                assert!(
                    point.distance(stall) <= 4.5 && world.room_to_stand(point),
                    "from {start:?} stopped at {point:?}"
                );
            }
            route = Route::default();
        }
        route.plan(&world, Vec2::new(0., 10.), resident);
        assert_eq!(route.points.first(), Some(&resident));
    }

    #[test]
    fn direct_walk_preserves_fractional_clicks_and_regular_trail_spacing() {
        let mut world = region();
        world.objects.clear();
        world.blocked.clear();
        let mut route = Route::default();
        let start = Vec2::new(0.34, -0.21);
        let goal = start + Vec2::new(12., 16.);
        route.plan(&world, start, goal);
        assert_eq!(route.points, [goal]);
        let dots = route.trail::<8>(start, false);
        for (i, dot) in dots.iter().take(6).enumerate() {
            assert!(
                dot.unwrap()
                    .distance(start.lerp(goal, (i + 1) as f32 * 0.15))
                    < 0.001
            );
        }
        assert_eq!(dots[6], None);
        let chart = route.trail::<4>(start, true);
        assert_eq!(chart[0], Some(goal));
        assert!(chart[2].unwrap().distance(start.lerp(goal, 0.2)) < 0.001);
        assert_eq!(chart[3], None);
    }

    #[test]
    fn shortcuts_avoid_walls_and_trail_spacing_survives_corners() {
        let mut world = region();
        world.objects.clear();
        world.blocked = vec![[4., -1.5, 6., 1.5]];
        let mut route = Route::default();
        let goal = Vec2::new(10., 0.);
        route.plan(&world, Vec2::ZERO, goal);
        assert_eq!(route.points.first(), Some(&goal));
        assert!((3..=5).contains(&route.points.len()), "{:?}", route.points);
        let mut here = Vec2::ZERO;
        while !route.finished() {
            let next = route.advance(&world, here, Vec2::ZERO, Some(goal), 0.05);
            assert!(clear(&world, here, next));
            assert!(next.distance(here) <= SPEED * 0.05 + 0.00001);
            here = next;
        }
        assert_eq!(here, goal);
        route.points = vec![Vec2::new(4., 8.), Vec2::new(4., 0.)];
        assert_eq!(
            route.trail::<4>(Vec2::ZERO, false),
            [
                Some(Vec2::new(3., 0.)),
                Some(Vec2::new(4., 2.)),
                Some(Vec2::new(4., 5.)),
                None
            ]
        );
    }

    #[test]
    fn city_pairs_are_connected_without_skipping_collisions() {
        let world = region();
        let cities: Vec<_> = world.districts.iter().filter(|d| d.city).collect();
        assert_eq!(cities.len(), 10);
        for a in &cities {
            for b in &cities {
                if a.id == b.id {
                    continue;
                }
                let mut route = Route::default();
                let start = Vec2::from_array(a.entry);
                let goal = Vec2::from_array(b.entry);
                route.plan(&world, start, goal);
                let mut p = start;
                for &next in route.points.iter().rev() {
                    assert!(
                        clear(&world, p, next),
                        "{} -> {} collision at {next}",
                        a.id,
                        b.id
                    );
                    p = next;
                }
                assert!(
                    p.distance(goal) < 0.1,
                    "{} -> {} stopped at {p}, goal {goal}",
                    a.id,
                    b.id
                );
            }
        }
    }
    #[test]
    fn regional_workshops_can_be_reached_on_foot_from_their_city() {
        check_district_access("works_", 4, 8);
    }

    #[test]
    fn fishing_landings_can_be_reached_on_foot_from_their_city() {
        check_district_access("jetty_", 3, 10);
    }

    fn check_district_access(prefix: &str, stations: usize, districts: usize) {
        let world = region();
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut count = 0;
        for works in world.districts.iter().filter(|d| d.id.starts_with(prefix)) {
            let inside = |point: Vec2| {
                let [l, t, r, b] = works.bounds;
                (l..=r).contains(&point.x) && (t..=b).contains(&point.y)
            };
            let entry = Vec2::from_array(works.entry);
            let city = world
                .districts
                .iter()
                .filter(|d| d.city)
                .min_by_key(|d| Vec2::from_array(d.entry).distance_squared(entry) as u32)
                .unwrap();
            let start = Vec2::from_array(city.entry);
            let mut route = Route::default();
            route.plan(&world, start, entry);
            assert!(
                route
                    .points
                    .first()
                    .copied()
                    .unwrap_or(start)
                    .distance(entry)
                    < 0.1,
                "{} to {}",
                city.name,
                works.name
            );
            let mut sites = 0;
            for obj in &world.objects {
                let Some(id) = &obj.interaction else { continue };
                let goal = Vec3::from_array(obj.position).xz();
                if !inside(goal) {
                    continue;
                }
                let def = game.interactions.iter().find(|d| &d.id == id).unwrap();
                route.plan(&world, entry, goal);
                let stop = route.points.first().copied().unwrap_or(entry);
                assert!(
                    stop.distance(goal) <= def.range(obj.collision_radius),
                    "{} stops at {stop}",
                    obj.id
                );
                sites += 1;
            }
            assert!(sites >= stations, "Missing stations in {}", works.name);
            count += 1;
        }
        assert!(count >= districts);
    }

    #[test]
    fn shan_ridge_preserves_the_west_road_and_all_gathering_routes() {
        let world = region();
        for z in [-641., -640., -639.] {
            assert!(clear(&world, Vec2::new(-353., z), Vec2::new(-285., z)));
        }
        check_district_access("shan_ridge", 24, 1);
    }

    #[test]
    fn island_crossings_preserve_the_quay_and_dry_groves() {
        let world = region();
        let center = Vec2::new(0., -128.);
        for axis in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            assert!(clear(&world, center + axis * 26., center + axis * 46.));
            for sign in [-1., 1.] {
                let bank = center + axis * 37. + axis.perp() * sign * 4.;
                assert!(world.water_at(bank).is_some());
            }
        }
        for o in world.objects.iter().filter(|o| o.id.starts_with("land_")) {
            let p = Vec3::from_array(o.position).xz();
            assert!(world.water_at(p).is_none(), "{} lies in water", o.id);
        }
        for x in [20., 24.] {
            assert!(world.water_at(Vec2::new(x, -84.88)).is_none());
            assert!(world.water_at(Vec2::new(x, -85.12)).is_some());
        }
    }

    #[test]
    fn jade_pass_connects_the_road_to_both_pools_but_stops_at_the_falls() {
        let world = region();
        let center = Vec2::new(0., -548.);
        assert!(clear(&world, Vec2::new(0., -512.), center));
        for side in [-1., 1.] {
            assert!(clear(&world, center, center + side * Vec2::X * 2.3));
            assert!(!clear(&world, center, center + side * Vec2::X * 5.));
            assert!(!walkable(&world, [side * 8., -540.]));
        }
        assert!(walkable(&world, [0., -551.]));
        assert!(world.water_at(Vec2::new(0., -554.)).is_some());
        assert!(clear(&world, Vec2::new(-17., -512.), Vec2::new(17., -512.)));
    }

    #[test]
    fn popa_stair_has_one_approach_and_an_open_trade_road() {
        let world = region();
        let at = |x: f32, z: f32| Vec2::new(-391. + x, -670. + z);
        assert!(clear(&world, at(-29., 30.), at(44., 30.)));
        assert!(clear(&world, at(0., 30.), at(0., 3.5)));
        for (z, y) in [(15., 0.), (11., 6.), (7., 12.), (3.5, 12.)] {
            assert_eq!(world.height(at(0., z)), y);
        }
        for side in [-1., 1.] {
            assert!(!clear(&world, at(side * 18., 1.), at(side * 3., 1.)));
        }
        assert!(clear(&world, at(-8., 17.), at(0., 17.)));
        assert!(clear(&world, at(-21., 16.), at(-9., 17.)));
    }

    #[test]
    fn phraya_bridge_connects_bangkok_to_the_dawn_offerings() {
        let world = region();
        assert!(clear(&world, Vec2::new(-38., 2.5), Vec2::new(-44., 0.)));
        assert!(clear(&world, Vec2::new(-44., 0.), Vec2::new(-89., 0.)));
        for z in [-8., 8.] {
            assert!(world.water_at(Vec2::new(-60., z)).is_some());
            assert!(!clear(&world, Vec2::new(-50., z), Vec2::new(-70., z)));
        }
        assert!(clear(&world, Vec2::new(-89., 1.), Vec2::new(-89., -3.)));
        assert!(!clear(&world, Vec2::new(-97., -13.), Vec2::new(-81., -13.)));
    }

    #[test]
    fn lower_phraya_reaches_the_gulf_with_two_dry_crossings() {
        let world = region();
        for (x, z) in [
            (-46., -83.),
            (-57., -74.),
            (-69., -62.),
            (-69., 61.),
            (-73., 83.),
            (-68., 110.),
            (-72., 148.),
            (-72., 181.),
            (-68., 210.),
            (-40., 232.),
            (-32., 267.),
            (-32., 283.),
            (-32., 290.),
        ] {
            assert!(world.water_at(Vec2::new(x, z)).is_some(), "{x},{z}");
        }
        for (x, z, width) in [(-70., 128., 12.), (-32., 256., 16.)] {
            for offset in [-2., 0., 2.] {
                let a = Vec2::new(x - width / 2. - 2., z + offset);
                let b = Vec2::new(x + width / 2. + 2., z + offset);
                assert!(clear(&world, a, b), "blocked deck at {a} to {b}");
            }
            for offset in [-3., 3.] {
                assert!(world.water_at(Vec2::new(x, z + offset)).is_some());
            }
        }
        assert!(clear(&world, Vec2::new(-22., 256.), Vec2::new(-22., 270.)));
    }

    #[test]
    fn hat_yai_preserves_the_canal_bridge_and_market_crossings() {
        let world = region();
        let origin = Vec2::new(-128., 512.);
        let at = |x, z| origin + Vec2::new(x, z);
        assert!(clear(&world, at(-36., 0.), at(38., 0.)));
        assert!(clear(&world, at(-19.5, 9.), at(-5., 9.)));
        for side in [-5., 5.] {
            assert!(world.water_at(at(-27., side)).is_some());
        }
        assert!(!clear(&world, at(-17., -11.), at(-11., -11.)));
        assert!(clear(&world, at(-12., -5.), at(-12., -19.)));
    }

    #[test]
    fn lancang_has_one_crossing_and_an_open_garden_ascent() {
        let world = region();
        let town = Vec2::new(-128., -768.);
        assert!(clear(&world, town + Vec2::X * 9., town + Vec2::X * 29.));
        for side in [-4., 4.] {
            assert!(world.water_at(town + Vec2::new(19., side)).is_some());
        }
        // The river bends back across the old north axis without a bridge.
        assert!(world.water_at(town - Vec2::Y * 52.).is_some());
        let kettle = town + Vec2::new(-40., 18.);
        assert!(clear(&world, kettle + Vec2::X * 3., kettle + Vec2::X * 18.));
        assert_eq!(world.height(kettle), 5.);
        assert_eq!(world.height(kettle + Vec2::X * 17.), 0.);
    }

    #[test]
    fn kok_bridge_and_chom_thong_stairs_connect_to_the_road() {
        let world = region();
        let center = Vec2::new(-128., -640.);
        let bridge = center - Vec2::Y * 31.;
        assert!(clear(&world, bridge - Vec2::Y * 8., bridge + Vec2::Y * 8.));
        for side in [-4., 4.] {
            assert!(world.water_at(bridge + Vec2::X * side).is_some());
        }
        let summit = center + Vec2::new(-40., -17.);
        let stair = |distance| summit + Vec2::Y * distance;
        assert!(clear(&world, stair(14.), stair(4.)));
        for (d, h) in [(13., 0.), (9., 3.), (5., 6.)] {
            assert_eq!(world.height(stair(d)), h);
        }
    }

    #[test]
    fn kuang_and_moat_leave_four_bridge_decks_open() {
        let world = region();
        let center = Vec2::new(-256., -384.);
        for (axis, distance) in [
            (Vec2::X, 29.),
            (-Vec2::X, 41.),
            (Vec2::Y, 49.),
            (-Vec2::Y, 30.),
        ] {
            let deck = center + axis * distance;
            assert!(clear(&world, deck - axis * 5., deck + axis * 5.));
            for side in [-4., 4.] {
                assert!(world.water_at(deck + axis.perp() * side).is_some());
            }
        }
        let landing = center + Vec2::new(19., -21.5);
        assert!(clear(
            &world,
            landing - Vec2::Y * 3.,
            landing + Vec2::Y * 3.
        ));
        for side in [-1.6, 1.6] {
            assert!(world.water_at(landing + Vec2::X * side).is_some());
        }
        for z in [-24., -28.] {
            let jetty = center + Vec2::new(24., z);
            assert!(clear(&world, jetty, jetty));
            assert!(world.water_at(jetty + Vec2::X * 2.).is_some());
        }
    }

    #[test]
    fn sukhothai_gates_and_island_match_the_reservoir() {
        let w = region();
        let center = Vec2::new(-128., -256.);
        for (axis, distance) in [
            (Vec2::X, 34.),
            (-Vec2::X, 34.),
            (Vec2::Y, 30.),
            (-Vec2::Y, 24.),
        ] {
            let gate = center + axis * distance;
            assert!(clear(&w, gate - axis * 3., gate + axis * 3.));
            assert!(!clear(&w, gate + axis.perp() * 6., gate + axis.perp() * 6.));
        }
        let shore = Vec2::new(-150., -260.);
        let island = Vec2::new(-150., -267.25);
        assert!(clear(&w, shore, island));
        for side in [-2., 2.] {
            assert!(!clear(&w, shore + Vec2::X * side, island + Vec2::X * side));
        }
        assert!(w.water_at(Vec2::new(-111., -237.)).is_some());
        assert!(w.water_at(Vec2::new(-111., -244.65)).is_none());
    }

    #[test]
    fn chiang_mai_fifth_gate_opens_a_second_lane_across_the_southern_moat() {
        let world = region();
        for name in [
            "chang_phueak",
            "suan_dok",
            "tha_phae",
            "chiang_mai_gate",
            "saen_pung",
        ] {
            let gate = world.districts.iter().find(|d| d.id == name).unwrap();
            assert!(walkable(&world, gate.entry), "{name}");
        }
        let x = -271.;
        // The rice entrance, deck, brick gateway and narrow residential alley.
        assert!(clear(&world, Vec2::new(x, -464.), Vec2::new(x, -501.)));
        for offset in [-1.75, 1.75] {
            assert!(clear(
                &world,
                Vec2::new(x + offset, -470.),
                Vec2::new(x + offset, -485.)
            ));
        }
        for offset in [-3., 3.] {
            assert!(!walkable(&world, [x + offset, -482.]));
            assert!(world.water_at(Vec2::new(x + offset, -475.)).is_some());
        }
    }

    #[test]
    fn moat_walls_bridges_and_summit() {
        let w = region();
        let p = Vec2::new(-256., -512.);
        for axis in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            assert!(clear(&w, p + axis * 24., p + axis * 45.));
            let offset = axis.perp() * 8.;
            for radius in [30., 37.] {
                assert!(!walkable(&w, (p + axis * radius + offset).to_array()));
            }
        }
        let peak = Vec2::new(128., -523.);
        assert_eq!(w.height(peak + Vec2::Y * 5.), 10.);
        assert_eq!(w.height(peak + Vec2::Y * 14.), 5.);
        assert_eq!(w.height(peak + Vec2::Y * 23.), 0.);
        for side in [-1., 1.] {
            for x in [-1.22, 0., 1.22] {
                let axis = peak + Vec2::X * x;
                assert!(clear(
                    &w,
                    axis + Vec2::Y * side * 25.,
                    axis + Vec2::Y * side * 5.
                ));
            }
        }
        let mut trees = 0;
        for o in w
            .objects
            .iter()
            .filter(|o| o.prefab == "champa" || o.prefab == "phousi-bank")
        {
            let p = Vec3::from_array(o.position);
            assert!((p.y - w.height(p.xz())).abs() < 0.001, "{}", o.id);
            if o.prefab == "champa" {
                trees += 1;
            }
        }
        assert_eq!(trees, 8);
    }
    #[test]
    fn walks_reacquire_residents_after_streaming_and_stop_in_reach() {
        let w = region();
        for npc in w.objects.iter().filter(|o| o.patrol.is_some()) {
            let mut path = Patrol::new(&w, npc).unwrap().unwrap();
            let mut here = Vec2::new(0., 12.);
            let mut target = MoveTarget::default();
            let mut route = Route::default();
            target.visit(&w, here, path.position, Some(&npc.id));
            let initial = target.point();
            path.advance(5.);
            target.refresh(&w, here, |_| None);
            assert_eq!(target.point(), initial);
            // Budget for the actual walk from Bangkok plus time to intercept
            // a moving resident once their district enters the snapshot.
            route.plan(&w, here, initial.unwrap().xz());
            let travel_ticks = (route.remaining_distance(here) / (SPEED * 0.05)).ceil() as usize;
            for _ in 0..travel_ticks + 600 {
                path.advance(0.05);
                target.refresh(&w, here, |id| {
                    assert_eq!(id, npc.id);
                    (here.distance(path.position) <= 96.).then_some(path.position)
                });
                here = route.advance(&w, here, Vec2::ZERO, target.point().map(|p| p.xz()), 0.05);
                if route.finished() {
                    break;
                }
            }
            assert!(
                route.finished() && here.distance(path.position) < 2.3,
                "{} at {:?}, ended at {:?}",
                npc.id,
                path.position,
                here
            );
            target.set(Some(Vec3::ZERO));
            target.refresh(&w, here, |_| panic!("Clicking ground must stop the visit"));
            assert_eq!(target.point(), Some(Vec3::ZERO));
        }
    }

    #[test]
    fn training_and_quest_pins_land_on_walkable_ground_in_reach() {
        let w = region();
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        for o in &w.objects {
            let Some(primary) = o.interaction.as_ref() else {
                continue;
            };
            let goal = Vec3::from_array(o.position).xz();
            for origin in [Vec2::ZERO, goal + Vec2::Y, goal - Vec2::Y] {
                let p = w
                    .beside(origin, goal, o.collision_radius)
                    .unwrap_or_else(|| panic!("No landing by {}", o.id));
                assert_eq!(Some(p), w.arrival(p.xz().to_array()));
                for id in std::iter::once(primary).chain(&o.alternatives) {
                    let def = game.interactions.iter().find(|d| &d.id == id).unwrap();
                    assert!(
                        p.xz().distance(goal) <= def.range(o.collision_radius),
                        "Out of reach at {}",
                        o.id
                    );
                }
            }
        }
    }

    #[test]
    fn map_sites_have_valid_landings_in_interaction_range() {
        let world = region();
        for obj in world.objects.iter().filter(|o| o.interaction.is_some()) {
            let goal = Vec3::from_array(obj.position).xz();
            for from in world.districts.iter().filter(|d| d.city) {
                let arrival = world
                    .beside(Vec2::from_array(from.entry), goal, obj.collision_radius)
                    .unwrap_or_else(|| panic!("No landing beside {}", obj.id));
                assert!(
                    arrival.xz().distance(goal) <= 4.5,
                    "Out of reach at {}",
                    obj.id
                );
                assert_eq!(world.arrival(arrival.xz().to_array()), Some(arrival));
            }
        }
    }
    #[test]
    fn chart_landing_checks_water_height_and_bounds() {
        let world = region();
        let water = Vec2::new(43., 20.);
        assert!(world.arrival(water.to_array()).is_none());
        let bank = world.chart_landing(water).unwrap();
        assert!(bank.xz().distance(water) <= 12.);
        assert_eq!(world.arrival(bank.xz().to_array()), Some(bank));
        assert_eq!(
            world.chart_landing(Vec2::new(128., -518.)),
            Some(Vec3::new(128., 10., -518.))
        );
        assert!(world.chart_landing(Vec2::NAN).is_none());
        assert!(world.chart_landing(Vec2::new(321., 0.)).is_none());
    }
    #[test]
    fn negative_chunk_boundaries_and_outer_limits() {
        assert_eq!(chunk(Vec2::new(-64., 63.99)), IVec2::ZERO);
        assert_eq!(chunk(Vec2::new(-64.1, 64.)), IVec2::new(-1, 1));
        let world = region();
        assert!(!walkable(&world, [-577., 0.]));
        assert!(!walkable(&world, [0., 577.]));
        assert!(!walkable(&world, [321., 0.]));
        assert!(!walkable(&world, [0., -833.]));
    }
}
