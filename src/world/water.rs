//! A single translucent batch of short-lived highlights above the baked water.
//! Positions and phases are tied to world coordinates, independent of streaming.
use crate::{
    content::{ContentDatabase, Watercourse},
    game::Player,
    lighting::Graphics,
};
use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::NotShadowCaster,
    prelude::*, render::render_resource::PrimitiveTopology,
};

#[derive(Component)]
pub(super) struct Ripples;

pub(super) fn spawn(commands: &mut Commands, materials: &mut Assets<StandardMaterial>) {
    commands.spawn((
        Ripples,
        Mesh3d::default(),
        MeshMaterial3d(materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.,
            reflectance: 0.,
            ..default()
        })),
        Visibility::Hidden,
        NotShadowCaster,
        // The mesh is rewritten in world space as the player moves.
        NoFrustumCulling,
    ));
}

#[derive(Default)]
struct Surface {
    vertices: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl Surface {
    fn strip(&mut self, a: Vec2, b: Vec2, width: f32, alpha: f32) {
        if alpha < 0.01 {
            return;
        }
        let w = Vec2::X * width;
        for p in [a, b, b + w, a, b + w, a + w] {
            self.vertices.push([p.x, 0.049, p.y]);
            self.colors.push([0.78, 1., 0.94, alpha]);
        }
    }

    fn mesh(self) -> Mesh {
        let normals = vec![[0., 1., 0.]; self.vertices.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

fn fade(center: Vec2, p: Vec2, radius: f32) -> f32 {
    ((radius * radius - center.distance_squared(p)) / (0.48 * radius * radius)).clamp(0., 1.)
}

fn surface(paths: &[Watercourse], center: Vec2, radius: f32, time: f32) -> Surface {
    let mut out = Surface::default();
    for path in paths {
        for pair in path.banks.windows(2) {
            let [z, l, r] = pair[0];
            let [end, u, v] = pair[1];
            if end <= z
                || end < center.y - radius
                || z > center.y + radius
                || l.min(u) > center.x + radius
                || r.max(v) < center.x - radius
            {
                continue;
            }
            let banks = |row: f32| Vec2::new(l, r).lerp(Vec2::new(u, v), (row - z) / (end - z));
            if path.surf {
                let stretch = (1. + ((u - l) / (end - z)).powi(2)).sqrt().min(4.);
                for wave in 0..2 {
                    let phase = (time * 0.137 + wave as f32 * 0.5).fract();
                    let crest = |row: f32, x: f32| {
                        let distance = (1. - phase)
                            * (4.8
                                + 0.5 * (row * 0.53 + time).sin()
                                + 0.34 * (row * 1.34 - time).sin());
                        Vec2::new(x + distance * stretch, row)
                    };
                    let a = crest(z, l);
                    let b = crest(end, u);
                    let foam = (0.65
                        + 0.36 * (z * 0.64 - time).sin()
                        + 0.23 * (z * 1.41 + time * 1.7).sin())
                    .clamp(0., 1.);
                    let opacity =
                        foam * fade(center, a, radius) * (phase * std::f32::consts::PI).sin();
                    if a.x + stretch < r && b.x + stretch < v {
                        out.strip(a, b, stretch * (0.06 + 0.16 * foam), opacity * 0.82);
                        let tail = Vec2::X * stretch * 0.27;
                        out.strip(a + tail, b + tail, stretch * 0.49, opacity * 0.17);
                    }
                }
            }
            // Fixed two-metre cells. Fade out before each glint resets upstream.
            let low = (l.min(u).max(center.x - radius) / 2.).floor() as i32;
            let high = (r.max(v).min(center.x + radius) / 2.).ceil() as i32;
            for row in z as i32..end as i32 {
                for cell in low..high {
                    let seed = (row as f32 * 17.27 + cell as f32 * 37.19).sin();
                    let phase = (time * (0.39 + seed * 0.11) + seed * 93.).rem_euclid(1.);
                    let t = row as f32 + 0.08 + phase * 0.8;
                    let edge = banks(t);
                    let x = cell as f32 * 2.
                        + 0.51
                        + seed * 0.65
                        + if path.surf {
                            -phase * 0.69
                        } else {
                            (u - l) / (end - z) * (phase - 0.5) * 0.8
                        };
                    let p = Vec2::new(x, t);
                    let light = (phase * std::f32::consts::PI).sin().powi(3);
                    let width = (0.35 + seed * 0.15) * light;
                    if x > edge.x + 0.45 && x + width < edge.y - 0.45 {
                        out.strip(
                            p,
                            p + Vec2::new(0.07, 0.054),
                            width,
                            light * fade(center, p, radius) * 0.63,
                        );
                    }
                }
            }
        }
    }
    out
}

pub(super) fn animate(
    time: Res<Time>,
    graphics: Res<Graphics>,
    content: Res<ContentDatabase>,
    player: Single<&Transform, With<Player>>,
    mut batch: Single<(&mut Mesh3d, &mut Visibility), With<Ripples>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<f32>,
) {
    let now = time.elapsed_secs();
    let fast = *graphics == Graphics::Fast;
    if now - *last < if fast { 1. / 15. } else { 1. / 30. } {
        return;
    }
    *last = now;
    let water = surface(
        &content.world.watercourses,
        player.translation.xz(),
        if fast { 23. } else { 39. },
        now,
    );
    let (handle, visible) = &mut *batch;
    if water.vertices.is_empty() {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }
    visible.set_if_neq(Visibility::Inherited);
    if let Some(mut mesh) = meshes.get_mut(&handle.0) {
        *mesh = water.mesh();
    } else {
        handle.0 = meshes.add(water.mesh());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sloping_banks_contain_moving_water() {
        for surf in [true, false] {
            let paths = [Watercourse {
                banks: (-10..=10)
                    .map(|z| [z as f32, z as f32 * 1.5, z as f32 * 1.5 + 18.])
                    .collect(),
                surf,
            }];
            let first = surface(&paths, Vec2::ZERO, 39., 0.);
            assert!(!first.vertices.is_empty());
            for frame in 1..100 {
                let current = surface(&paths, Vec2::ZERO, 39., frame as f32 * 0.1);
                assert_ne!(current.vertices, first.vertices);
                assert_eq!(current.colors.len(), current.vertices.len());
                for [x, _, z] in current.vertices {
                    assert!((0.0..=18.).contains(&(x - 1.5 * z)));
                }
            }
            assert!(
                surface(&paths, Vec2::splat(100.), 39., 1.)
                    .vertices
                    .is_empty()
            );
        }
    }

    #[test]
    fn open_sea_cost_is_local_even_on_a_large_map() {
        let paths = [Watercourse {
            banks: (-500..500).map(|row| [row as f32, -500., 500.]).collect(),
            surf: true,
        }];
        let full = surface(&paths, Vec2::ZERO, 39., 2.);
        let fast = surface(&paths, Vec2::ZERO, 23., 2.);
        assert!(full.vertices.len() < 15000);
        assert!(fast.vertices.len() < full.vertices.len() / 2);
    }
}
