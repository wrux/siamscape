use crate::content::CharacterRig;
use bevy::prelude::*;

#[derive(Component, Default)]
struct Gait {
    long_skirt: bool,
    previous: Option<Vec2>,
    work: f32,
    guard: f32,
    strike: f32,
    recoil: f32,
    phase: f32,
    weight: f32,
    since_step: f32,
}

#[derive(Component)]
struct Joint {
    actor: Entity,
    kind: Part,
    side: f32,
}

enum Part {
    Body,
    Arm,
    Thigh,
    Shin,
}

pub fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (track_motion, pose)
            .chain()
            .before(TransformSystems::Propagate),
    );
}

pub fn spawn(commands: &mut Commands, assets: &AssetServer, root: Entity, rig: &CharacterRig) {
    commands.entity(root).insert(Gait {
        long_skirt: rig.long_skirt,
        ..default()
    });
    let mut joint = |parent: Entity, path: &str, kind: Part, side: f32, offset: Vec3| {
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
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(path.to_owned()));
        commands.entity(pivot).with_child(WorldAssetRoot(scene));
        pivot
    };
    let body = joint(root, &rig.body, Part::Body, 0., Vec3::ZERO);
    for side in [-1., 1.] {
        joint(
            body,
            &rig.arm,
            Part::Arm,
            side,
            Vec3::new(side * 0.306, 1.58, 0.),
        );
        let hip = joint(
            body,
            &rig.thigh,
            Part::Thigh,
            side,
            Vec3::new(side * if rig.long_skirt { 0.098 } else { 0.138 }, 1.035, 0.),
        );
        joint(hip, &rig.shin, Part::Shin, side, Vec3::new(0., -0.49, 0.));
    }
}

fn track_motion(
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
    let mut positions = std::collections::HashMap::new();
    if session.work.iter().any(|job| job.bout.is_some()) {
        for (_, transform, local, remote, _) in actors.iter() {
            if local {
                positions.insert(session.actor, transform.translation.xz());
            }
            if let Some(remote) = remote {
                positions.insert(remote.0, transform.translation.xz());
            }
        }
    }
    for (mut gait, mut transform, local, remote, resident) in &mut actors {
        let at = transform.translation.xz();
        let delta = at - gait.previous.replace(at).unwrap_or(at);
        let distance = delta.length();
        gait.since_step += dt;
        if distance > 0.002 && distance < 1.5 {
            gait.since_step = 0.;
            gait.phase = (gait.phase + distance * 3.2) % std::f32::consts::TAU;
            let facing = Quat::from_rotation_y(delta.x.atan2(delta.y));
            transform.rotation = transform.rotation.slerp(facing, 1. - (-19. * dt).exp());
        }
        let actor = if local {
            Some(session.actor)
        } else {
            remote.map(|id| id.0)
        };
        let job = session.work.iter().find(|job| {
            job.owner.is_some()
                && (job.owner == actor
                    || (job.bout.is_some()
                        && resident.is_some_and(|npc| npc.object_id == job.object_id)))
        });
        let target = job.and_then(|job| {
            if actor.is_some() {
                content
                    .world
                    .objects
                    .iter()
                    .find(|o| o.id == job.object_id)
                    .map(|o| Vec3::from_array(o.position).xz())
            } else {
                positions.get(&job.owner?).copied()
            }
        });
        if let Some(position) = target {
            let toward = position - at;
            let facing = Quat::from_rotation_y(toward.x.atan2(toward.y));
            transform.rotation = transform.rotation.slerp(facing, 1. - (-14. * dt).exp());
        }
        let bout = job.and_then(|w| w.bout.as_ref());
        let guard = if bout.is_some() { 1. } else { 0. };
        gait.guard += (guard - gait.guard) * (1. - (-16. * dt).exp());
        gait.strike = 0.;
        gait.recoil = 0.;
        if let (Some(bout), Some(job)) = (bout, job) {
            let attacking = (bout.turn % 2 == 0) == actor.is_some();
            let pulse = (1. - (job.remaining - 0.065).abs() / 0.22).clamp(0., 1.);
            if attacking {
                gait.strike = if (bout.turn / 2) % 2 == 0 {
                    pulse
                } else {
                    -pulse
                };
            } else {
                gait.recoil = pulse;
            }
        }
        let working = if target.is_some() && bout.is_none() {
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
    }
}

fn pose(time: Res<Time>, actors: Query<&Gait>, mut joints: Query<(&Joint, &mut Transform)>) {
    for (joint, mut t) in &mut joints {
        let Ok(gait) = actors.get(joint.actor) else {
            continue;
        };
        let stride = gait.phase.sin() * joint.side * gait.weight;
        let bend = (gait.phase.cos() * joint.side).max(0.) * gait.weight;
        let step = if gait.long_skirt { 0.215 } else { 1. };
        let reach = gait.work * (0.83 + 0.31 * (time.elapsed_secs() * 6.).sin());
        match joint.kind {
            Part::Body => {
                t.translation.y = 0.07 + 0.012 * (time.elapsed_secs() * 2.4).sin()
                    - step * gait.weight * 0.076 * gait.phase.sin().powi(2);
                t.translation.z = gait.strike.abs() * 0.24 - gait.recoil * 0.13;
                t.rotation = Quat::from_rotation_y(
                    gait.phase.sin() * gait.weight * 0.095 - gait.strike * 0.65,
                ) * Quat::from_rotation_x(
                    reach * 0.11 + gait.strike.abs() * 0.09 - gait.recoil * 0.2,
                );
            }
            Part::Arm => {
                t.rotation = Quat::from_rotation_z(
                    joint.side * (0.12 + 0.025 * (time.elapsed_secs() * 2.4).sin()),
                ) * Quat::from_rotation_x(
                    stride * 0.55
                        - 0.09
                        - reach
                        - gait.guard * 0.83
                        - (gait.strike * joint.side).max(0.) * 0.67,
                )
            }
            Part::Thigh => {
                t.rotation = Quat::from_rotation_x(step * (-stride * 0.54 - bend * 0.31))
            }
            Part::Shin => t.rotation = Quat::from_rotation_x(step * bend * 0.85),
        }
    }
}
