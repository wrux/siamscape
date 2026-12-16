#[path = "character_cast.rs"]
mod cast;
#[path = "character_props.rs"]
mod props;
use crate::content::{CharacterRig, Motion, StyleMotion};
use bevy::prelude::*;

#[derive(Component, Default)]
struct Gait {
    long_skirt: bool,
    previous: Option<Vec2>,
    before_dialogue: Option<Quat>,
    motion: Motion,
    prop: Option<usize>,
    action_time: f32,
    toss: Option<Toss>,
    idle_offset: f32,
    stance: Stance,
    work: f32,
    guard: f32,
    strike: f32,
    kick: f32,
    hook: f32,
    cover: f32,
    casting: f32,
    recoil: f32,
    phase: f32,
    weight: f32,
    run: f32,
    since_step: f32,
}

#[derive(Component)]
struct Joint {
    actor: Entity,
    kind: Part,
    side: f32,
}

enum Part {
    Hips,
    Body,
    Head,
    Forearm,
    Foot,
    Arm,
    Thigh,
    Shin,
}

pub fn install(app: &mut App) {
    cast::install(app);
    app.add_systems(
        PostUpdate,
        (
            change_outfits,
            update_equipment,
            track_motion,
            animate_rings,
            props::update,
            pose,
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

#[derive(Component)]
struct Ring;

fn toss_swing(t: f32) -> f32 {
    let f = ((t - 0.08) / 0.25).clamp(0., 1.);
    f * f * (3. - 2. * f) * (1. - ((t - 0.38) / 0.47).clamp(0., 1.))
}

#[derive(Clone, Copy)]
struct Toss {
    landing: Vec3,
    progress: f32,
    practice: bool,
}

fn ring_pose(
    Toss {
        landing,
        progress,
        practice,
    }: Toss,
) -> Transform {
    let flight = ((progress - 0.33) / 0.56).clamp(0., 1.);
    let swing = toss_swing(progress.min(0.33));
    let hand = Vec3::new(0.35, 0.82 + 0.81 * swing, -0.16 + 1.02 * swing);
    if practice {
        // Smaller light rings travel on a low arc and dissolve at contact.
        let mut point = hand.lerp(landing, flight);
        point.y += 1.4 * flight * (1. - flight);
        return Transform::from_translation(point)
            .with_rotation(
                Quat::from_rotation_z(flight * 2.4) * Quat::from_rotation_x(0.55 + flight),
            )
            .with_scale(Vec3::splat(0.57 * ((1. - progress) / 0.11).clamp(0., 1.)));
    }
    // The hoop must clear the finial before it drops onto the collar.
    let mut point = hand.lerp(landing, (flight / 0.83).min(1.));
    point.y = hand.y.lerp(landing.y, flight) + 7.8 * flight * (1. - flight);
    Transform::from_translation(point).with_rotation(Quat::from_rotation_x(
        (1. - swing) * 0.7 + (flight * 12.).sin() * 0.18 * (1. - flight),
    ))
}

// Both local and remote rigs follow the same timed job. Child ownership
// also clears the hoop when a player leaves the streamed region.
fn animate_rings(
    mut commands: Commands,
    actors: Query<(Entity, &Gait, Option<&Children>)>,
    mut rings: Query<&mut Transform, With<Ring>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut art: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
) {
    for (actor, gait, children) in &actors {
        let ring = children.and_then(|children| children.iter().find(|e| rings.contains(*e)));
        let Some(toss) = gait.toss else {
            if let Some(entity) = ring {
                commands.entity(entity).despawn();
            }
            continue;
        };
        let pose = ring_pose(toss);
        if let Some(entity) = ring {
            *rings.get_mut(entity).unwrap() = pose;
        } else {
            let (mesh, paint) = art.get_or_insert_with(|| {
                (
                    meshes.add(Torus::new(0.33, 0.43).mesh().minor_resolution(8)),
                    materials.add(StandardMaterial {
                        base_color: Color::srgb(1., 0.67, 0.08),
                        emissive: LinearRgba::rgb(1.2, 0.44, 0.04),
                        ..default()
                    }),
                )
            });
            commands.entity(actor).with_child((
                Ring,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                pose,
            ));
        }
    }
}

#[derive(Component)]
struct RigModel {
    hips: Entity,
    body: Entity,
    elbows: Vec<Entity>,
    accessories: Vec<(String, Vec<Entity>)>,
    prefab: String,
    pending: Option<(String, Vec<WorldAssetRoot>)>,
}

// Keep unaffected attachments when a single slot changes. A replacement
// skeleton starts with empty attachments and picks up the same worn IDs.
fn update_equipment(
    mut commands: Commands,
    assets: Res<AssetServer>,
    db: Res<crate::content::ContentDatabase>,
    session: Res<crate::game::GameSession>,
    mut players: Query<
        (&mut RigModel, Option<&crate::network::RemotePlayer>),
        Or<(
            With<crate::game::Player>,
            With<crate::network::RemotePlayer>,
        )>,
    >,
) {
    use crate::content::EquipmentSlot;
    for (mut rig, remote) in &mut players {
        let worn = remote.map_or(&session.state.worn, |r| &r.worn);
        if rig.accessories.is_empty() && worn.is_empty() {
            continue;
        }
        rig.accessories.retain(|(id, entities)| {
            if worn.contains(id) {
                return true;
            }
            for &entity in entities {
                commands.entity(entity).despawn();
            }
            false
        });
        for id in worn {
            if rig.accessories.iter().any(|(key, _)| key == id) {
                continue;
            }
            let Some(gear) = db.game.equipment(id) else {
                continue;
            };
            let joints = match gear.slot {
                EquipmentSlot::Hands => rig.elbows.as_slice(),
                EquipmentSlot::Back | EquipmentSlot::Waist => std::slice::from_ref(&rig.body),
            };
            let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(gear.model.clone()));
            let mut entities = Vec::new();
            for &joint in joints {
                let entity = commands.spawn(WorldAssetRoot(scene.clone())).id();
                commands.entity(joint).add_child(entity);
                entities.push(entity);
            }
            rig.accessories.push((id.clone(), entities));
        }
    }
}

pub(crate) fn outfit_prefab<'a>(
    db: &'a crate::content::ContentDatabase,
    outfit: Option<&str>,
) -> Option<&'a crate::content::PrefabDefinition> {
    outfit
        .and_then(|id| db.prefabs.get(id))
        .filter(|p| p.character.is_some())
        .or_else(|| db.prefabs.get("player"))
}

