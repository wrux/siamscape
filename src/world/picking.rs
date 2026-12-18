//! Pick the geometry that was on screen when the player pressed the mouse.
//! Animated bodies, worn items and resource variants can all change between frames.
use super::WorldInteractable;
use bevy::{
    camera::primitives::Aabb,
    mesh::Indices,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
    prelude::*,
    shape::{Aabb3d, RayCast3d},
};

#[derive(Component, Default)]
pub(crate) struct VisiblePick {
    parts: Vec<Part>,
    body: Option<Entity>,
}

impl VisiblePick {
    // Only the skeleton and worn items belong to a character's silhouette.
    // Held tools, thrown hoops and spell particles are siblings of the hips.
    pub(crate) fn character(hips: Entity) -> Self {
        Self {
            body: Some(hips),
            ..default()
        }
    }
}

struct Part {
    id: AssetId<Mesh>,
    pose: GlobalTransform,
    bounds: Aabb3d,
}

// PreUpdate sees the last rendered transforms and propagated visibility, even
// if an incoming snapshot changes the station during this frame's Update.
pub(super) fn sync(
    mut roots: Query<
        (
            Entity,
            &mut VisiblePick,
            Option<&mut WorldInteractable>,
            &GlobalTransform,
        ),
        Without<crate::game::Player>,
    >,
    children: Query<&Children>,
    meshes: Query<(&Mesh3d, &GlobalTransform, &InheritedVisibility, &Aabb)>,
) {
    for (root, mut pick, target, base) in &mut roots {
        pick.parts.clear();
        let mut height = 0.0f32;
        for child in children.iter_descendants(pick.body.unwrap_or(root)) {
            let Ok((mesh, pose, visible, bounds)) = meshes.get(child) else {
                continue;
            };
            if !visible.get() {
                continue;
            }
            let matrix = pose.affine();
            let center = matrix.transform_point3a(bounds.center);
            let extent = matrix.matrix3.abs() * bounds.half_extents;
            height = height.max(center.y + extent.y - base.translation().y);
            pick.parts.push(Part {
                id: mesh.id(),
                pose: *pose,
                bounds: Aabb3d::new(center, extent),
            });
        }
        // Labels and quest books should follow the stump, too.
        // Keep character labels steady during steps, bows and gestures.
        if pick.body.is_none()
            && let Some(mut target) = target
            && height != target.pick_size.y
        {
            target.pick_size.y = height;
        }
    }
}

impl VisiblePick {
    pub(crate) fn hit(&self, ray: &Ray3d, meshes: &Assets<Mesh>) -> Option<f32> {
        let cast = RayCast3d::from_ray(*ray, f32::INFINITY);
        self.parts
            .iter()
            .filter_map(|part| {
                // Reject pieces in world space before inverting a transform or reading vertices.
                cast.aabb_intersection_at(&part.bounds)?;
                let mesh = meshes.get(part.id)?;
                let vertices = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
                let pose = part.pose.affine();
                let hit = match mesh.indices() {
                    Some(Indices::U16(ids)) => ray_mesh_intersection(
                        *ray,
                        &pose,
                        vertices,
                        None,
                        Some(ids),
                        None,
                        Backfaces::Cull,
                    ),
                    Some(Indices::U32(ids)) => ray_mesh_intersection(
                        *ray,
                        &pose,
                        vertices,
                        None,
                        Some(ids),
                        None,
                        Backfaces::Cull,
                    ),
                    None => ray_mesh_intersection::<u32>(
                        *ray,
                        &pose,
                        vertices,
                        None,
                        None,
                        None,
                        Backfaces::Cull,
                    ),
                };
                hit.map(|h| h.distance)
            })
            .min_by(f32::total_cmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posed_body_picks_limbs_and_worn_items_but_not_gaps_or_effects() {
        let mut app = App::new();
        app.add_systems(Update, sync);
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(Cuboid::default());
        let world = app.world_mut();
        let actor = world.spawn(GlobalTransform::IDENTITY).id();
        let hips = world.spawn(ChildOf(actor)).id();
        world.entity_mut(actor).insert(VisiblePick::character(hips));
        let mut part = |parent, x, y, scale: Vec3| {
            world
                .spawn((
                    ChildOf(parent),
                    Mesh3d(mesh.clone()),
                    GlobalTransform::from(Transform::from_xyz(x, y, 0.).with_scale(scale)),
                    Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
                    InheritedVisibility::VISIBLE,
                ))
                .id()
        };
        let torso = part(hips, 0., 1.3, Vec3::new(0.5, 0.8, 0.3));
        let sleeve = part(torso, 0.65, 1.5, Vec3::new(0.8, 0.15, 0.15));
        part(sleeve, 1.1, 1.5, Vec3::splat(0.15));
        part(actor, 1.5, 1.5, Vec3::splat(0.3));
        let hits = |app: &App, x, y| {
            let ray = Ray3d::new(Vec3::new(x, y, 4.), Dir3::NEG_Z);
            app.world()
                .get::<VisiblePick>(actor)
                .unwrap()
                .hit(&ray, &meshes)
                .is_some()
        };
        app.update();
        assert!(hits(&app, 0., 1.25));
        assert!(!hits(&app, 0.4, 1.25));
        assert!(hits(&app, 0.85, 1.5));
        assert!(hits(&app, 1.1, 1.5));
        assert!(!hits(&app, 1.5, 1.5));
        app.world_mut()
            .entity_mut(sleeve)
            .insert(GlobalTransform::from(
                Transform::from_xyz(0.36, 1.15, 0.)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.8, 0.15, 0.15)),
            ));
        app.update();
        assert!(!hits(&app, 0.85, 1.5));
        assert!(hits(&app, 0.4, 1.25));
        // A new outfit replaces the joint tree before its scenes finish loading.
        let replacement = app.world_mut().spawn(ChildOf(actor)).id();
        app.world_mut()
            .entity_mut(actor)
            .insert(VisiblePick::character(replacement));
        app.update();
        assert!(!hits(&app, 0., 1.25));
    }

