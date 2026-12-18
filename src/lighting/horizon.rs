//! Distant relief outside playable chunks. Fixed compass bearings keep the
//! ridgelines anchored as the camera orbits and the nearby terrain streams.
use super::{FollowCamera, NotShadowCaster, PrimitiveTopology, RenderAssetUsages};
use bevy::prelude::*;

const SECTORS: usize = 256;
const NEAR: f32 = 84.;
const FAR: f32 = 86.;
const SKY: f32 = 88.;

#[derive(Component)]
pub(super) struct Horizon;

fn ridge(angle: f32, far: bool) -> f32 {
    let a = angle + if far { 2.07 } else { 0. };
    let wave = (a * 4.).sin() * 0.39
        + (a * 9.).cos() * 0.23
        + (a * 17.).cos() * 0.14
        + (a * 37.).sin() * 0.08
        + (a * 67.).sin() * 0.055;
    let relief = if far {
        14. + wave * 10.
    } else {
        8. + wave * 7.
    };
    // Leave the eastern Gulf open. Smoothly dip the hills to sea level.
    relief * (1. - angle.cos()).clamp(0.12, 1.)
}

fn skyline() -> Mesh {
    let mut points = Vec::with_capacity(30 * SECTORS);
    let mut colors = Vec::with_capacity(30 * SECTORS);
    let mut normals = Vec::with_capacity(30 * SECTORS);
    // Multiply by the current distance fog in linear colour space. The foot
    // of each ridge and the bottom of the sky use the exact mist colour.
    let haze = [1., 1., 1., 1.];
    let zenith = [0.36, 0.64, 0.89, 1.];
    for i in 0..SECTORS {
        let angle = |j: usize| std::f32::consts::TAU * (j % SECTORS) as f32 / SECTORS as f32;
        let a = angle(i);
        let b = angle(i + 1);
        let mut panel = |radius: f32, bottom: f32, top: [f32; 2], low, high| {
            for (theta, y, color) in [
                (a, bottom, low),
                (b, bottom, low),
                (b, top[1], high),
                (a, bottom, low),
                (b, top[1], high),
                (a, top[0], high),
            ] {
                let (s, c) = theta.sin_cos();
                points.push([c * radius, y, s * radius]);
                colors.push(color);
                normals.push([-c, 0., -s]);
            }
        };
        panel(SKY, -8., [0.; 2], haze, haze);
        panel(SKY, 0., [44.; 2], haze, zenith);
        panel(SKY, 44., [120.; 2], zenith, zenith);
        panel(
            FAR,
            0.,
            [ridge(a, true), ridge(b, true)],
            haze,
            [0.66, 0.79, 0.86, 1.],
        );
        panel(
            NEAR,
            0.,
            [ridge(a, false), ridge(b, false)],
            haze,
            [0.41, 0.63, 0.68, 1.],
        );
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Horizon,
        Mesh3d(meshes.add(skyline())),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
        NotShadowCaster,
        Transform::default(),
    ));
}

fn relief_scale(z: f32) -> f32 {
    // Low blue hills on the plain, stronger silhouettes north of Sukhothai.
    0.36 + 0.64 * ((-z - 170.) / 250.).clamp(0., 1.)
}

pub(super) fn follow(
    camera: Single<(&Transform, &DistanceFog), With<FollowCamera>>,
    mut horizon: Single<
        (&mut Transform, &MeshMaterial3d<StandardMaterial>),
        (With<Horizon>, Without<FollowCamera>),
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (view, fog) = *camera;
    let (transform, handle) = &mut *horizon;
    let p = view.translation;
    transform.translation = Vec3::new(p.x, 0., p.z);
    transform.scale.y = relief_scale(p.z);
    if materials
        .get(&handle.0)
        .is_some_and(|material| material.base_color != fog.color)
    {
        materials.get_mut(&handle.0).unwrap().base_color = fog.color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distant_relief_stays_outside_the_walkable_scene_and_inside_the_camera() {
        assert!(NEAR * (std::f32::consts::PI / SECTORS as f32).cos() > 83.);
        assert!(SKY < 90.);
        for far in [false, true] {
            assert!(ridge(0., far) < ridge(std::f32::consts::PI, far));
            for i in 0..SECTORS {
                let y = ridge(i as f32 * std::f32::consts::TAU / SECTORS as f32, far);
                assert!(y > 0. && y < 25.);
            }
        }
        assert!(relief_scale(-523.) > relief_scale(0.));
        assert_eq!(skyline().count_vertices(), 30 * SECTORS);
    }
}
