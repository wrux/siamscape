mod duelist;
mod hoist;
mod picking;
mod streaming;
mod water;
use bevy::prelude::*;
pub(crate) use picking::VisiblePick;
pub(crate) use streaming::ChunkCache;

use crate::content::{ContentDatabase, PrefabDefinition, ShapeDefinition, parse_color};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, picking::sync)
            .add_systems(Startup, setup_world.after(crate::content::load_definitions))
            .add_systems(
                Update,
                stream.after(crate::game::move_player).before(clear_view),
            )
            .add_systems(
                Update,
                (
                    drift,
                    water::animate.after(crate::game::move_player),
                    (animate_parts, hoist::animate).after(show_resources),
                    duelist::animate.after(animate_parts),
                ),
            )
            .add_systems(
                Update,
                show_resources
                    .after(stream)
                    .after(crate::game::work_feedback),
            )
            .add_systems(
                Update,
                (face_billboards, clear_view)
                    .chain()
                    .after(crate::game::move_player)
                    .before(crate::game::interact),
            );
    }
}

#[derive(Component, Clone)]
pub struct WorldInteractable {
    pub stock_resource: Option<String>,
    pub batch: crate::actions::Batch,
    pub radius: f32,
    pub pick_size: Vec3,
    pub extra_pick_boxes: Vec<[f32; 6]>,
    pub object_id: String,
    pub interaction_id: String,
    pub name: String,
}

#[derive(Component)]
pub struct BillboardVisual;

pub fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    content: Res<ContentDatabase>,
) {
    commands.insert_resource(ChunkCache::new(&content));
    water::spawn(&mut commands, &mut materials);
    let art = crate::lighting::LampArt::new(&mut meshes, &mut materials);
    commands.insert_resource(art);
    // Broad daylight with soft fill keeps the palette close to the supplied concept art.
    commands.spawn((
        DirectionalLight {
            illuminance: 14_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        // WebGL uses a single shadow map. Keep its texels concentrated
        // around the 7–26 m orbit and let distant scenery fade into fog.
        bevy::light::CascadeShadowConfigBuilder {
            maximum_distance: 48.,
            ..default()
        }
        .build(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.92, -0.62, 0.0)),
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(1.0, 0.86, 0.68),
        brightness: 320.0,
        ..default()
    });
}

