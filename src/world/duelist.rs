//! A hovering opponent stays anchored to its spawn for navigation. Only
//! the visible model follows the fighter and reacts to authoritative turns.
use super::*;
use crate::{
    game::{GameSession, Player},
    network::RemotePlayer,
};

#[derive(Component, Default)]
pub(super) struct Duelist {
    facing: Quat,
    offset: Vec3,
}

pub(super) fn animate(
    time: Res<Time>,
    session: Res<GameSession>,
    content: Res<ContentDatabase>,
    variants: Query<&ResourceVisual>,
    objects: Query<(&WorldInteractable, &GlobalTransform)>,
    players: Query<
        (&GlobalTransform, Option<&RemotePlayer>),
        Or<(With<Player>, With<RemotePlayer>)>,
    >,
    mut parts: Query<(&ChildOf, &IdlePart, &mut Duelist, &mut Transform)>,
) {
    let blend = 1. - (-16. * time.delta_secs()).exp();
    for (parent, part, mut spirit, mut pose) in &mut parts {
        let Ok(visual) = variants.get(parent.parent()) else {
            continue;
        };
        let Ok((object, origin)) = objects.get(visual.root) else {
            continue;
        };
        let mut aim = Quat::IDENTITY;
        let mut offset = Vec3::Y * (time.elapsed_secs() * part.speed + part.offset).sin() * 0.085;
        if let Some(job) = session
            .work
            .iter()
            .find(|w| w.object_id == object.object_id)
            && let (Some(owner), Some(bout)) = (job.owner, &job.bout)
            && let Some((actor, _)) = players
                .iter()
                .find(|(_, p)| p.map_or(session.actor, |r| r.id) == owner)
            && let Some(rules) = content
                .game
                .interactions
                .iter()
                .find(|a| a.id == job.interaction_id)
                .and_then(|a| a.bout.as_ref())
        {
            let local = origin
                .affine()
                .inverse()
                .transform_point3(actor.translation());
            aim = Quat::from_rotation_y(local.x.atan2(local.z));
            let phase = (1. - job.remaining * 1000. / rules.turn_ms as f32).clamp(0., 1.);
            if bout.turn % 2 == 1 {
                // A short recoil from the previous hit followed by a forward sweep.
                let recoil = if bout.last_hit > 0 {
                    (1. - phase * 4.).max(0.)
                } else {
                    0.
                };
                let sweep = phase.powi(4);
                offset += aim
                    * Vec3::new(
                        0.,
                        0.16 * (phase * std::f32::consts::PI).sin(),
                        0.62 * sweep - 0.22 * recoil,
                    );
                aim *= Quat::from_rotation_x(0.32 * sweep - 0.24 * recoil);
            }
        }
        spirit.facing = spirit.facing.slerp(aim, blend);
        spirit.offset = spirit.offset.lerp(offset, blend);
        pose.translation = part.pivot + spirit.offset;
        // animate_parts writes a fresh local rocking rotation each frame.
        pose.rotation = spirit.facing * pose.rotation;
    }
}