// Swap only the skeleton. The actor retains its position, nameplate and gait.
fn change_outfits(
    mut commands: Commands,
    assets: Res<AssetServer>,
    db: Res<crate::content::ContentDatabase>,
    session: Res<crate::game::GameSession>,
    mut players: Query<
        (
            Entity,
            &mut RigModel,
            &mut Gait,
            Option<&crate::network::RemotePlayer>,
        ),
        Or<(
            With<crate::game::Player>,
            With<crate::network::RemotePlayer>,
        )>,
    >,
) {
    for (actor, mut model, mut gait, remote) in &mut players {
        let outfit = match remote {
            Some(player) => player.outfit.as_deref(),
            None => session.state.outfit.as_deref(),
        };
        let Some(prefab) = outfit_prefab(&db, outfit) else {
            continue;
        };
        if prefab.id == model.prefab {
            if model.pending.is_some() {
                model.pending = None;
            }
            continue;
        }
        if let Some(rig) = &prefab.character {
            // Keep the current clothes visible until every replacement part is ready.
            if model
                .pending
                .as_ref()
                .is_none_or(|(id, _)| id != &prefab.id)
            {
                let parts = rig
                    .paths()
                    .map(|path| {
                        WorldAssetRoot(
                            assets.load(GltfAssetLabel::Scene(0).from_asset(path.clone())),
                        )
                    })
                    .collect();
                model.pending = Some((prefab.id.clone(), parts));
            }
            if let Some((_, parts)) = &model.pending
                && !parts
                    .iter()
                    .all(|part| assets.is_loaded_with_dependencies(part.0.id()))
            {
                continue;
            }
            commands.entity(model.hips).despawn();
            gait.long_skirt = rig.long_skirt;
            attach(&mut commands, &assets, actor, rig, &prefab.id);
        }
    }
}

pub fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    root: Entity,
    rig: &CharacterRig,
    prefab: &str,
) {
    commands.entity(root).insert(Gait {
        long_skirt: rig.long_skirt,
        idle_offset: (root.index().index() % 113) as f32 * 1.618,
        ..default()
    });
    attach(commands, assets, root, rig, prefab);
}

fn attach(
    commands: &mut Commands,
    assets: &AssetServer,
    root: Entity,
    rig: &CharacterRig,
    prefab: &str,
) {
    let mut joint = |parent: Entity, path: Option<&str>, kind: Part, side: f32, offset: Vec3| {
        let pivot = commands
            .spawn((
                Joint {
                    actor: root,
                    side,
                    kind,
                },
                Transform::from_translation(offset),
                Visibility::Inherited,
            ))
            .id();
        commands.entity(parent).add_child(pivot);
        if let Some(path) = path {
            let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(path.to_owned()));
            commands.entity(pivot).with_child(WorldAssetRoot(scene));
        }
        pivot
    };
    let hips = joint(root, None, Part::Hips, 0., Vec3::Y * HIP);
    let body = joint(hips, Some(&rig.body), Part::Body, 0., -Vec3::Y * HIP);
    if let Some(path) = &rig.head {
        joint(body, Some(path), Part::Head, 0., Vec3::Y * 1.69);
    }
    let mut elbows = Vec::new();
    for side in [-1., 1.] {
        let arm = joint(body, Some(&rig.arm), Part::Arm, side, shoulder_offset(side));
        if let Some(path) = &rig.forearm {
            elbows.push(joint(arm, Some(path), Part::Forearm, side, ELBOW_OFFSET));
        }
        let width = if rig.long_skirt { 0.098 } else { 0.138 };
        let thigh = joint(
            hips,
            Some(&rig.thigh),
            Part::Thigh,
            side,
            Vec3::X * side * width,
        );
        let shin = joint(thigh, Some(&rig.shin), Part::Shin, side, -Vec3::Y * THIGH);
        if let Some(path) = &rig.foot {
            joint(shin, Some(path), Part::Foot, side, -Vec3::Y * CALF);
        }
    }
    // Outfit changes replace the skeleton, including its picking root.
    commands.entity(root).insert((
        crate::world::VisiblePick::character(hips),
        RigModel {
            hips,
            body,
            elbows,
            accessories: Vec::new(),
            prefab: prefab.to_owned(),
            pending: None,
        },
    ));
}