fn stream(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    content: Res<ContentDatabase>,
    art: Res<crate::lighting::LampArt>,
    mut cache: ResMut<ChunkCache>,
    player: Single<&Transform, With<crate::game::Player>>,
    network: Res<crate::network::NetworkClient>,
    time: Res<Time<Real>>,
) {
    // The browser always joins a server. On a slow login, avoid requesting
    // Bangkok before the server supplies the character's actual location.
    if network.position.is_none() && (cfg!(target_arch = "wasm32") || time.elapsed_secs() < 1.5) {
        return;
    }
    let point = player.translation.xz();
    if !cache.moved(point) {
        return;
    }
    for area in &mut cache.chunks {
        if !area.relevant(point) {
            continue;
        }
        let key = area.key;
        for batch in &mut area.batches {
            if !batch.wanted(point) {
                if let Some(group) = batch.entity.take() {
                    commands.entity(group).despawn();
                }
                continue;
            }
            if batch.entity.is_some() {
                continue;
            }
            let group = commands
                .spawn((
                    Name::new(format!("Chunk {key}")),
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .id();
            batch.entity = Some(group);
            let indices = &batch.indices;
            if indices.is_empty() {
                let grass = make_material(&mut materials, Color::srgb(0.28, 0.40, 0.27));
                let paving = make_material(&mut materials, Color::srgb(0.54, 0.50, 0.42));
                let road = make_material(&mut materials, Color::srgb(0.29, 0.31, 0.29));
                let water = make_material(&mut materials, Color::srgb(0.20, 0.35, 0.33));

                // The market block is deliberately legible: a central tiled lane, two stall rows,
                // a small river edge, and a temple landmark visible as the player turns the camera.
                spawn_box(
                    group,
                    &mut commands,
                    &mut meshes,
                    grass,
                    Vec3::new(128.0, 0.2, 128.0),
                    Vec3::new(0.0, -0.22, 0.0),
                );
                spawn_box(
                    group,
                    &mut commands,
                    &mut meshes,
                    make_material(&mut materials, Color::srgb(0.33, 0.26, 0.21)),
                    Vec3::new(18.0, 0.16, 56.0),
                    Vec3::new(0.0, -0.06, 0.0),
                );
                spawn_box(
                    group,
                    &mut commands,
                    &mut meshes,
                    road,
                    Vec3::new(14.0, 0.17, 56.0),
                    Vec3::new(-26.0, -0.055, 0.0),
                );
                spawn_box(
                    group,
                    &mut commands,
                    &mut meshes,
                    paving.clone(),
                    Vec3::new(22.0, 0.25, 58.0),
                    Vec3::new(23.0, 0.0, 0.0),
                );
                spawn_box(
                    group,
                    &mut commands,
                    &mut meshes,
                    water,
                    Vec3::new(18.0, 0.3, 90.0),
                    Vec3::new(43.0, -0.18, 0.0),
                );
            }
            for &index in indices {
                let object = &content.world.objects[index];
                let Some(prefab) = content.prefabs.get(&object.prefab) else {
                    warn!(
                        "World object '{}' references missing prefab '{}'",
                        object.id, object.prefab
                    );
                    continue;
                };
                let transform = Transform::from_translation(Vec3::from_array(object.position))
                    .with_rotation(Quat::from_rotation_y(object.yaw));
                let root = commands
                    .spawn((
                        ChildOf(group),
                        transform,
                        Name::new(format!("{} [{}]", object.name, object.id)),
                    ))
                    .id();
                // Harvesting hides the entire standing tree, including its camera
                // cutaway. Only the server's resource state can reveal the stump.
                let standing = if prefab.cutaway_model.is_some() && prefab.depleted_model.is_some()
                {
                    commands
                        .spawn((
                            ChildOf(root),
                            Transform::default(),
                            Visibility::Inherited,
                            ResourceVisual {
                                root,
                                depleted: false,
                            },
                        ))
                        .id()
                } else {
                    root
                };
                let mut lamp_parent = root;
                if !prefab.sight_boxes.is_empty() {
                    let variants = prefab
                        .model
                        .as_ref()
                        .zip(prefab.cutaway_model.as_ref())
                        .map(|(full, low)| {
                            [full, low].map(|path| {
                                let scene = asset_server
                                    .load(GltfAssetLabel::Scene(0).from_asset(path.clone()));
                                let child = commands
                                    .spawn((
                                        WorldAssetRoot(scene),
                                        Transform::default(),
                                        Visibility::Hidden,
                                    ))
                                    .id();
                                commands.entity(standing).add_child(child);
                                child
                            })
                        });
                    if let Some([full, _]) = variants {
                        lamp_parent = full;
                    }
                    commands.entity(root).insert((
                        Visibility::Inherited,
                        SightObstacle {
                            boxes: prefab.sight_boxes.clone(),
                            pick_box: prefab.cutaway_pick_box,
                            variants,
                            lowered: false,
                        },
                    ));
                }
                // Stock sits on the counter and stays visible in either roof state.
                let variants = prefab
                    .stock
                    .as_ref()
                    .map(|s| (&s.full, &s.empty))
                    .or_else(|| prefab.model.as_ref().zip(prefab.depleted_model.as_ref()));
                if let Some(h) = &prefab.hoist {
                    hoist::spawn(&mut commands, &asset_server, root, h);
                }
                if let Some((model, empty)) = variants {
                    for (path, depleted) in [(model, false), (empty, true)] {
                        if !depleted && standing != root {
                            continue;
                        }
                        let scene =
                            asset_server.load(GltfAssetLabel::Scene(0).from_asset(path.clone()));
                        let visible = if depleted {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        };
                        let child = commands
                            .spawn((
                                WorldAssetRoot(scene),
                                Transform::default(),
                                visible,
                                ResourceVisual { root, depleted },
                            ))
                            .id();
                        commands.entity(root).add_child(child);
                        if depleted {
                            if !prefab.recovery_parts.is_empty() {
                                commands.entity(child).insert(RecoveryClock::default());
                            }
                            spawn_parts(
                                &mut commands,
                                &asset_server,
                                child,
                                &prefab.recovery_parts,
                                &art,
                            );
                            art.spawn(&mut commands, child, &prefab.recovery_lamps);
                        } else {
                            // Idle attachments inherit the full model's visibility during recovery.
                            spawn_parts(
                                &mut commands,
                                &asset_server,
                                child,
                                &prefab.idle_parts,
                                &art,
                            );
                        }
                    }
                }
                if prefab.depleted_model.is_none() && prefab.cutaway_model.is_none() {
                    spawn_prefab_visual(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        &asset_server,
                        root,
                        prefab,
                    );
                    spawn_parts(&mut commands, &asset_server, root, &prefab.idle_parts, &art);
                }
                art.spawn(&mut commands, lamp_parent, &prefab.lamps);
                match crate::navigation::Patrol::new(&content.world, object) {
                    Ok(Some(path)) => {
                        commands.entity(root).insert(path);
                    }
                    Ok(None) => {}
                    Err(error) => warn!("{error}"),
                }
                if prefab.floating {
                    commands.entity(root).insert(Floating(transform));
                }
                if let Some(interaction_id) = &object.interaction {
                    if prefab.mesh_pick || prefab.depleted_model.is_some() || prefab.stock.is_some()
                    {
                        commands.entity(root).insert(VisiblePick::default());
                    }
                    commands.entity(root).insert(crate::chat::Sign::new(
                        &content,
                        prefab,
                        interaction_id,
                    ));
                    commands.entity(root).insert(WorldInteractable {
                        stock_resource: prefab.stock.as_ref().map(|s| s.resource.clone()),
                        batch: default(),
                        extra_pick_boxes: prefab.extra_pick_boxes.clone(),
                        pick_size: Vec3::from_array(prefab.pick_size.unwrap_or_else(|| {
                            prefab
                                .sprite_size
                                .map(|[w, h]| [w * 0.78, h, 0.45])
                                .unwrap_or([1.9, 2.5, 1.6])
                        })),
                        radius: object.collision_radius,
                        object_id: object.id.clone(),
                        interaction_id: interaction_id.clone(),
                        name: object.name.clone(),
                    });
                }
            }
        }
    }
}

#[derive(Component)]
pub(crate) struct SightObstacle {
    boxes: Vec<[f32; 6]>,
    variants: Option<[Entity; 2]>,
    lowered: bool,
    pick_box: Option<[f32; 6]>,
}
impl SightObstacle {
    pub fn active_pick_box(&self) -> Option<[f32; 6]> {
        self.pick_box.filter(|_| self.lowered)
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct ScenerySight<'w, 's> {
    objects: Query<'w, 's, (Entity, &'static GlobalTransform, &'static SightObstacle)>,
    visibility: Query<'w, 's, &'static InheritedVisibility>,
}

impl ScenerySight<'_, '_> {
    pub(crate) fn obscures(&self, eye: Vec3, target: Vec3) -> bool {
        let delta = target - eye;
        let Ok(direction) = Dir3::new(delta) else {
            return false;
        };
        let ray = Ray3d::new(eye, direction);
        let distance = delta.length();
        self.objects.iter().any(|(root, transform, object)| {
            // The standing model can also be hidden by a harvested parent.
            let full = object.variants.map_or(root, |models| models[0]);
            !object.lowered
                && self.visibility.get(full).is_ok_and(|visible| visible.get())
                && object.boxes.iter().any(|&bounds| {
                    crate::pointer::box_hit(&ray, transform, bounds)
                        .is_some_and(|hit| hit < distance)
                })
        })
    }
}

fn blocks_view(
    transform: &Transform,
    boxes: &[[f32; 6]],
    eye: Vec3,
    player: Vec3,
    margin: f32,
) -> bool {
    // Sample head and torso. Only the segment in front of the character matters.
    let rays = [0.8, 1.95].map(|height| {
        let delta = player + Vec3::Y * height - eye;
        Dir3::new(delta)
            .ok()
            .map(|direction| (Ray3d::new(eye, direction), delta.length()))
    });
    boxes.iter().any(|&[x, y, z, w, h, d]| {
        let base = Vec3::new(x, y, z) - Vec3::Y * margin;
        let frame = GlobalTransform::from(*transform * Transform::from_translation(base));
        let size = Vec3::new(w, h, d) + Vec3::splat(margin * 2.);
        rays.iter().flatten().any(|(ray, length)| {
            crate::pointer::hit_distance(ray, &frame, size).is_some_and(|hit| hit < *length)
        })
    })
}

fn clear_view(
    camera: Single<&Transform, With<crate::game::FollowCamera>>,
    player: Single<&Transform, With<crate::game::Player>>,
    mut objects: Query<(Entity, &Transform, &mut SightObstacle)>,
    mut visibility: Query<&mut Visibility>,
) {
    for (entity, transform, mut object) in &mut objects {
        // A slightly wider release boundary prevents flicker at the edge of a roof.
        let margin = if object.lowered { 0.56 } else { 0.32 };
        let lowered = blocks_view(
            transform,
            &object.boxes,
            camera.translation,
            player.translation,
            margin,
        );
        if object.lowered == lowered && !object.is_added() {
            continue;
        }
        object.lowered = lowered;
        let mut show = |id, visible| {
            if let Ok(mut state) = visibility.get_mut(id) {
                state.set_if_neq(if visible {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        };
        if let Some([full, low]) = object.variants {
            show(full, !lowered);
            show(low, lowered);
        } else {
            show(entity, !lowered);
        }
    }
}

fn face_billboards(
    orbit: Res<crate::game::OrbitCamera>,
    mut billboards: Query<&mut Transform, With<BillboardVisual>>,
) {
    for mut transform in &mut billboards {
        transform.rotation = Quat::from_rotation_y(orbit.yaw);
        transform.scale.y = (0.9 / orbit.pitch.cos()).clamp(1.0, 1.85);
    }
}

pub(crate) fn spawn_prefab_visual(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    root: Entity,
    prefab: &PrefabDefinition,
) {
    if let Some(rig) = &prefab.character {
        crate::character::spawn(commands, asset_server, root, rig, &prefab.id);
    } else if let Some(model) = &prefab.model {
        let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(model.clone()));
        commands.entity(root).insert(WorldAssetRoot(scene));
    } else if let Some(sprite) = &prefab.sprite {
        let [width, height] = prefab.sprite_size.unwrap_or([4.0, 4.0]);
        let sprite_material = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(asset_server.load(sprite.clone())),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            unlit: true,
            ..default()
        });
        if width < 2.0 {
            let shadow = materials.add(StandardMaterial {
                base_color: Color::srgba(0.12, 0.065, 0.03, 0.42),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            });
            let foot = commands
                .spawn((
                    Mesh3d(meshes.add(Ellipse::new(0.52, 0.31))),
                    MeshMaterial3d(shadow),
                    bevy::light::NotShadowCaster,
                    Transform::from_xyz(0., 0.085, 0.)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                ))
                .id();
            commands.entity(root).add_child(foot);
        }
        let child = commands
            .spawn((
                bevy::light::NotShadowCaster,
                Mesh3d(meshes.add(Rectangle::new(width, height))),
                MeshMaterial3d(sprite_material),
                Transform::from_xyz(0.0, height / 2.0, 0.0),
            ))
            .id();
        commands
            .entity(root)
            .insert(BillboardVisual)
            .add_child(child);
    } else {
        for part in &prefab.parts {
            spawn_part(commands, meshes, materials, root, part.clone());
        }
    }
}

pub(crate) fn spawn_part(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    root: Entity,
    part: crate::content::ModelPartDefinition,
) {
    let mesh: Mesh = match part.shape {
        ShapeDefinition::Cuboid { size } => Cuboid::new(size[0], size[1], size[2]).into(),
        ShapeDefinition::Sphere { radius } => Sphere::new(radius)
            .mesh()
            .ico(2)
            .expect("valid sphere mesh")
            .into(),
        ShapeDefinition::Cylinder { radius, height } => Cylinder::new(radius, height).into(),
        ShapeDefinition::Cone { radius, height } => Cone::new(radius, height).into(),
        ShapeDefinition::Capsule { radius, length } => Capsule3d::new(radius, length).into(),
    };
    let tint = parse_color(&part.color);
    let material = make_material(materials, tint);
    let trs = part.transform;
    let child = commands
        .spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            Transform {
                translation: Vec3::from_array(trs.position),
                rotation: Quat::from_euler(
                    EulerRot::XYZ,
                    trs.rotation[0],
                    trs.rotation[1],
                    trs.rotation[2],
                ),
                scale: Vec3::from_array(trs.scale),
            },
        ))
        .id();
    commands.entity(root).add_child(child);
}

fn make_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.94,
        ..default()
    })
}