    // Load the actual exported triangles so edits to branch positions, stump
    // heights or the placement of the hearth are covered by the picking test.
    fn placed_model(
        app: &mut App,
        meshes: &mut Assets<Mesh>,
        object: &crate::content::WorldObjectDefinition,
        model: &str,
    ) -> Entity {
        use bevy::{
            asset::RenderAssetUsages, gltf::gltf, render::render_resource::PrimitiveTopology,
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(model);
        let file = gltf::Gltf::open(path).unwrap();
        let pose = GlobalTransform::from(
            Transform::from_translation(object.position.into())
                .with_rotation(Quat::from_rotation_y(object.yaw)),
        );
        let root = app.world_mut().spawn((VisiblePick::default(), pose)).id();
        for primitive in file.meshes().flat_map(|mesh| mesh.primitives()) {
            let reader = primitive.reader(|_| file.blob.as_deref());
            let points: Vec<_> = reader.read_positions().unwrap().collect();
            let indices = reader.read_indices().unwrap().into_u32().collect();
            let bounds = primitive.bounding_box();
            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
            .with_inserted_indices(Indices::U32(indices));
            app.world_mut().spawn((
                ChildOf(root),
                Mesh3d(meshes.add(mesh)),
                pose,
                InheritedVisibility::VISIBLE,
                Aabb::from_min_max(bounds.min.into(), bounds.max.into()),
            ));
        }
        root
    }

    #[test]
    fn buffalo_bend_hearth_is_exposed_after_cutting_the_bamboo() {
        let world: crate::content::WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let prefabs: Vec<crate::content::PrefabDefinition> =
            ron::from_str(include_str!("../../assets/definitions/prefabs.ron")).unwrap();
        let station = |id: &str| {
            let obj = world.objects.iter().find(|o| o.id == id).unwrap();
            (obj, prefabs.iter().find(|p| p.id == obj.prefab).unwrap())
        };
        let (stand, bamboo) = station("bend_bamboo");
        let (fire, hearth) = station("bend_fire");
        let mut app = App::new();
        app.add_systems(Update, sync);
        let mut meshes = Assets::default();
        let full = placed_model(
            &mut app,
            &mut meshes,
            stand,
            bamboo.model.as_deref().unwrap(),
        );
        let low = placed_model(
            &mut app,
            &mut meshes,
            stand,
            bamboo.cutaway_model.as_deref().unwrap(),
        );
        let cut = placed_model(
            &mut app,
            &mut meshes,
            stand,
            bamboo.depleted_model.as_deref().unwrap(),
        );
        let stove = placed_model(
            &mut app,
            &mut meshes,
            fire,
            hearth.model.as_deref().unwrap(),
        );
        app.update();
        let origin = Vec3::from_array(stand.position);
        let target = Vec3::from_array(fire.position) + Vec3::Y * 0.45;
        let eye = origin + (origin - target) * 1.25 + Vec3::Y * 6.;
        let hits = |entity, point: Vec3| {
            let ray = Ray3d::new(eye, Dir3::new(point - eye).unwrap());
            app.world()
                .get::<VisiblePick>(entity)
                .unwrap()
                .hit(&ray, &meshes)
        };
        let stove_depth = hits(stove, target).expect("the ray must reach the hearth");
        assert!(hits(full, target).is_some_and(|d| d < stove_depth));
        assert_eq!(hits(low, target), None);
        assert_eq!(hits(cut, target), None);
        assert!(hits(cut, origin + Vec3::Y * 0.2).is_some());
    }

    #[test]
    fn cutting_and_regrowth_swap_the_actual_click_surface() {
        let mut app = App::new();
        app.add_systems(Update, sync);
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(Cuboid::default());
        let world = app.world_mut();
        let root = world
            .spawn((
                VisiblePick::default(),
                GlobalTransform::IDENTITY,
                WorldInteractable {
                    stock_resource: None,
                    batch: default(),
                    radius: 2.,
                    pick_size: Vec3::ZERO,
                    extra_pick_boxes: vec![],
                    object_id: "bend_bamboo".into(),
                    interaction_id: "cut_bamboo".into(),
                    name: "Bamboo".into(),
                },
            ))
            .id();
        let mut part = |height, visible| {
            let pose =
                Transform::from_xyz(0., height * 0.5, 0.).with_scale(Vec3::new(1., height, 1.));
            world
                .spawn((
                    ChildOf(root),
                    Mesh3d(mesh.clone()),
                    GlobalTransform::from(pose),
                    Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
                    visible,
                ))
                .id()
        };
        let full = part(4., InheritedVisibility::VISIBLE);
        let low = part(1.2, InheritedVisibility::HIDDEN);
        let stump = part(0.4, InheritedVisibility::HIDDEN);
        // The Bamboo Hearth is behind the culms at Buffalo Bend.
        let hearth = world
            .spawn((VisiblePick::default(), GlobalTransform::IDENTITY))
            .id();
        world.spawn((
            ChildOf(hearth),
            Mesh3d(mesh.clone()),
            GlobalTransform::from(Transform::from_xyz(0., 0.5, -9.)),
            Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
            InheritedVisibility::VISIBLE,
        ));
        let ray = |y| Ray3d::new(Vec3::new(0., y, 5.), Dir3::NEG_Z);
        // Orbit, cut, orbit again while depleted, then regrow behind the player.
        for (cut, lowered) in [
            (false, false),
            (false, true),
            (true, true),
            (true, false),
            (true, true),
            (false, true),
            (false, false),
        ] {
            for (entity, visible) in [
                (full, !cut && !lowered),
                (low, !cut && lowered),
                (stump, cut),
            ] {
                app.world_mut().entity_mut(entity).insert(if visible {
                    InheritedVisibility::VISIBLE
                } else {
                    InheritedVisibility::HIDDEN
                });
            }
            app.update();
            let pick = app.world().get::<VisiblePick>(root).unwrap();
            assert_eq!(pick.hit(&ray(2.), &meshes).is_some(), !cut && !lowered);
            assert_eq!(pick.hit(&ray(0.9), &meshes).is_some(), !cut);
            assert!(pick.hit(&ray(0.2), &meshes).is_some());
            let nearest = |height| {
                [hearth, root]
                    .into_iter()
                    .filter_map(|entity| {
                        let pick = app.world().get::<VisiblePick>(entity)?;
                        Some((pick.hit(&ray(height), &meshes)?, entity))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, entity)| entity)
            };
            assert_eq!(nearest(0.9), Some(if cut { hearth } else { root }));
            assert_eq!(nearest(0.2), Some(root));
            let label = app
                .world()
                .get::<WorldInteractable>(root)
                .unwrap()
                .pick_size
                .y;
            assert_eq!(
                label,
                if cut {
                    0.4
                } else if lowered {
                    1.2
                } else {
                    4.
                }
            );
        }
    }
}
