//! Lotus petals for spells and a gold rosette for charged turns. Both follow shared job time.
use crate::{
    content::ContentDatabase,
    game::{GameSession, Player},
    network::RemotePlayer,
};
use bevy::prelude::*;

#[derive(Component)]
struct Petal(u8);

#[derive(Component)]
struct Casting;

struct Art {
    petal: Handle<Mesh>,
    amber: Handle<StandardMaterial>,
    jade: Handle<StandardMaterial>,
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, animate);
}

fn animate(
    mut commands: Commands,
    session: Res<GameSession>,
    content: Res<ContentDatabase>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut art: Local<Option<Art>>,
    actors: Query<
        (
            Entity,
            Option<&RemotePlayer>,
            Has<Casting>,
            &Children,
            &Transform,
        ),
        Or<(With<Player>, With<RemotePlayer>)>,
    >,
    mut petals: Query<(&Petal, &mut Transform), (Without<Player>, Without<RemotePlayer>)>,
) {
    if petals.is_empty()
        && !session.work.iter().any(|job| {
            job.object_id.is_empty()
                || job
                    .bout
                    .as_ref()
                    .is_some_and(|b| b.spell.is_some() || b.charged)
        })
    {
        return;
    }
    for (entity, remote, casting, children, root) in &actors {
        let id = remote.map_or(session.actor, |r| r.id);
        let mut destination = None;
        let mut charged = false;
        let progress = session
            .work
            .iter()
            .find(|w| {
                w.casting_for(id)
                    || w.owner == Some(id)
                        && w.bout
                            .as_ref()
                            .is_some_and(|b| (b.spell.is_some() || b.charged) && b.will_strike())
            })
            .and_then(|w| {
                charged = w.bout.as_ref().is_some_and(|b| b.charged);
                let d = content
                    .game
                    .interactions
                    .iter()
                    .find(|d| d.id == w.interaction_id)?;
                let duration = if let Some(rules) = &d.bout {
                    let object = content.world.objects.iter().find(|o| o.id == w.object_id)?;
                    let target = Vec3::from_array(object.position) + 1.35 * Vec3::Y;
                    destination = Some(root.compute_affine().inverse().transform_point3(target));
                    rules.turn_ms
                } else {
                    d.duration_ms
                };
                Some((1. - w.remaining * 1000. / duration.max(1) as f32).clamp(0., 1.))
            });
        if progress.is_some() && !casting {
            let art = art.get_or_insert_with(|| {
                let mut paint = |color| {
                    materials.add(StandardMaterial {
                        base_color: color,
                        unlit: true,
                        ..default()
                    })
                };
                Art {
                    petal: meshes.add(Sphere::new(1.).mesh().ico(0).unwrap()),
                    amber: paint(Color::srgb(1., 0.78, 0.24)),
                    jade: paint(Color::srgb(0.34, 1., 0.88)),
                }
            });
            commands.entity(entity).insert(Casting).with_children(|p| {
                for n in 0..12 {
                    p.spawn((
                        Petal(n),
                        Mesh3d(art.petal.clone()),
                        MeshMaterial3d(if charged || n % 2 == 0 {
                            art.amber.clone()
                        } else {
                            art.jade.clone()
                        }),
                        Transform::from_scale(Vec3::ZERO),
                        bevy::light::NotShadowCaster,
                    ));
                }
            });
        }
        if !casting {
            continue;
        }
        if progress.is_none() {
            commands.entity(entity).remove::<Casting>();
        }
        for child in children.iter() {
            let Ok((Petal(n), mut transform)) = petals.get_mut(child) else {
                continue;
            };
            let Some(t) = progress else {
                commands.entity(child).despawn();
                continue;
            };
            let a = f32::from(*n) * std::f32::consts::TAU / 12. + t * 5.5;
            let (x, z) = a.sin_cos();
            let bloom = (t * std::f32::consts::PI).sin().max(0.);
            if charged {
                // Two staggered six-petal rings unfurl, then contract on the last beat.
                let outer = *n % 2 == 0;
                let phase = f32::from(*n) * std::f32::consts::TAU / 12.
                    + if outer { t * 1.35 } else { -t * 1.35 };
                let (x, z) = phase.sin_cos();
                let radius = if outer {
                    0.56 + 0.25 * bloom
                } else {
                    0.38 + 0.18 * bloom
                };
                transform.translation =
                    Vec3::new(x * radius, 0.1 + 1.12 * t * t, z * radius + 0.44 * t);
                transform.rotation = Quat::from_rotation_y(phase) * Quat::from_rotation_x(1.18 - t);
                transform.scale =
                    Vec3::new(0.065, if outer { 0.21 } else { 0.13 }, 0.052) * (t * 5.).min(1.);
                continue;
            }
            if let Some(end) = destination {
                // Gather around the hands, travel in a spiral and bloom on contact.
                let flight = ((t - 0.48) / 0.46).clamp(0., 1.);
                let radius = 0.1 + 0.26 * (1. - flight) + 0.32 * flight.powi(6);
                let start = Vec3::new(0., 1.46, 0.56);
                transform.translation = start.lerp(end, flight)
                    + Vec3::new(
                        x * radius,
                        z * radius + 0.24 * (std::f32::consts::PI * flight).sin(),
                        0.11 * (2. * a).sin(),
                    );
                transform.rotation =
                    Quat::from_rotation_z(-a) * Quat::from_rotation_x(flight * 1.3);
                transform.scale = Vec3::new(0.05, 0.14, 0.05) * (t * 6.).min(1.);
                continue;
            }
            let radius = 0.18 + 0.64 * bloom;
            transform.translation = Vec3::new(
                x * radius,
                0.12 + 1.5 * t + 0.13 * (a * 3.).sin(),
                z * radius,
            );
            transform.rotation = Quat::from_rotation_y(a) * Quat::from_rotation_z(-0.75);
            transform.scale = Vec3::new(0.045, 0.115, 0.034) * bloom.sqrt();
        }
    }
}