fn spawn_box(
    group: Entity,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    size: Vec3,
    at: Vec3,
) {
    commands.spawn((
        ChildOf(group),
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(material),
        Transform::from_translation(at),
    ));
}

fn spawn_parts(
    commands: &mut Commands,
    asset_server: &AssetServer,
    root: Entity,
    parts: &[crate::content::IdlePart],
    art: &crate::lighting::LampArt,
) {
    for part in parts {
        if part.tether.as_ref().is_some_and(|rig| !rig.valid()) {
            warn!("Skipping invalid tether on {}", part.model);
            continue;
        }
        let tether = part.tether.as_ref().map(|t| {
            let line = commands
                .spawn((
                    ChildOf(root),
                    WorldAssetRoot(
                        asset_server.load(GltfAssetLabel::Scene(0).from_asset(t.line.clone())),
                    ),
                    Transform::default(),
                ))
                .id();
            (line, t.clone())
        });
        let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(part.model.clone()));
        let entity = commands
            .spawn((
                ChildOf(root),
                WorldAssetRoot(scene),
                Transform::from_translation(Vec3::from_array(part.pivot)),
                IdlePart {
                    tether,
                    pivot: Vec3::from_array(part.pivot),
                    travel: part.travel.map(Vec3::from_array),
                    spin_axis: part.spin_axis.map(Vec3::from_array),
                    amplitude: Vec3::from_array(part.radians),
                    speed: std::f32::consts::TAU / part.period,
                    offset: (root.index().index() % 113) as f32 * 2.4,
                },
            ))
            .id();
        if part.duelist {
            commands.entity(entity).insert(duelist::Duelist::default());
        }
        art.spawn(commands, entity, &part.lamps);
    }
}

