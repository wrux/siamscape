//! A small spiral of lotus petals. Progress follows the same world clock as the cast.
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
        (Entity, Option<&RemotePlayer>, Has<Casting>, &Children),
        Or<(With<Player>, With<RemotePlayer>)>,
    >,
    mut petals: Query<(&Petal, &mut Transform)>,
) {
    if petals.is_empty() && !session.work.iter().any(|job| job.object_id.is_empty()) {
        return;
    }
    for (entity, remote, casting, children) in &actors {
        let id = remote.map_or(session.actor, |r| r.id);
        let progress = session
            .work
            .iter()
            .find(|w| w.casting_for(id))
            .and_then(|w| {
                let d = content
                    .game
                    .interactions
                    .iter()
                    .find(|d| d.id == w.interaction_id)?;
                Some((1. - w.remaining * 1000. / d.duration_ms.max(1) as f32).clamp(0., 1.))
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
                        MeshMaterial3d(if n % 2 == 0 {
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
