//! Pick the geometry that was on screen when the player pressed the mouse.
//! Resource scenes may change wholesale or move individual pieces each frame.
use super::WorldInteractable;
use bevy::{
    camera::primitives::Aabb,
    mesh::Indices,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
    prelude::*,
};

#[derive(Component, Default)]
pub(crate) struct ResourcePick(Vec<Part>);

struct Part {
    id: AssetId<Mesh>,
    pose: GlobalTransform,
    bounds: Aabb,
}

// PreUpdate sees the last rendered transforms and propagated visibility, even
// if an incoming snapshot changes the station during this frame's Update.
pub(super) fn sync(
    mut roots: Query<(
        Entity,
        &mut ResourcePick,
        &mut WorldInteractable,
        &GlobalTransform,
    )>,
    children: Query<&Children>,
    meshes: Query<(&Mesh3d, &GlobalTransform, &InheritedVisibility, &Aabb)>,
) {
    for (root, mut pick, mut target, base) in &mut roots {
        pick.0.clear();
        let mut height = 0.0f32;
        for child in children.iter_descendants(root) {
            let Ok((mesh, pose, visible, bounds)) = meshes.get(child) else {
                continue;
            };
            if !visible.get() {
                continue;
            }
            let matrix = pose.affine();
            let top = matrix.transform_point3a(bounds.center).y
                + matrix.matrix3.row(1).abs().dot(bounds.half_extents);
            height = height.max(top - base.translation().y);
            pick.0.push(Part {
                id: mesh.id(),
                pose: *pose,
                bounds: *bounds,
            });
        }
        // Labels and quest books should follow the stump, too.
        if height != target.pick_size.y {
            target.pick_size.y = height;
        }
    }
}

impl ResourcePick {
    pub(crate) fn hit(&self, ray: &Ray3d, meshes: &Assets<Mesh>) -> Option<f32> {
        self.0
            .iter()
            .filter_map(|part| {
                let Aabb {
                    center,
                    half_extents: r,
                } = part.bounds;
                // Reject whole pieces before looking at any vertices.
                super::super::pointer::box_hit(
                    ray,
                    &part.pose,
                    [
                        center.x,
                        center.y - r.y,
                        center.z,
                        2. * r.x,
                        2. * r.y,
                        2. * r.z,
                    ],
                )?;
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
    fn cutting_and_regrowth_swap_the_actual_click_surface() {
        let mut app = App::new();
        app.add_systems(Update, sync);
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(Cuboid::default());
        let world = app.world_mut();
        let root = world
            .spawn((
                ResourcePick::default(),
                GlobalTransform::IDENTITY,
                WorldInteractable {
                    stock_resource: None,
                    repeat: false,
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
        let stump = part(0.4, InheritedVisibility::HIDDEN);
        let ray = |y| Ray3d::new(Vec3::new(0., y, 5.), Dir3::NEG_Z);
        for cut in [false, true, false] {
            for (entity, visible) in [(full, !cut), (stump, cut)] {
                app.world_mut().entity_mut(entity).insert(if visible {
                    InheritedVisibility::VISIBLE
                } else {
                    InheritedVisibility::HIDDEN
                });
            }
            app.update();
            let pick = app.world().get::<ResourcePick>(root).unwrap();
            assert_eq!(pick.hit(&ray(2.), &meshes).is_some(), !cut);
            assert!(pick.hit(&ray(0.2), &meshes).is_some());
            let label = app
                .world()
                .get::<WorldInteractable>(root)
                .unwrap()
                .pick_size
                .y;
            assert_eq!(label, if cut { 0.4 } else { 4. });
        }
    }
}