// Decorative parts rotate about their own model origin. The root remains
// fixed for pathfinding, picking and interaction distances.
#[derive(Component)]
struct IdlePart {
    tether: Option<(Entity, crate::content::Tether)>,
    pivot: Vec3,
    travel: Option<Vec3>,
    spin_axis: Option<Vec3>,
    amplitude: Vec3,
    speed: f32,
    offset: f32,
}

// Use server recovery time even if a chunk was streamed in mid-animation.
// Interpolate up to one simulation tick between snapshots.
#[derive(Component, Default)]
struct RecoveryClock {
    duration: f32,
    sample: f32,
    since_sample: f32,
}

impl RecoveryClock {
    fn update(&mut self, duration: f32, remaining: f32, dt: f32) {
        if self.sample != remaining || self.duration != duration {
            self.duration = duration;
            self.sample = remaining;
            self.since_sample = 0.;
        } else {
            self.since_sample =
                (self.since_sample + dt).min(crate::protocol::TICK_MS as f32 / 1000.);
        }
    }

    fn elapsed(&self) -> f32 {
        (self.duration - self.sample + self.since_sample).clamp(0., self.duration)
    }

    fn progress(&self) -> f32 {
        if self.duration > 0. {
            self.elapsed() / self.duration
        } else {
            0.
        }
    }