fn face_point(transform: &mut Transform, point: Vec2, dt: f32) {
    let delta = point - transform.translation.xz();
    if delta.length_squared() > 0.000004 {
        let facing = Quat::from_rotation_y(delta.x.atan2(delta.y));
        transform.rotation = transform.rotation.slerp(facing, 1. - (-14. * dt).exp());
    }
}

fn turn_to_visitor(
    gait: &mut Gait,
    transform: &mut Transform,
    visitor: Option<Vec2>,
    distance: f32,
    dt: f32,
) {
    if let Some(point) = visitor {
        gait.before_dialogue.get_or_insert(transform.rotation);
        face_point(transform, point, dt);
    } else if distance > 0.002 {
        // A resumed patrol owns its new heading.
        gait.before_dialogue = None;
    } else if let Some(rest) = gait.before_dialogue {
        transform.rotation = transform.rotation.slerp(rest, 1. - (-8. * dt).exp());
        if transform.rotation.dot(rest).abs() > 0.99999 {
            transform.rotation = rest;
            gait.before_dialogue = None;
        }
    }
}

fn track_motion(
    talk: Res<crate::ui::dialogue::Conversation>,
    mut network: ResMut<crate::network::NetworkClient>,
    time: Res<Time>,
    session: Res<crate::game::GameSession>,
    content: Res<crate::content::ContentDatabase>,
    mut actors: Query<(
        &mut Gait,
        &mut Transform,
        Has<crate::game::Player>,
        Option<&crate::network::RemotePlayer>,
        Option<&crate::world::WorldInteractable>,
    )>,
) {
    let dt = time.delta_secs();
    network.gestures.retain(|_, gesture| gesture.advance(dt));
    let mut positions = std::collections::HashMap::new();
    let mut speaker_position = None;
    if talk.open() || session.work.iter().any(|job| job.bout.is_some()) {
        for (_, transform, local, remote, resident) in actors.iter() {
            if let Some(npc) = resident
                && talk.speaker() == Some(&npc.object_id)
            {
                speaker_position = Some(transform.translation.xz());
            }
            if local {
                positions.insert(session.actor, transform.translation.xz());
            }
            if let Some(remote) = remote {
                positions.insert(remote.id, transform.translation.xz());
            }
        }
    }
    for (mut gait, mut transform, local, remote, resident) in &mut actors {
        let at = transform.translation.xz();
        let delta = at - gait.previous.replace(at).unwrap_or(at);
        let distance = delta.length();
        let running = if local {
            network.run.enabled
        } else {
            remote.is_some_and(|r| r.running)
        };
        gait.run += (f32::from(running) - gait.run) * (1. - (-12. * dt).exp());
        gait.since_step += dt;
        if distance > 0.002 && distance < 1.5 {
            gait.since_step = 0.;
            gait.phase = (gait.phase
                + distance
                    * if gait.long_skirt {
                        6.5
                    } else {
                        3.2 - 0.92 * gait.run
                    })
                % std::f32::consts::TAU;
            let facing = Quat::from_rotation_y(delta.x.atan2(delta.y));
            transform.rotation = transform.rotation.slerp(facing, 1. - (-19. * dt).exp());
        }
        let actor = if local {
            Some(session.actor)
        } else {
            remote.map(|r| r.id)
        };
        let job = session.work.iter().find(|job| {
            job.owner.is_some()
                && (job.owner == actor
                    || (job.bout.is_some()
                        && resident.is_some_and(|npc| npc.object_id == job.object_id)))
        });
        let object_position = |id: &str| {
            network
                .npcs
                .get(id)
                .copied()
                .map(Vec2::from_array)
                .or_else(|| {
                    content
                        .world
                        .objects
                        .iter()
                        .find(|o| o.id == id)
                        .map(|o| Vec3::from_array(o.position).xz())
                })
        };
        let target = job.and_then(|job| {
            if actor.is_some() {
                object_position(&job.object_id)
            } else {
                job.owner.and_then(|id| positions.get(&id).copied())
            }
        });
        let facing_target = if job.is_some() {
            target
        } else if local {
            // Face the speaker immediately, even before the next server tick.
            speaker_position.or_else(|| talk.speaker().and_then(object_position))
        } else if let Some(npc) = resident {
            let visitor = if network.connected {
                network.listeners.get(&npc.object_id).map(|(_, p)| *p)
            } else if talk.speaker() == Some(&npc.object_id) {
                positions.get(&session.actor).copied()
            } else {
                None
            };
            turn_to_visitor(&mut gait, &mut transform, visitor, distance, dt);
            None
        } else {
            None
        };
        if let Some(position) = facing_target {
            face_point(&mut transform, position, dt);
        }
        // Let footsteps lead while walking. Once still, converge to the
        // heading seen by late arrivals without competing with emotes.
        if network.connected
            && gait.since_step >= 0.085
            && facing_target.is_none()
            && let Some(id) = actor
            && !network.gestures.contains_key(&id)
        {
            let degrees = remote.map_or(network.facing, |r| r.facing);
            let facing = Quat::from_rotation_y(f32::from(degrees).to_radians());
            if transform.rotation.dot(facing).abs() < 0.999999 {
                transform.rotation = transform.rotation.slerp(facing, 1. - (-14. * dt).exp());
            }
        }
        let bout = job.and_then(|w| w.bout.as_ref());
        let guard = if bout.is_some() { 1. } else { 0. };
        gait.guard += (guard - gait.guard) * (1. - (-16. * dt).exp());
        let mut strike = 0.;
        let mut kick = 0.;
        let mut hook = 0.;
        let mut cover = 0.;
        gait.casting = 0.;
        gait.recoil = 0.;
        if let (Some(bout), Some(job)) = (bout, job) {
            let attacking = (bout.turn % 2 == 0) == actor.is_some();
            let pulse = (1. - (job.remaining - 0.065).abs() / 0.22).clamp(0., 1.);
            if bout.turn % 2 == 0 && !bout.will_strike() {
                // No movement on a skipped manual turn.
            } else if attacking && actor.is_some() && bout.spell.is_some() {
                gait.casting = (1. - (job.remaining - 0.38).abs() / 0.37).clamp(0., 1.);
            } else if attacking {
                let side = if (bout.turn / 2) % 2 == 0 { 1. } else { -1. };
                let motion = if actor.is_some() {
                    bout.motion
                } else {
                    StyleMotion::Straight
                };
                match motion {
                    StyleMotion::Ring => {}
                    StyleMotion::Kick => kick = side * swing_weight(job.remaining, 0.52),
                    StyleMotion::Hook => hook = side * swing_weight(job.remaining, 0.39),
                    StyleMotion::Guard => {
                        cover = 0.68;
                        strike = side * pulse * 0.72;
                    }
                    StyleMotion::Mixed if side < 0. => {
                        kick = side * swing_weight(job.remaining, 0.52)
                    }
                    _ => strike = side * pulse,
                }
            } else {
                if actor.is_some() && bout.spell.is_none() && bout.motion == StyleMotion::Guard {
                    cover = 1.;
                }
                gait.recoil = pulse;
            }
        }
        // Ease between 20 Hz snapshots and let the final pose settle on completion.
        let blend = 1. - (-24. * dt).exp();
        gait.strike += (strike - gait.strike) * blend;
        gait.kick += (kick - gait.kick) * blend;
        gait.hook += (hook - gait.hook) * blend;
        gait.cover += (cover - gait.cover) * blend;
        gait.toss = None;
        gait.prop = None;
        if let Some(job) = job.filter(|_| actor.is_some())
            && let Some((index, def)) = content
                .game
                .interactions
                .iter()
                .enumerate()
                .find(|(_, d)| d.id == job.interaction_id)
        {
            let ring_turn = bout.is_some_and(|b| {
                b.spell.is_none() && b.motion == StyleMotion::Ring && b.will_strike()
            });
            let ring_drill = bout.is_none()
                && def.motion == Motion::Drill
                && def
                    .actions
                    .iter()
                    .any(|a| matches!(a, crate::content::GameAction::GrantStyleExperience { .. }))
                && remote
                    .map_or(&session.state.worn, |p| &p.worn)
                    .iter()
                    .filter_map(|id| content.game.equipment(id)?.combat.as_deref())
                    .any(|id| {
                        content.game.combat.iter().any(|kit| {
                            kit.id == id && kit.styles.iter().all(|s| s.motion == StyleMotion::Ring)
                        })
                    });
            if bout.is_none() || ring_turn {
                let duration = def
                    .bout
                    .as_ref()
                    .map_or(job.work_ms.unwrap_or(def.duration_ms), |b| b.turn_ms)
                    as f32
                    * 0.001;
                let elapsed = (duration - job.remaining).max(0.);
                gait.action_time = (gait.action_time + dt).clamp(elapsed, elapsed + 0.05);
                let practice = ring_turn || ring_drill;
                if !practice && def.prop.is_some() && target.is_some() {
                    gait.prop = Some(index);
                }
                gait.motion = if practice { Motion::Toss } else { def.motion };
                if gait.motion == Motion::Toss
                    && let Some(point) = target
                {
                    let height = if practice { 1.24 } else { 1.51 };
                    let landing = Vec3::new(point.x, content.world.height(point) + height, point.y);
                    gait.toss = Some(Toss {
                        landing: transform.rotation.inverse() * (landing - transform.translation),
                        progress: gait.action_time / duration.max(0.001),
                        practice,
                    });
                }
            }
        }
        let casting = job.is_some_and(|j| actor.is_some_and(|id| j.casting_for(id)));
        let working = if (target.is_some() || casting) && (bout.is_none() || gait.toss.is_some()) {
            1.
        } else {
            0.
        };
        gait.work += (working - gait.work) * (1. - (-12. * dt).exp());
        let active = if gait.since_step < 0.085 && gait.phase != 0. {
            1.
        } else {
            0.
        };
        gait.weight += (active - gait.weight) * (1. - (-18. * dt).exp());
        gait.stance = Stance::sample(&gait, time.elapsed_secs() + gait.idle_offset);
        if gait.work < 0.8 {
            gait.prop = None;
        } else if let Some(index) = gait.prop
            && content.game.interactions[index]
                .prop
                .as_ref()
                .is_some_and(|p| p.grip == crate::content::Grip::Both)
        {
            props::fit_grip(&mut gait.stance);
        }
        if local
            && !network.connected
            && (distance > 0.002
                || job.is_some()
                || session
                    .work
                    .iter()
                    .any(|job| job.gathering_for(session.actor)))
        {
            network.gestures.clear();
        }
        if job.is_none()
            && let Some(gesture) = actor.and_then(|id| network.gestures.get(&id))
        {
            transform.rotation = transform
                .rotation
                .slerp(Quat::from_rotation_y(gesture.yaw), 1. - (-12. * dt).exp());
            gait.stance.gesture(*gesture);
        }
    }
}

