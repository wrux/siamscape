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
