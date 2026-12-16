// Work props are visual only. Their lifetime follows the public job owner,
// so observers and late arrivals need no inventory or extra network messages.
use super::{ELBOW_OFFSET, Gait, HIP, Stance, shoulder_offset};
use crate::content::{ContentDatabase, Grip, WorkProp};
use bevy::prelude::*;

// Local centre of the palm in tools/characters.py, relative to the elbow.
const PALM: Vec3 = Vec3::new(0., -0.324, 0.049);

fn hands(stance: &Stance) -> [Vec3; 2] {
    [0, 1].map(|i| {
        let limb = stance.sides[i];
        let shoulder = shoulder_offset(if i == 0 { -1. } else { 1. });
        stance.pelvis
            + stance.spine
                * (shoulder - Vec3::Y * HIP + limb.shoulder * (ELBOW_OFFSET + limb.elbow * PALM))
    })
}

// Rotate the shoulder, preserving elbow flex and arm length, to hold a
// rigid 54 cm grip. The underlying lift still controls height and reach.
pub(super) fn fit_grip(stance: &mut Stance) {
    for (limb, side) in stance.sides.iter_mut().zip([-1., 1.]) {
        let arm = limb.shoulder * (ELBOW_OFFSET + limb.elbow * PALM);
        let x = side * 0.27 - shoulder_offset(side).x;
        let reach = (arm.length_squared() - x * x).max(0.).sqrt();
        if let Some(axis) = arm.yz().try_normalize() {
            let target = Vec3::new(x, axis.x * reach, axis.y * reach);
            limb.shoulder =
                Quat::from_rotation_arc(arm.normalize(), target.normalize()) * limb.shoulder;
        }
    }
}

fn placement(stance: &Stance, prop: &WorkProp, elapsed: f32) -> Transform {
    let [left, right] = hands(stance);
    let pitch = Quat::from_rotation_x(prop.pitch + prop.turn * (elapsed * 6.).sin());
    // Keep the basket upright as elbows bend. A two-handed grip also
    // follows the line between the palms so the crossbar stays in both.
    match prop.grip {
        Grip::Both => {
            let span = right - left;
            let align = span
                .try_normalize()
                .map_or(Quat::IDENTITY, |dir| Quat::from_rotation_arc(Vec3::X, dir));
            Transform::from_translation((left + right) * 0.5).with_rotation(align * pitch)
        }
        Grip::Left => Transform::from_translation(left).with_rotation(pitch),
        Grip::RightWrist => {
            let arm = stance.sides[1];
            let wrist = stance.spine * arm.shoulder * arm.elbow;
            Transform::from_translation(right).with_rotation(wrist * pitch)
        }
        Grip::Right => Transform::from_translation(right).with_rotation(pitch),
    }
}

#[derive(Component)]
pub(super) struct Held(usize);

pub(super) fn update(
    mut commands: Commands,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    actors: Query<
        (Entity, &Gait, Option<&Children>),
        Or<(
            With<crate::game::Player>,
            With<crate::network::RemotePlayer>,
        )>,
    >,
    mut props: Query<(&Held, &mut Transform)>,
    mut cache: Local<std::collections::HashMap<String, WorldAssetRoot>>,
) {
    for (actor, gait, children) in &actors {
        let current = children.and_then(|c| c.iter().find(|e| props.contains(*e)));
        let desired = gait
            .prop
            .and_then(|i| Some((i, db.game.interactions.get(i)?.prop.as_ref()?)));
        if let Some(entity) = current {
            if let Some((index, prop)) = desired
                && let Ok((held, mut pose)) = props.get_mut(entity)
                && held.0 == index
            {
                *pose = placement(&gait.stance, prop, gait.action_time);
                continue;
            }
            commands.entity(entity).despawn();
        }
        if let Some((index, prop)) = desired {
            let model = cache.entry(prop.model.clone()).or_insert_with(|| {
                WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(prop.model.clone())))
            });
            commands.entity(actor).with_child((
                Held(index),
                WorldAssetRoot(model.0.clone()),
                placement(&gait.stance, prop, gait.action_time),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::GameDefinitions;

    #[test]
    fn roasting_turns_the_tube_around_the_grip() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let roast = game
            .interactions
            .iter()
            .find(|a| a.id == "roast_rice")
            .unwrap();
        let tube = roast.prop.as_ref().unwrap();
        assert_eq!(tube.grip, Grip::Both);
        let mut stance = Stance::sample(
            &Gait {
                work: 1.,
                motion: roast.motion,
                ..default()
            },
            0.,
        );
        fit_grip(&mut stance);
        let a = placement(&stance, tube, std::f32::consts::PI / 12.);
        let b = placement(&stance, tube, std::f32::consts::PI / 4.);
        assert!(a.rotation.angle_between(b.rotation) > 2.);
        for grip in [-0.27, 0.27] {
            let point = Vec3::X * grip;
            assert!(a.transform_point(point).distance(b.transform_point(point)) < 0.001);
        }
    }

    #[test]
    fn props_stay_in_hand_across_the_work_cycle() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        for action in &game.interactions {
            let Some(prop) = &action.prop else { continue };
            for frame in 0..120 {
                let t = frame as f32 * 0.025;
                let gait = Gait {
                    motion: action.motion,
                    action_time: t,
                    work: 1. - (-12. * t).exp(),
                    ..default()
                };
                let mut stance = Stance::sample(&gait, t);
                if prop.grip == Grip::Both {
                    fit_grip(&mut stance);
                }
                let [left, right] = hands(&stance);
                let pose = placement(&stance, prop, t);
                match prop.grip {
                    Grip::Left => assert_eq!(pose.translation, left),
                    Grip::Right | Grip::RightWrist => assert_eq!(pose.translation, right),
                    Grip::Both => {
                        for (palm, offset) in [(left, -0.27), (right, 0.27)] {
                            let error = pose.transform_point(Vec3::X * offset).distance(palm);
                            assert!(error < 0.005, "{} at {t}: {error}", action.id);
                        }
                    }
                }
            }
        }
    }
}
