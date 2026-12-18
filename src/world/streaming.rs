//! Chunk membership is stable. Only the nearby batches inside each chunk own
//! live scene handles, lights and interactables.
use crate::{
    content::{ContentDatabase, WorldObjectDefinition},
    navigation::{CHUNK, chunk},
};
use bevy::prelude::*;
use std::collections::HashMap;

const CELL: f32 = 16.;
const LOAD: f32 = 96.;
const RELEASE: f32 = 116.;
const SMALL: f32 = 6.;

#[derive(Resource, Default)]
pub(crate) struct ChunkCache {
    pub(super) chunks: Vec<Chunk>,
    last: Option<Vec2>,
}

pub(super) struct Chunk {
    pub key: IVec2,
    bounds: Rect,
    pub batches: Vec<Batch>,
}

pub(super) struct Batch {
    bounds: Rect,
    pub indices: Vec<usize>,
    pub entity: Option<Entity>,
}

fn near(bounds: Rect, point: Vec2, distance: f32) -> bool {
    point.distance_squared(point.clamp(bounds.min, bounds.max)) <= distance * distance
}

impl Batch {
    fn new(bounds: Rect) -> Self {
        Self {
            bounds,
            indices: Vec::new(),
            entity: None,
        }
    }

    pub fn wanted(&self, point: Vec2) -> bool {
        near(
            self.bounds,
            point,
            if self.entity.is_some() { RELEASE } else { LOAD },
        )
    }
}

impl Chunk {
    pub fn relevant(&self, point: Vec2) -> bool {
        near(self.bounds, point, LOAD) || self.active()
    }

    fn active(&self) -> bool {
        self.batches.iter().any(|b| b.entity.is_some())
    }
}

fn footprint(db: &ContentDatabase, object: &WorldObjectDefinition) -> Rect {
    let pos = Vec3::from_array(object.position).xz();
    let mut bounds = Rect::from_center_half_size(pos, Vec2::splat(SMALL));
    if let Some(prefab) = db.prefabs.get(&object.prefab) {
        // A long bridge can have its origin on the far bank, and the
        // terrain it crosses may belong to a different chunk altogether.
        let (sin, cos) = object.yaw.sin_cos();
        for path in [&prefab.model, &prefab.cutaway_model, &prefab.depleted_model]
            .into_iter()
            .flatten()
        {
            if let Some(&[l, t, r, b]) = db.world.stream_bounds.get(path) {
                for (x, z) in [(l, t), (l, b), (r, t), (r, b)] {
                    bounds =
                        bounds.union_point(pos + Vec2::new(x * cos + z * sin, z * cos - x * sin));
                }
            }
        }
    }
    if let Some(patrol) = &object.patrol {
        for &waypoint in &patrol.points {
            bounds = bounds.union(Rect::from_center_half_size(
                Vec2::from_array(waypoint),
                Vec2::splat(SMALL),
            ));
        }
    }
    bounds
}