    fn extension(&self, seconds: f32) -> f32 {
        let t = self.elapsed();
        let edge = seconds.min(self.duration * 0.5);
        let u = (t.min(self.duration - t) / edge).clamp(0., 1.);
        u * u * (3. - 2. * u)
    }
}

fn tether_pose(
    pivot: Vec3,
    rig: &crate::content::Tether,
    wind: Quat,
    extension: f32,
) -> (Transform, Transform) {
    let delta = wind * Vec3::from_array(rig.from).lerp(Vec3::from_array(rig.to), extension);
    let body = Transform::from_translation(pivot + delta)
        .with_rotation(wind * Quat::from_rotation_x(rig.start_pitch * (1. - extension)));
    let line = Transform::from_translation(pivot)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, delta.normalize()))
        .with_scale(Vec3::new(1., delta.length(), 1.));
    (body, line)
}

fn animate_parts(
    time: Res<Time>,
    clocks: Query<&RecoveryClock>,
    mut parts: Query<(&IdlePart, &ChildOf, &mut Transform)>,
    mut lines: Query<&mut Transform, Without<IdlePart>>,
) {
    for (part, parent, mut pose) in &mut parts {
        let clock = clocks.get(parent.parent()).ok();
        let phase = if let Some(clock) = clock {
            if clock.duration <= 0. {
                continue;
            }
            if let Some(delta) = part.travel {
                pose.translation = part.pivot + delta * clock.progress();
            }
            clock.elapsed() * part.speed
        } else {
            time.elapsed_secs() * part.speed + part.offset
        };
        if let Some(axis) = part.spin_axis {
            pose.rotation = Quat::from_axis_angle(axis, phase);
            continue;
        }
        let a = part.amplitude;
        let wind = Quat::from_euler(
            EulerRot::YXZ,
            a.y * phase.sin(),
            a.x * (phase * 2.).cos(),
            a.z * phase.cos(),
        );
        if let Some((id, rig)) = &part.tether {
            let extension = clock.map_or(1., |c| c.extension(rig.seconds));
            let (body, line) = tether_pose(part.pivot, rig, wind, extension);
            *pose = body;
            if let Ok(mut cord) = lines.get_mut(*id) {
                *cord = line;
            }
        } else {
            pose.rotation = wind;
        }
    }
}

