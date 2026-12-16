use super::*;
use crate::content::Hoist;

#[derive(Component)]
pub(super) struct Rig {
    spec: Hoist,
    arm: Entity,
    load: Entity,
    clock: RecoveryClock,
    lift: f32,
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer, root: Entity, h: &Hoist) {
    let mut part = |parent, path: &String, transform| {
        commands
            .spawn((
                ChildOf(parent),
                WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path.clone()))),
                transform,
                Visibility::Inherited,
            ))
            .id()
    };
    let (lever, hanging) = pose(h, 0.);
    let arm = part(root, &h.arm, lever);
    let load = part(root, &h.load, hanging);
    let cargo = part(load, &h.cargo, Transform::default());
    commands.entity(cargo).insert(ResourceVisual {
        root,
        depleted: false,
    });
    commands.entity(root).insert(Rig {
        spec: h.clone(),
        arm,
        load,
        clock: default(),
        lift: 0.,
    });
}

// The load follows the tip but hangs vertically at every lever angle.
fn pose(h: &Hoist, lift: f32) -> (Transform, Transform) {
    let angle = h.rest + (h.raised - h.rest) * lift;
    let arm =
        Transform::from_translation(h.pivot.into()).with_rotation(Quat::from_rotation_z(angle));
    let load = Transform::from_translation(arm.transform_point(Vec3::X * h.length));
    (arm, load)
}

fn lift_fraction(clock: &RecoveryClock, working: bool, return_seconds: f32) -> f32 {
    let t = if working {
        (clock.progress() - 0.06) / 0.74
    } else {
        1. - clock.elapsed() / return_seconds.min(clock.duration)
    }
    .clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn animate(
    session: Res<crate::game::GameSession>,
    content: Res<ContentDatabase>,
    time: Res<Time>,
    mut rigs: Query<(&WorldInteractable, &mut Rig)>,
    mut transforms: Query<&mut Transform>,
) {
    for (target, mut rig) in &mut rigs {
        let job = session.work.iter().find(|w| {
            w.object_id == target.object_id
                && w.interaction_id == target.interaction_id
                && !w.yielding()
        });
        let lift = if let Some((job, def)) = job.and_then(|job| {
            content
                .game
                .interactions
                .iter()
                .find(|d| d.id == job.interaction_id)
                .map(|d| (job, d))
        }) {
            let working = job.owner.is_some();
            let ms = if working {
                job.work_ms.unwrap_or(def.duration_ms)
            } else {
                def.recovery_ms
            };
            rig.clock
                .update(ms as f32 / 1000., job.remaining, time.delta_secs());
            lift_fraction(&rig.clock, working, rig.spec.return_seconds)
        } else {
            if rig.lift == 0. && rig.clock.duration == 0. {
                continue;
            }
            rig.clock = default();
            // A cancelled action has no recovery record.
            (rig.lift - time.delta_secs() * 3.).max(0.)
        };
        if lift == rig.lift {
            continue;
        }
        if let Ok([mut arm, mut load]) = transforms.get_many_mut([rig.arm, rig.load]) {
            (*arm, *load) = pose(&rig.spec, lift);
            rig.lift = lift;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_arrivals_see_the_same_lift_and_return() {
        let mut clock = RecoveryClock::default();
        for (duration, remaining, expected) in [
            (2.5, 2.5, 0.),
            (2.5, 1.425, 0.5),
            (2.5, 0., 1.),
            (10., 10., 1.),
            (10., 9.2, 0.5),
            (10., 5., 0.),
        ] {
            clock.update(duration, remaining, 0.);
            assert!((lift_fraction(&clock, duration == 2.5, 1.6) - expected).abs() < 0.001);
        }
    }
    #[test]
    fn basket_hangs_level_on_a_fixed_length_arm() {
        let h = Hoist {
            arm: default(),
            load: default(),
            cargo: default(),
            pivot: [1., 2., 3.],
            length: 2.,
            rest: 0.,
            raised: 1.,
            return_seconds: 1.,
        };
        for t in [0., 0.5, 1.] {
            let (arm, load) = pose(&h, t);
            assert!((arm.translation.distance(load.translation) - h.length).abs() < 0.001);
            assert_eq!(load.rotation, Quat::IDENTITY);
            assert!((load.translation.y - 2. - 2. * t.sin()).abs() < 0.001);
        }
    }
}