impl ChunkCache {
    pub(super) fn new(db: &ContentDatabase) -> Self {
        let mut cache = Self::default();
        let mut chunks = HashMap::new();
        let mut cells = HashMap::new();
        for (index, object) in db.world.objects.iter().enumerate() {
            let pos = Vec3::from_array(object.position).xz();
            let key = chunk(pos);
            let bounds = footprint(db, object);
            let i = *chunks.entry(key).or_insert_with(|| {
                let i = cache.chunks.len();
                cache.chunks.push(Chunk {
                    key,
                    bounds,
                    batches: Vec::new(),
                });
                i
            });
            let area = &mut cache.chunks[i];
            area.bounds = area.bounds.union(bounds);
            let batches = &mut area.batches;
            // Keep oversized landmarks independent. Loading a river edge
            // shouldn't pull in every house near its origin.
            let batch = if bounds.size().max_element() > CELL {
                batches.push(Batch::new(bounds));
                batches.len() - 1
            } else {
                *cells
                    .entry((i, (pos / CELL).floor().as_ivec2()))
                    .or_insert_with(|| {
                        batches.push(Batch::new(bounds));
                        batches.len() - 1
                    })
            };
            batches[batch].bounds = batches[batch].bounds.union(bounds);
            batches[batch].indices.push(index);
        }
        // The original market ground is built from primitives at runtime.
        if let Some(&i) = chunks.get(&IVec2::ZERO) {
            let floor = Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(CHUNK / 2.));
            cache.chunks[i].bounds = cache.chunks[i].bounds.union(floor);
            cache.chunks[i].batches.push(Batch::new(floor));
        }
        cache
    }

    pub(super) fn moved(&mut self, point: Vec2) -> bool {
        // The buffer beyond the fog is larger than this movement threshold.
        if self
            .last
            .is_some_and(|last| last.distance_squared(point) < 4.)
        {
            return false;
        }
        self.last = Some(point);
        true
    }

    pub fn count(&self) -> usize {
        self.chunks.iter().filter(|c| c.active()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> ContentDatabase {
        let mut db = ContentDatabase::default();
        db.world = ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let prefabs: Vec<crate::content::PrefabDefinition> =
            ron::from_str(include_str!("../../assets/definitions/prefabs.ron")).unwrap();
        db.prefabs = prefabs.into_iter().map(|p| (p.id.clone(), p)).collect();
        db
    }

    #[test]
    fn each_object_belongs_to_one_batch_and_nearby_scenery_is_present() {
        let db = content();
        let cache = ChunkCache::new(&db);
        let world = &db.world;
        let mut seen = vec![0; world.objects.len()];
        for area in &cache.chunks {
            for batch in &area.batches {
                for &i in &batch.indices {
                    seen[i] += 1;
                    let object = &world.objects[i];
                    assert_eq!(chunk(Vec3::from_array(object.position).xz()), area.key);
                    assert!(
                        batch
                            .bounds
                            .contains(Vec3::from_array(object.position).xz())
                    );
                    if let Some(patrol) = &object.patrol {
                        for &p in &patrol.points {
                            assert!(batch.bounds.contains(Vec2::from_array(p)));
                        }
                    }
                }
            }
        }
        assert!(seen.iter().all(|&count| count == 1));
        let (mut old_total, mut new_total) = (0, 0);
        for district in &world.districts {
            let point = Vec2::from_array(district.entry);
            let mut loaded = vec![false; world.objects.len()];
            for area in &cache.chunks {
                if !area.relevant(point) {
                    continue;
                }
                for batch in &area.batches {
                    if batch.wanted(point) {
                        for &i in &batch.indices {
                            loaded[i] = true;
                        }
                    }
                }
            }
            let mut old = 0;
            for (i, obj) in world.objects.iter().enumerate() {
                let p = Vec3::from_array(obj.position).xz();
                if p.distance(point) <= 90. {
                    assert!(loaded[i], "{} at {}", obj.id, district.id);
                }
                let key = chunk(p);
                // Reproduce the previous 3x3 chunk window and square preload.
                if (key - chunk(point)).abs().max_element() <= 1
                    && (key.as_vec2() * CHUNK - point).abs().max_element() <= CHUNK * 0.5 + 88.
                {
                    old += 1;
                }
            }
            let new = loaded.into_iter().filter(|&yes| yes).count();
            if district.city || district.id == "jade_pass" {
                println!("{}: {old} -> {new}", district.id);
            }
            old_total += old;
            new_total += new;
        }
        println!(
            "{} arrivals: {old_total} -> {new_total}",
            world.districts.len()
        );
        assert!(new_total < old_total);
    }

    #[test]
    fn rotated_tracks_and_far_banks_load_before_their_origins() {
        let db = content();
        let track = db
            .world
            .objects
            .iter()
            .find(|p| p.prefab == "track-64" && p.yaw.sin() > 0.99)
            .unwrap();
        let p = Vec3::from_array(track.position).xz();
        let bounds = footprint(&db, track);
        assert!(bounds.contains(p + Vec2::X * 64.));
        assert!(!bounds.contains(p + Vec2::Y * 64.));
        assert!(near(bounds, p + Vec2::X * 148., LOAD));
        let sea = db
            .world
            .objects
            .iter()
            .find(|p| p.prefab == "gulf-0-320")
            .unwrap();
        let edge = Vec3::from_array(sea.position).xz() + Vec2::new(64., 64.);
        assert!(footprint(&db, sea).contains(edge));
    }

    #[test]
    fn crossing_a_boundary_does_not_reload_a_live_batch() {
        let mut batch = Batch::new(Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(4.)));
        assert!(!batch.wanted(Vec2::X * 101.));
        assert!(batch.wanted(Vec2::X * 99.));
        batch.entity = Some(Entity::PLACEHOLDER);
        assert!(batch.wanted(Vec2::X * 101.));
        assert!(!batch.wanted(Vec2::X * 121.));
        let mut cache = ChunkCache::default();
        assert!(cache.moved(Vec2::ZERO));
        assert!(!cache.moved(Vec2::X));
        assert!(cache.moved(Vec2::X * 2.));
        assert!(cache.moved(Vec2::new(-512., -640.)));
    }
}