#[derive(Component)]
struct Floating(Transform);

fn drift(time: Res<Time>, mut floats: Query<(&Floating, &mut Transform)>) {
    for (Floating(base), mut transform) in &mut floats {
        let phase = 1.38 * time.elapsed_secs() + base.translation.z;
        transform.translation.y = base.translation.y + 0.04 * phase.sin();
        transform.rotation = base.rotation * Quat::from_rotation_z(0.027 * (phase * 0.7).cos());
    }
}

#[derive(Component)]
struct ResourceVisual {
    root: Entity,
    depleted: bool,
}

pub fn recovering<'a>(
    session: &'a crate::game::GameSession,
    content: &ContentDatabase,
    target: &WorldInteractable,
) -> Option<&'a crate::protocol::Work> {
    session.work.iter().find(|w| {
        w.owner.is_none()
            && !w.yielding()
            && w.object_id == target.object_id
            && target.stock_resource.as_ref().is_none_or(|key| {
                content
                    .game
                    .interactions
                    .iter()
                    .any(|d| d.id == w.interaction_id && d.resource.as_ref() == Some(key))
            })
    })
}

fn show_resources(
    content: Res<ContentDatabase>,
    session: Res<crate::game::GameSession>,
    targets: Query<&WorldInteractable>,
    time: Res<Time>,
    mut visuals: Query<(&ResourceVisual, &mut Visibility, Option<&mut RecoveryClock>)>,
) {
    for (visual, mut visibility, clock) in &mut visuals {
        let Ok(target) = targets.get(visual.root) else {
            continue;
        };
        let work = recovering(&session, &content, target);
        let depleted = work.is_some();
        if let Some(mut clock) = clock {
            if let Some(job) = work {
                let duration = content
                    .game
                    .interactions
                    .iter()
                    .find(|def| def.id == job.interaction_id)
                    .map_or(0., |def| def.recovery_ms as f32 / 1000.);
                clock.update(duration, job.remaining, time.delta_secs());
            } else if clock.duration > 0. {
                *clock = RecoveryClock::default();
            }
        }
        visibility.set_if_neq(if depleted == visual.depleted {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod sight_tests {
    use super::*;
    use crate::game::{FollowCamera, OrbitCamera, Player};

    #[test]
    fn only_visible_scenery_between_camera_and_speaker_hides_names() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let full = world.spawn(InheritedVisibility::VISIBLE).id();
        let low = world.spawn_empty().id();
        let house = world
            .spawn((
                GlobalTransform::from_xyz(0., 0., 5.),
                SightObstacle {
                    boxes: vec![[0., 0., 0., 4., 5., 2.]],
                    variants: Some([full, low]),
                    lowered: false,
                    pick_box: None,
                },
            ))
            .id();
        let check = |sight: ScenerySight| {
            let eye = Vec3::new(0., 3., 0.);
            [
                Vec3::new(0., 2., 8.),
                Vec3::new(0., 2., 3.),
                Vec3::new(6., 2., 8.),
            ]
            .map(|target| sight.obscures(eye, target))
        };
        assert_eq!(world.run_system_once(check).unwrap(), [true, false, false]);
        world.get_mut::<SightObstacle>(house).unwrap().lowered = true;
        assert_eq!(world.run_system_once(check).unwrap(), [false; 3]);
        world.get_mut::<SightObstacle>(house).unwrap().lowered = false;
        world.entity_mut(full).insert(InheritedVisibility::HIDDEN);
        assert_eq!(world.run_system_once(check).unwrap(), [false; 3]);
    }

    #[test]
    fn recovery_motion_resumes_midway_and_stops_at_the_far_edge() {
        let mut clock = RecoveryClock::default();
        assert_eq!(clock.progress(), 0.);
        clock.update(24., 12., 0.);
        assert_eq!(clock.progress(), 0.5);
        clock.update(24., 0.01, 0.);
        clock.update(24., 0.01, 0.1);
        assert_eq!(clock.progress(), 1.);
        clock.update(24., 24., 0.);
        assert_eq!(clock.progress(), 0.);
    }

    #[test]
    fn flight_tracks_the_server_clock_and_keeps_both_ends_attached() {
        let mut clock = RecoveryClock::default();
        clock.update(18., 18., 0.);
        assert_eq!(clock.extension(2.4), 0.);
        clock.update(18., 16.8, 0.);
        assert!((clock.extension(2.4) - 0.5).abs() < 0.001);
        clock.update(18., 16.8, 3.);
        assert!((clock.elapsed() - 1.25).abs() < 0.001);
        clock.update(18., 7., 0.);
        let mut late = RecoveryClock::default();
        late.update(18., 7., 0.);
        assert_eq!(late.elapsed(), clock.elapsed());
        assert_eq!(late.extension(2.4), 1.);
        clock.update(18., 1.2, 0.);
        assert!((clock.extension(2.4) - 0.5).abs() < 0.001);
        clock.update(18., 0., 0.);
        assert_eq!(clock.extension(2.4), 0.);

        let prefabs: Vec<PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        for id in ["launch-jade", "launch-scarlet"] {
            let part = &prefabs.iter().find(|p| p.id == id).unwrap().recovery_parts[0];
            let rig = part.tether.as_ref().unwrap();
            assert!(rig.valid());
            let pivot = Vec3::from_array(part.pivot);
            for i in 0..=24 {
                let u = i as f32 / 24.;
                let (sail, line) = tether_pose(pivot, rig, Quat::from_rotation_z(u * 0.1), u);
                assert_eq!(sail.scale, Vec3::ONE);
                assert_eq!(line.translation, pivot);
                assert!(line.transform_point(Vec3::Y).distance(sail.translation) < 0.0001);
            }
        }
    }

    #[test]
    fn stock_recovers_only_for_its_own_counter_and_resource() {
        let mut session = crate::game::GameSession::default();
        let content = ContentDatabase {
            game: ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
            ..default()
        };
        let target = WorldInteractable {
            stock_resource: Some("stall_stock".into()),
            batch: default(),
            radius: 0.,
            pick_size: Vec3::ONE,
            extra_pick_boxes: vec![],
            object_id: "stall_04".into(),
            interaction_id: "talk_04".into(),
            name: "Indigo Textiles".into(),
        };
        session.work.push(crate::protocol::Work {
            work_ms: None,
            object_id: target.object_id.clone(),
            interaction_id: "lift_raw_silk_stall".into(),
            owner: Some(7),
            remaining: 4.,
            gathering: None,
            bout: None,
        });
        assert!(recovering(&session, &content, &target).is_none());
        session.work[0].owner = None;
        for id in ["lift_raw_silk_stall", "lift_river_silk_stall"] {
            session.work[0].interaction_id = id.into();
            assert!(recovering(&session, &content, &target).is_some());
        }
        session.work[0].object_id = "stall_10".into();
        assert!(recovering(&session, &content, &target).is_none());
        session.work[0].object_id = target.object_id.clone();
        session.work[0].interaction_id = "browse_silk".into();
        assert!(recovering(&session, &content, &target).is_none());
    }

    #[test]
    fn market_sight_lines_preserve_clear_views() {
        let prefabs: Vec<PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        for (id, back) in [("exchange_counter", 3.), ("festival_lights", 7.)] {
            let prefab = prefabs.iter().find(|p| p.id == id).unwrap();
            let player = Vec3::new(0., 0., -back);
            let eye = player + Vec3::new(0., 9., 16.);
            assert!(
                blocks_view(&Transform::IDENTITY, &prefab.sight_boxes, eye, player, 0.32),
                "{id}"
            );
            assert!(
                !blocks_view(
                    &Transform::IDENTITY,
                    &prefab.sight_boxes,
                    eye * Vec3::new(1., 1., -1.),
                    player,
                    0.56
                ),
                "{id}"
            );
        }
    }

    #[test]
    fn temple_palm_cuts_away_and_returns_on_rotation() {
        let world: crate::content::WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let prefabs: Vec<PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        let [x, z] = world
            .districts
            .iter()
            .find(|d| d.id == "yard")
            .unwrap()
            .entry;
        let player = Vec3::new(x, 0., z);
        let palm = world.objects.iter().find(|o| o.id == "coconut_21").unwrap();
        let model = prefabs.iter().find(|p| p.id == palm.prefab).unwrap();
        let orbit = OrbitCamera::default();
        let eye = |yaw: f32| {
            Transform::from_translation(
                player
                    + Vec3::Y
                    + orbit.distance
                        * Vec3::new(
                            yaw.sin() * orbit.pitch.cos(),
                            orbit.pitch.sin(),
                            yaw.cos() * orbit.pitch.cos(),
                        ),
            )
        };
        let mut app = App::new();
        app.add_systems(Update, clear_view);
        let w = app.world_mut();
        w.spawn((Player, Transform::from_translation(player)));
        let camera = w.spawn((FollowCamera, eye(orbit.yaw))).id();
        let full = w.spawn(Visibility::Hidden).id();
        let low = w.spawn(Visibility::Hidden).id();
        w.spawn((
            Transform::from_translation(palm.position.into())
                .with_rotation(Quat::from_rotation_y(palm.yaw)),
            SightObstacle {
                boxes: model.sight_boxes.clone(),
                variants: Some([full, low]),
                lowered: false,
                pick_box: None,
            },
        ));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(low),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            app.world().get::<Visibility>(full),
            Some(&Visibility::Hidden)
        );
        app.world_mut()
            .entity_mut(camera)
            .insert(eye(orbit.yaw + std::f32::consts::PI));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(low),
            Some(&Visibility::Hidden)
        );
        assert_eq!(
            app.world().get::<Visibility>(full),
            Some(&Visibility::Inherited)
        );
    }

    #[test]
    fn mulberry_overhang_stays_clear_until_the_player_leaves_the_crown() {
        let prefabs: Vec<PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        let tree = prefabs.iter().find(|p| p.id == "paper-mulberry").unwrap();
        // The trunk is behind the player but the branches extend over their head.
        for (z, expected) in [(1., true), (3., false)] {
            let player = Vec3::Z * z;
            assert_eq!(
                blocks_view(
                    &Transform::IDENTITY,
                    &tree.sight_boxes,
                    player + Vec3::new(0., 9., 16.),
                    player,
                    0.56
                ),
                expected
            );
        }
    }

    #[test]
    fn harvestable_crowns_clear_the_player_only_on_the_camera_side() {
        let prefabs: Vec<PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        for tree in prefabs.iter().filter(|p| {
            p.depleted_model
                .as_deref()
                .is_some_and(|path| path.ends_with("-stump.glb"))
                || p.id == "bamboo"
        }) {
            assert!(tree.cutaway_model.is_some(), "{}", tree.id);
            assert_ne!(tree.cutaway_model, tree.depleted_model);
            let player = Vec3::new(0., 0., -4.);
            for (z, expected) in [(12., true), (-20., false)] {
                assert_eq!(
                    blocks_view(
                        &Transform::IDENTITY,
                        &tree.sight_boxes,
                        Vec3::new(0., 9., z),
                        player,
                        0.32
                    ),
                    expected,
                    "{}",
                    tree.id
                );
            }
        }
    }

    #[test]
    fn scenery_behind_the_avatar_stays_visible() {
        let eye = Vec3::new(0., 2., 10.);
        let bounds = [[0., 0., 0., 2., 4., 2.]];
        for (z, expected) in [(-4., false), (5., true), (12., false)] {
            assert_eq!(
                blocks_view(
                    &Transform::from_xyz(0., 0., z),
                    &bounds,
                    eye,
                    Vec3::ZERO,
                    0.32
                ),
                expected
            );
        }
    }
}
