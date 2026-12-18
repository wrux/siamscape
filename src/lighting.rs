use crate::{
    content::{LampDefinition, LampKind},
    game::{FollowCamera, Player},
    network::NetworkClient,
};
use bevy::{
    asset::RenderAssetUsages, light::NotShadowCaster, prelude::*,
    render::render_resource::PrimitiveTopology,
};

mod horizon;

pub fn install(app: &mut App) {
    app.insert_resource(Graphics::load())
        .init_resource::<Daylight>()
        .add_systems(Startup, horizon::spawn)
        .add_systems(
            PostUpdate,
            (
                apply_graphics,
                advance,
                lamp_frames,
                illuminate,
                horizon::follow,
                daylight_effects,
            )
                .chain()
                .before(TransformSystems::Propagate),
        );
}

#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub enum Graphics {
    Full = 0,
    Balanced = 1,
    Fast = 2,
}

impl Graphics {
    fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        match crate::browser::siamGraphics() {
            1 => return Self::Balanced,
            2 => return Self::Fast,
            _ => (),
        }
        Self::Full
    }

    pub fn select(&mut self, mode: Self) {
        if *self != mode {
            *self = mode;
            #[cfg(target_arch = "wasm32")]
            crate::browser::siamSaveGraphics(mode as u32);
        }
    }

    fn light_reach(self) -> f32 {
        match self {
            Self::Full => 24.,
            Self::Balanced => 16.,
            Self::Fast => 10.,
        }
    }
}

fn apply_graphics(
    graphics: Res<Graphics>,
    mut samples: Single<&mut Msaa, With<FollowCamera>>,
    mut sun: Single<&mut DirectionalLight>,
) {
    if graphics.is_changed() {
        **samples = if *graphics == Graphics::Full {
            Msaa::Sample4
        } else {
            Msaa::Off
        };
        sun.shadow_maps_enabled = *graphics != Graphics::Fast;
    }
}

// Transparent meshes still have a draw cost at zero alpha. Include new
// chunks that stream in while the current light level stays unchanged.
#[derive(Component)]
struct NightEffect;