fn swing_weight(remaining: f32, span: f32) -> f32 {
    let t = ((span - remaining) / (span - 0.07)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

const HIP: f32 = 1.035;
const ELBOW_OFFSET: Vec3 = Vec3::new(0., -0.345, 0.);
fn shoulder_offset(side: f32) -> Vec3 {
    Vec3::new(side * 0.306, 1.58, 0.)
}
const THIGH: f32 = 0.49;
const CALF: f32 = 0.44;

#[derive(Default, Clone, Copy)]
struct Leg {
    hip: f32,
    knee: f32,
    ankle: f32,
}

impl Leg {
    // Solve a two-link leg in the forward plane. Inverse ankle rotation
    // keeps the sole level during contact, independent of torso motion.
    fn solve(forward: f32, down: f32) -> Self {
        let length = forward
            .hypot(down)
            .clamp(THIGH - CALF + 0.001, THIGH + CALF);
        let knee = ((length * length - THIGH * THIGH - CALF * CALF) / (2. * THIGH * CALF))
            .clamp(-1., 1.)
            .acos();
        let hip = -forward.atan2(down) - (CALF * knee.sin()).atan2(THIGH + CALF * knee.cos());
        Self {
            hip,
            knee,
            ankle: -hip - knee,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Limb {
    shoulder: Quat,
    elbow: Quat,
    leg: Leg,
}

#[derive(Default)]
struct Stance {
    pelvis: Vec3,
    spine: Quat,
    neck: Quat,
    sides: [Limb; 2],
}

impl Stance {
    fn gesture(&mut self, gesture: crate::protocol::Gesture) {
        use crate::protocol::Emote;
        let ease = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let t = gesture.elapsed;
        let end = gesture.kind.duration() - t;
        let weight = ease(t / 0.38) * ease(end / 0.38);
        let beat = (t * 8.).sin();
        let sway = (t * 3.).sin();
        let pull = ease((t - 0.85) / 0.72) * ease((end - 0.45) / 0.42);
        match gesture.kind {
            Emote::Lotus => {
                self.pelvis.y -= 0.04 * weight;
                self.spine *= Quat::from_rotation_y(0.35 * sway * weight);
                self.neck *= Quat::from_rotation_z(-0.2 * sway * weight);
            }
            Emote::Reel => {
                self.pelvis.y -= 0.12 * weight * (1. - pull);
                self.spine *= Quat::from_rotation_x((0.46 - 0.68 * pull) * weight);
                self.neck *= Quat::from_rotation_x(-0.19 * weight);
            }
            Emote::Drum => {
                self.spine *= Quat::from_rotation_y(0.16 * beat * weight);
                self.neck *= Quat::from_rotation_x(0.12 * weight * (t * 16.).cos());
                self.pelvis.y -= 0.024 * (1. - beat) * weight;
            }
            Emote::Wai => {
                // Bring palms together before bowing, then straighten before releasing.
                let bow = ease((t - 0.34) / 0.58) * ease((end - 0.34) / 0.58);
                self.spine *= Quat::from_rotation_x(0.36 * bow);
                self.neck *= Quat::from_rotation_x(0.18 * bow);
            }
            Emote::Wave => self.neck *= Quat::from_rotation_z(0.12 * weight),
            Emote::Cheer => {
                self.spine *= Quat::from_rotation_x(-0.09 * weight);
                self.pelvis.y -= 0.034 * (1. - beat) * weight;
            }
        }
        for (limb, side) in self.sides.iter_mut().zip([-1., 1.]) {
            // Specify both directions relative to the torso, then solve the elbow locally.
            if matches!(gesture.kind, Emote::Lotus | Emote::Reel | Emote::Drum) {
                limb.leg = Leg::solve(0., self.pelvis.y - 0.165);
            }
            let (arm, forearm) = match gesture.kind {
                Emote::Lotus => (
                    Quat::from_rotation_z(side * (1.46 + side * 0.48 * sway))
                        * Quat::from_rotation_x(-0.25),
                    Quat::from_rotation_z(side * (2.46 + side * 0.45 * sway))
                        * Quat::from_rotation_x(-0.55),
                ),
                Emote::Reel => (
                    Quat::from_rotation_x(-1.1 - pull * 0.97)
                        * Quat::from_rotation_z(side * (0.15 + pull * 0.64)),
                    Quat::from_rotation_x(-1.45 - pull * 1.13)
                        * Quat::from_rotation_z(-side * 0.28),
                ),
                Emote::Drum => (
                    Quat::from_rotation_x(-0.48 + side * beat * 0.21)
                        * Quat::from_rotation_z(side * 0.32),
                    Quat::from_rotation_x(-1.65 + side * beat * 0.78)
                        * Quat::from_rotation_z(-side * 0.22),
                ),
                Emote::Wai => (
                    Quat::from_rotation_arc(
                        Vec3::NEG_Y,
                        Vec3::new(-side * 0.046, -0.28, 0.19).normalize(),
                    ),
                    Quat::from_rotation_arc(
                        Vec3::NEG_Y,
                        Vec3::new(-side * 0.19, 0.255, 0.112).normalize(),
                    ),
                ),
                Emote::Wave if side > 0. => continue,
                Emote::Wave => (
                    Quat::from_rotation_z(side * 1.55) * Quat::from_rotation_x(-0.37),
                    Quat::from_rotation_z(side * (2.96 + 0.42 * (t * 10.).sin()))
                        * Quat::from_rotation_x(-0.18),
                ),
                Emote::Cheer => {
                    limb.leg = Leg::solve(0., self.pelvis.y - 0.165);
                    (
                        Quat::from_rotation_z(side * (2.23 + 0.23 * beat))
                            * Quat::from_rotation_x(-0.29),
                        Quat::from_rotation_z(side * 2.9) * Quat::from_rotation_x(-0.22),
                    )
                }
            };
            limb.shoulder = limb.shoulder.slerp(arm, weight);
            limb.elbow = limb.elbow.slerp(arm.inverse() * forearm, weight);
        }
    }

    fn sample(g: &Gait, clock: f32) -> Self {
        let sway = (clock * 2.3).sin();
        let walk = g.weight * (1. - g.guard) * (1. - g.work);
        let stride = if g.long_skirt {
            0.114
        } else {
            0.425 + 0.11 * g.run
        };
        let wave = (g.action_time * 6.).sin();
        let circle = (g.action_time * 6.).cos();
        let action = g.work;
        let guard = g.guard * (1. - action);
        let drill = if g.motion == Motion::Drill {
            action
        } else {
            0.
        };
        let attack = g.strike + drill * wave;
        let shoot = attack.abs();
        let lean = action
            * match g.motion {
                Motion::Bow => 0.23 + 0.16 * (1. - (g.action_time * 3.).cos()),
                Motion::Lift | Motion::Reap => 0.30 + 0.25 * wave,
                Motion::Roast => 0.24 + 0.04 * circle,
                Motion::Study => 0.27,
                Motion::Gather => 0.22 + 0.16 * wave,
                Motion::Drill => 0.,
                _ => 0.16 + 0.04 * wave,
            };
        let twist = 0.105 * g.phase.sin() * walk - attack * 0.56 - g.hook * 0.84 + g.kick * 0.31;
        let pitch = 0.015 * sway + lean + shoot * 0.12 - g.kick.abs() * 0.25 + 0.13 * g.cover
            - g.recoil * 0.18
            + walk * (0.07 + 0.14 * g.run);
        let spine = Quat::from_rotation_y(twist) * Quat::from_rotation_x(pitch);
        let idle = 1. - walk.max(action).max(guard);
        let neck = Quat::from_rotation_y(-twist * 0.86 + idle * 0.17 * (clock * 0.83).sin())
            * Quat::from_rotation_x(-pitch * 0.48 + lean * 0.51 + 0.026 * sway + 0.11 * guard);
        let travel = stride * g.phase.sin() * walk;
        let stagger = 0.18 * (guard + drill);
        let forward = travel + stagger;
        let squat = if matches!(g.motion, Motion::Lift | Motion::Reap) {
            action * (0.09 + 0.08 * wave)
        } else {
            0.
        };
        let down = ((THIGH + CALF).powi(2) - forward.powi(2)).max(0.).sqrt()
            - 0.012
            - 0.006 * sway
            - 0.065 * (guard + drill)
            - squat;
        let pelvis = Vec3::new(
            -0.031 * g.phase.cos() * walk - 0.105 * g.kick,
            0.165 + down,
            shoot * 0.11 - g.recoil * 0.075,
        );
        let sides = [-1., 1.].map(|side| {
            let swing = (side * g.phase.cos()).max(0.);
            let lift = swing.powi(2)
                * walk
                * if g.long_skirt {
                    0.043
                } else {
                    0.15 + 0.12 * g.run
                };
            let foot = (g.kick * side).max(0.);
            let leg = Leg::solve(
                side * forward * (1. - foot) - pelvis.z + 0.88 * foot * foot,
                down * (1. - foot) - lift - 0.16 * foot,
            );
            let reach = (side * attack).max(0.) + g.casting * 0.8;
            let (arm, bend, inward) = match g.motion {
                Motion::Weave => (
                    -0.71 + side * wave * 0.21,
                    -0.82,
                    0.41 + side * circle * 0.15,
                ),
                Motion::Stir if side > 0. => (
                    -0.64 + 0.23 * circle,
                    -0.55 + wave * 0.15,
                    0.36 + 0.26 * wave,
                ),
                Motion::Stir => (-0.81, -0.36, 0.17),
                Motion::Bow => (-0.44, -1.94, 0.86),
                Motion::Lift => (-0.74 - 0.19 * wave, -0.84 + 0.65 * wave, 0.26),
                Motion::Study => (-0.69, -1.33 + 0.06 * wave, 0.47),
                // Cradle the sheaf on the left while the right hand reaches
                // down, then draw the fresh stalks across to the bundle.
                Motion::Reap if side < 0. => (-0.64 - 0.25 * wave, -1.32, 0.23),
                Motion::Reap => (-0.78 + 0.36 * wave, -0.83 + 0.64 * wave, 0.69 - 0.55 * wave),
                Motion::Roast => (-1.04 + 0.10 * circle, -0.55 - 0.09 * wave, 0.19),
                Motion::Gather => (-0.91 + 0.41 * wave, -0.72 + 0.27 * wave, 0.36),
                Motion::Toss if side > 0. => {
                    let t = g.toss.map_or(1., |t| t.progress);
                    let swing = toss_swing(t);
                    (0.37 - 1.95 * swing, -0.37 - 0.12 * swing, 0.21)
                }
                Motion::Toss => (-0.42, -0.74, 0.25),
                Motion::Drill => (0., 0., 0.),
                Motion::Reach => (-1.02 - 0.33 * wave, -0.42, 0.28),
            };
            let relaxed = 1. - action.max(guard);
            let ready = guard + drill;
            let shoulder = Quat::from_rotation_y(-side * (0.2 * ready + 0.08 * action))
                * Quat::from_rotation_z(side * (0.115 + 0.021 * sway + 0.09 * ready))
                * Quat::from_rotation_x(
                    relaxed * (0.084 + side * walk * g.phase.sin() * (0.46 + 0.18 * g.run))
                        + action * arm
                        - ready * 0.62
                        - reach * 0.89,
                );
            let elbow =
                Quat::from_rotation_y(-side * (inward * action + 0.44 * ready - 0.23 * reach))
                    * Quat::from_rotation_x(
                        -relaxed * (0.24 + (0.28 + 0.68 * g.run) * walk) + action * bend
                            - 1.94 * ready
                            + 1.82 * reach,
                    );
            let arc = (side * g.hook).max(0.);
            let shoulder = shoulder
                * Quat::from_rotation_z(side * (arc * 1.04 + foot * 0.48))
                * Quat::from_rotation_x(-0.78 * arc - 0.44 * g.cover);
            let elbow = elbow
                * Quat::from_rotation_y(-side * arc * 0.88)
                * Quat::from_rotation_x(0.48 * arc + 0.26 * foot - 0.14 * g.cover);
            Limb {
                shoulder,
                elbow,
                leg,
            }
        });
        Self {
            pelvis,
            spine,
            neck,
            sides,
        }
    }
}

fn pose(actors: Query<&Gait>, mut joints: Query<(&Joint, &mut Transform)>) {
    for (joint, mut t) in &mut joints {
        let Ok(gait) = actors.get(joint.actor) else {
            continue;
        };
        let pose = &gait.stance;
        let limb = pose.sides[usize::from(joint.side > 0.)];
        match joint.kind {
            Part::Hips => t.translation = pose.pelvis,
            Part::Body => {
                t.rotation = pose.spine;
                t.translation = pose.spine * (-Vec3::Y * HIP);
            }
            Part::Head => t.rotation = pose.neck,
            Part::Arm => t.rotation = limb.shoulder,
            Part::Forearm => t.rotation = limb.elbow,
            Part::Thigh => t.rotation = Quat::from_rotation_x(limb.leg.hip),
            Part::Shin => t.rotation = Quat::from_rotation_x(limb.leg.knee),
            Part::Foot => t.rotation = Quat::from_rotation_x(limb.leg.ankle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observers_join_mid_harvest_and_put_away_props_on_recovery() {
        let db = crate::content::ContentDatabase {
            game: ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        let mut app = App::new();
        app.insert_resource(db)
            .init_resource::<crate::ui::dialogue::Conversation>()
            .init_resource::<Time>()
            .init_resource::<crate::game::GameSession>()
            .init_resource::<crate::network::NetworkClient>()
            .add_systems(Update, track_motion);
        let position = Vec3::new(-124.4, 0., -306.);
        let actor = app
            .world_mut()
            .spawn((
                crate::network::RemotePlayer {
                    position,
                    id: 17,
                    outfit: None,
                    running: false,
                    facing: 0,
                    worn: vec![],
                },
                Gait::default(),
                Transform::from_translation(position),
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(200));
        for (object, action, model) in [
            ("bend_bamboo", "cut_bamboo", "models/work-culms.glb"),
            ("paddy_-231_-640_0", "pick_rice", "models/work-sheaf.glb"),
            ("bend_fire", "roast_rice", "models/work-khao-lam.glb"),
        ] {
            app.world_mut()
                .resource_mut::<crate::game::GameSession>()
                .work = vec![crate::protocol::Work {
                owner: Some(17),
                object_id: object.into(),
                interaction_id: action.into(),
                remaining: 0.6,
                gathering: None,
                work_ms: None,
                bout: None,
            }];
            app.update();
            let gait = app.world().get::<Gait>(actor).unwrap();
            let game = &app
                .world()
                .resource::<crate::content::ContentDatabase>()
                .game;
            let def = &game.interactions[gait.prop.unwrap()];
            assert_eq!(def.prop.as_ref().unwrap().model, model);
            let elapsed = def.duration_ms as f32 * 0.001 - 0.6;
            assert!((gait.action_time - elapsed).abs() <= 0.051);
            app.world_mut()
                .resource_mut::<crate::game::GameSession>()
                .work[0]
                .owner = None;
            app.update();
            assert!(app.world().get::<Gait>(actor).unwrap().prop.is_none());
        }
    }

    #[test]
    fn dialogue_turns_the_player_without_starting_work() {
        let db = crate::content::ContentDatabase {
            game: ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        let dialogue = db
            .game
            .interactions
            .iter()
            .find(|i| i.id == "talk_kham")
            .unwrap()
            .dialogue
            .clone()
            .unwrap();
        let mut talk = crate::ui::dialogue::Conversation::default();
        talk.start(
            crate::world::WorldInteractable {
                object_id: "kham".into(),
                interaction_id: "talk_kham".into(),
                name: "Kham".into(),
                pick_size: Vec3::ONE,
                extra_pick_boxes: vec![],
                radius: 0.,
                batch: default(),
                stock_resource: None,
            },
            dialogue,
            &default(),
        );
        let mut app = App::new();
        app.insert_resource(db)
            .insert_resource(talk)
            .init_resource::<Time>()
            .init_resource::<crate::game::GameSession>()
            .init_resource::<crate::network::NetworkClient>()
            .add_systems(Update, track_motion);
        let player = app
            .world_mut()
            .spawn((
                crate::game::Player,
                Gait::default(),
                Transform::from_xyz(128., 0., -496.),
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(200));
        app.update();
        let player = app.world().entity(player);
        assert!((player.get::<Transform>().unwrap().rotation * Vec3::Z).x > 0.8);
        assert_eq!(player.get::<Gait>().unwrap().work, 0.);
    }

    #[test]
    fn speakers_turn_together_then_resume_their_own_heading() {
        let mut gait = Gait::default();
        let rest = Quat::from_rotation_y(-0.94);
        let mut npc = Transform::from_xyz(131.25, 0., -497.45).with_rotation(rest);
        let mut player = Transform::from_xyz(128., 0., -496.);
        let here = player.translation.xz();
        let there = npc.translation.xz();
        for _ in 0..45 {
            face_point(&mut player, there, 1. / 60.);
            turn_to_visitor(&mut gait, &mut npc, Some(here), 0., 1. / 60.);
        }
        let axis = (there - here).normalize();
        assert!((player.rotation * Vec3::Z).xz().dot(axis) > 0.999);
        assert!((npc.rotation * Vec3::Z).xz().dot(axis) < -0.999);
        for _ in 0..90 {
            turn_to_visitor(&mut gait, &mut npc, None, 0., 1. / 60.);
        }
        assert_eq!(npc.rotation, rest);
        turn_to_visitor(&mut gait, &mut npc, Some(here), 0., 0.2);
        let walking = npc.rotation;
        turn_to_visitor(&mut gait, &mut npc, None, 0.03, 0.1);
        assert_eq!(npc.rotation, walking);
        assert!(gait.before_dialogue.is_none());
    }

    #[test]
    fn light_ring_reaches_the_trainer_and_fades_by_the_hit() {
        let landing = Vec3::new(0., 1.24, 1.8);
        let pose = |progress| {
            ring_pose(Toss {
                landing,
                progress,
                practice: true,
            })
        };
        assert!(pose(0.61).translation.y > pose(0.33).translation.y);
        assert!(pose(0.9).translation.distance(landing) < 0.001);
        assert!(pose(0.9).scale.x > 0.);
        assert_eq!(pose(1.).scale, Vec3::ZERO);
    }

    #[test]
    fn animated_styles_keep_the_support_foot_planted() {
        for side in [-1., 1.] {
            for frame in 0..=60 {
                let weight = swing_weight(0.6 - frame as f32 * 0.01, 0.52);
                let pose = Stance::sample(
                    &Gait {
                        guard: 1.,
                        kick: side * weight,
                        ..default()
                    },
                    0.,
                );
                let support = pose.sides[usize::from(side < 0.)].leg;
                let height = pose.pelvis.y
                    - THIGH * support.hip.cos()
                    - CALF * (support.hip + support.knee).cos();
                assert!((height - 0.165).abs() < 0.0001);
                let raised = pose.sides[usize::from(side > 0.)].leg;
                let ankle = pose.pelvis.y
                    - THIGH * raised.hip.cos()
                    - CALF * (raised.hip + raised.knee).cos();
                assert!(ankle >= 0.1649);
                if frame == 60 {
                    assert!(ankle > 1.);
                }
            }
        }
    }

    #[test]
    fn stance_keeps_support_foot_flat_at_ground_height() {
        for long_skirt in [false, true] {
            for i in 0..120 {
                let phase = i as f32 * std::f32::consts::TAU / 120.;
                let gait = Gait {
                    weight: 1.,
                    phase,
                    long_skirt,
                    ..default()
                };
                let pose = Stance::sample(&gait, phase);
                for (side, limb) in [-1., 1.].into_iter().zip(pose.sides) {
                    let leg = limb.leg;
                    let ankle =
                        pose.pelvis.y - THIGH * leg.hip.cos() - CALF * (leg.hip + leg.knee).cos();
                    assert!((leg.hip + leg.knee + leg.ankle).abs() < 0.0001);
                    assert!(ankle >= 0.1649);
                    if phase.cos() * side <= 0. {
                        assert!((ankle - 0.165).abs() < 0.0001);
                    }
                }
            }
        }
    }

    #[test]
    fn timed_actions_have_repeatable_distinct_gestures() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let sample = |id: &str, clock| {
            let motion = game
                .interactions
                .iter()
                .find(|a| a.id == id)
                .unwrap()
                .motion;
            let g = Gait {
                motion,
                work: 1.,
                action_time: 0.43,
                ..default()
            };
            Stance::sample(&g, clock).sides[1].elbow
        };
        let lift = sample("fish_prawns", 1.);
        assert_eq!(lift, sample("haul_prawns", 7.));
        for other in ["cook_wok", "pray", "weave_basket"] {
            assert!(lift.angle_between(sample(other, 1.)) > 0.1);
        }
    }
}