fn daylight_effects(sky: Res<Daylight>, mut effects: Query<&mut Visibility, With<NightEffect>>) {
    let visible = if sky.darkness > 0. {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut effects {
        visibility.set_if_neq(visible);
    }
}

#[derive(Default, Clone, Copy)]
enum Mode {
    #[default]
    World,
    Night,
    Day,
}
#[derive(Resource, Default)]
pub struct Daylight {
    mode: Mode,
    tick: u64,
    darkness: f32,
}
const DAY_TICKS: u64 = 32 * 60 * 20;
fn minutes(tick: u64) -> u64 {
    (1005 + tick % DAY_TICKS * 1440 / DAY_TICKS) % 1440
}
fn night(minute: u64) -> f32 {
    let t = ((minute.abs_diff(720) as f32 - 255.) / 180.).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Daylight {
    pub fn label(&self) -> String {
        let m = minutes(self.tick);
        match self.mode {
            Mode::World => format!("{:02}:{:02}", m / 60, m % 60),
            Mode::Day => "Day".into(),
            Mode::Night => "Night".into(),
        }
    }
}
fn advance(
    mut sky: ResMut<Daylight>,
    network: Res<NetworkClient>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
) {
    if keys.just_pressed(KeyCode::KeyL) {
        sky.mode = match sky.mode {
            Mode::World => Mode::Night,
            Mode::Night => Mode::Day,
            Mode::Day => Mode::World,
        };
    }
    sky.tick = network
        .tick
        .unwrap_or_else(|| (time.elapsed_secs_f64() * 20.) as u64);
    let target = match sky.mode {
        Mode::World => night(minutes(sky.tick)),
        Mode::Night => 1.,
        Mode::Day => 0.,
    };
    let delta = target - sky.darkness;
    sky.darkness += if delta.abs() < 0.001 {
        delta
    } else {
        delta * (1. - (-4. * time.delta_secs()).exp())
    };
}

#[derive(Resource)]
pub struct LampArt {
    globe: Handle<Mesh>,
    pane: Handle<Mesh>,
    glow: Handle<Mesh>,
    ripple: Handle<Mesh>,
    amber: Handle<StandardMaterial>,
    jade: Handle<StandardMaterial>,
}
#[derive(Component)]
struct Halo {
    anchor: Vec3,
    offset: f32,
}
#[derive(Component)]
struct Reflection(Vec3);

// The parent can rock, rotate or travel before transform propagation. Sample
// it once for all attached effects so they share the current frame's pose.
#[derive(Component, Default)]
struct LampFrame(Transform);

fn lamp_frames(
    sky: Res<Daylight>,
    transforms: bevy::transform::helper::TransformHelper,
    mut hosts: Query<(Entity, &mut LampFrame)>,
) {
    if sky.darkness == 0. {
        return;
    }
    for (entity, mut frame) in &mut hosts {
        if let Ok(global) = transforms.compute_global_transform(entity) {
            let pose = global.compute_transform();
            if frame.0 != pose {
                frame.0 = pose;
            }
        }
    }
}

fn ripple_pose(host: Transform, anchor: Vec3, yaw: f32, seconds: f32) -> Transform {
    let mut at = host.transform_point(anchor);
    // Water in the regional meshes crests at 0.010, with glints at 0.013.
    at.y = 0.018;
    let wave = (seconds * 3. + at.z).sin();
    let inverse = host.rotation.inverse();
    Transform {
        translation: inverse * (at - host.translation),
        rotation: inverse
            * Quat::from_rotation_y(yaw)
            * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        scale: Vec3::new(1. + wave * 0.2, 1. - wave * 0.13, 1.),
    }
}

#[derive(Component)]
struct Power {
    anchor: Vec3,
    lumens: f32,
}

// Vertex alpha gives a soft falloff without a texture or a fullscreen bloom pass.
fn effect_mesh(water: bool) -> Mesh {
    let mut points = Vec::new();
    let mut colors = Vec::new();
    let mut point = |x: f32, y: f32, a: f32| {
        points.push([x, y, 0.]);
        colors.push([1f32, 1., 1., a]);
    };
    if water {
        for i in 0..15 {
            let t = i as f32 / 15.;
            let x = (i as f32 * 7.9).cos() * 0.12;
            let y = -t * 1.85;
            let w = (0.08 + 0.27 * (i as f32 * 2.4).sin().abs()) * (1. - t * 0.65);
            for sign in [-1., 1.] {
                point(x - w * sign, y, 0.);
                point(x, y - 0.05 * sign, 0.6 * (1. - t));
                point(x + w * sign, y, 0.);
            }
        }
    } else {
        for i in 0..24 {
            let a = std::f32::consts::TAU / 24.;
            let u = Vec2::from_angle(i as f32 * a);
            let v = Vec2::from_angle((i + 1) as f32 * a);
            for band in [0., 0.15, 0.3, 0.52, 0.75, 1.].windows(2) {
                let (r, s) = (band[0], band[1]);
                for (d, k) in [(u, r), (u, s), (v, s), (u, r), (v, s), (v, r)] {
                    point(d.x * k, d.y * k, 0.85 * (1f32 - k).powi(3));
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0f32, 0., 1.]; points.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
}
impl LampArt {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut paint = |base_color| {
            materials.add(StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Add,
                base_color,
                ..default()
            })
        };
        Self {
            globe: meshes.add(Sphere::new(1.).mesh().uv(16, 10)),
            pane: meshes.add(Rectangle::new(1.14, 1.44)),
            glow: meshes.add(effect_mesh(false)),
            ripple: meshes.add(effect_mesh(true)),
            amber: paint(Color::linear_rgba(1., 0.44, 0.08, 0.)),
            jade: paint(Color::linear_rgba(0.1, 0.85, 1., 0.)),
        }
    }
    pub fn spawn(&self, commands: &mut Commands, parent: Entity, lamps: &[LampDefinition]) {
        if lamps.is_empty() {
            return;
        }
        commands.entity(parent).insert(LampFrame::default());
        for lamp in lamps {
            let anchor = Vec3::from_array(lamp.position);
            let spirit = lamp.kind == LampKind::Spirit;
            let mat = MeshMaterial3d(if spirit {
                self.jade.clone()
            } else {
                self.amber.clone()
            });
            let mut host = commands.entity(parent);
            if lamp.lumens > 0. {
                host.with_child((
                    Power {
                        anchor,
                        lumens: lamp.lumens,
                    },
                    PointLight {
                        color: if spirit {
                            Color::srgb(0.2, 0.9, 1.)
                        } else {
                            Color::srgb(1., 0.61, 0.29)
                        },
                        intensity: 0.,
                        range: 9.,
                        radius: 0.3,
                        ..default()
                    },
                    Transform::from_translation(anchor),
                    Visibility::Hidden,
                ));
            }
            if matches!(lamp.kind, LampKind::Paper | LampKind::Window) {
                let (mesh, scale) = if lamp.kind == LampKind::Paper {
                    (&self.globe, Vec3::new(0.365, 0.407, 0.365))
                } else {
                    (&self.pane, Vec3::ONE)
                };
                host.with_child((
                    NightEffect,
                    Mesh3d(mesh.clone()),
                    mat.clone(),
                    NotShadowCaster,
                    Transform::from_translation(anchor).with_scale(scale * lamp.size),
                ));
            }
            host.with_child((
                Halo {
                    anchor,
                    offset: 0.38 * lamp.size,
                },
                NightEffect,
                Mesh3d(self.glow.clone()),
                mat.clone(),
                NotShadowCaster,
                Transform::from_scale(Vec3::splat(1.55 * lamp.size)),
            ));
            if lamp.reflection {
                let [x, z] = lamp.reflection_offset;
                host.with_child((
                    Reflection(anchor + Vec3::new(x, 0., z)),
                    NightEffect,
                    Mesh3d(self.ripple.clone()),
                    mat,
                    NotShadowCaster,
                    Transform::default(),
                ));
            }
        }
    }
}

fn illuminate(
    graphics: Res<Graphics>,
    sky: Res<Daylight>,
    time: Res<Time>,
    art: Res<LampArt>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun: Single<&mut DirectionalLight>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear: ResMut<ClearColor>,
    camera: Single<
        (&Transform, &mut DistanceFog),
        (With<FollowCamera>, Without<Halo>, Without<Reflection>),
    >,
    player: Single<&Transform, (With<Player>, Without<Halo>, Without<Reflection>)>,
    frames: Query<&LampFrame>,
    mut lights: Query<(&ChildOf, &Power, &mut PointLight, &mut Visibility)>,
    mut halos: Query<(&ChildOf, &Halo, &mut Transform), Without<Reflection>>,
    mut water: Query<(&ChildOf, &Reflection, &mut Transform)>,
    mut last: Local<Option<f32>>,
) {
    let d = sky.darkness;
    let (view, mut fog) = camera.into_inner();
    if *last != Some(d) {
        *last = Some(d);
        let dusk = 4. * d * (1. - d);
        sun.illuminance = 14000. - 12400. * d;
        sun.color = Color::WHITE
            .mix(&Color::srgb(0.46, 0.62, 1.), d)
            .mix(&Color::srgb(1., 0.63, 0.34), dusk * 0.8);
        ambient.color = Color::srgb(1., 0.86, 0.68).mix(&Color::srgb(0.48, 0.59, 1.), d);
        ambient.brightness = 320. - 180. * d;
        let blue = Color::srgb(0.08, 0.105, 0.215);
        fog.color = Color::srgb(0.71, 0.81, 0.84)
            .mix(&blue, d)
            .mix(&Color::srgb(0.9, 0.51, 0.39), 0.55 * dusk);
        clear.0 = Color::srgb(0.64, 0.78, 0.83).mix(&blue, d);
        for mat in [&art.amber, &art.jade] {
            materials
                .get_mut(mat)
                .unwrap()
                .base_color
                .set_alpha((d * 1.5).min(1.));
        }
    }
    for (parent, power, mut light, mut visibility) in &mut lights {
        let Ok(frame) = frames.get(parent.parent()) else {
            continue;
        };
        let source = frame.0.transform_point(power.anchor);
        let fade =
            ((graphics.light_reach() - source.distance(player.translation)) / 7.).clamp(0., 1.);
        let intensity = power.lumens * d * fade;
        if light.intensity != intensity {
            light.intensity = intensity;
            visibility.set_if_neq(if intensity > 0. {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
    if d == 0. {
        return;
    }
    for (parent, halo, mut transform) in &mut halos {
        let Ok(frame) = frames.get(parent.parent()) else {
            continue;
        };
        let rotation = frame.0.rotation.inverse() * view.rotation;
        if transform.rotation != rotation || transform.translation == Vec3::ZERO {
            transform.rotation = rotation;
            transform.translation = halo.anchor + rotation * Vec3::Z * halo.offset;
        }
    }
    let yaw = view.rotation.to_euler(EulerRot::YXZ).0;
    for (parent, reflection, mut transform) in &mut water {
        let Ok(frame) = frames.get(parent.parent()) else {
            continue;
        };
        *transform = ripple_pose(frame.0, reflection.0, yaw, time.elapsed_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rocking_lamp_keeps_reflection_on_water_and_aligned_with_camera() {
        let anchor = Vec3::new(0., 1.1, 0.);
        for yaw in [0., 0.6, -1.9] {
            for distance in [0., 3.8, 7.6] {
                let host = Transform::from_xyz(-111., 0.08, -241.75 + distance)
                    .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.24, 0.05, -0.08));
                let ripple = host * ripple_pose(host, anchor, yaw, 1.);
                assert!(
                    ripple
                        .translation
                        .xz()
                        .distance(host.transform_point(anchor).xz())
                        < 0.001
                );
                assert!((ripple.translation.y - 0.018).abs() < 0.0001);
                assert!((ripple.rotation * Vec3::Z).distance(Vec3::Y) < 0.0001);
                assert!(
                    (ripple.rotation * Vec3::NEG_Y).distance(Quat::from_rotation_y(yaw) * Vec3::Z)
                        < 0.0001
                );
            }
        }
    }
    #[test]
    fn server_day_wraps_at_midnight() {
        assert_eq!(minutes(0), 1005);
        assert_eq!(minutes(11600), 0);
        assert_eq!(minutes(DAY_TICKS), minutes(0));
        assert_eq!(minutes(u64::MAX), minutes(u64::MAX % DAY_TICKS));
    }
    #[test]
    fn dawn_and_dusk_are_symmetric() {
        assert_eq!(night(0), 1.);
        assert_eq!(night(720), 0.);
        assert_eq!(night(375), 0.5);
        assert_eq!(night(1065), 0.5);
    }
}
