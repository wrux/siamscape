use super::*;
use crate::{
    game::{MoveTarget, OrbitCamera},
    navigation::Route,
};

#[derive(Component)]
pub(crate) struct North;

#[derive(Component)]
pub(crate) enum Mark {
    Heading,
    Destination,
    Trail(usize),
}

const DOTS: usize = 64;

pub(super) fn setup(commands: &mut Commands, map: Entity) {
    commands.entity(map).with_children(|p| {
        for i in 0..DOTS {
            p.spawn((
                Mark::Trail(i),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(3),
                    height: px(3),
                    display: Display::None,
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50., -50.)),
                BackgroundColor(CREAM),
                ZIndex(1),
            ));
        }
        p.spawn((
            Mark::Destination,
            Node {
                position_type: PositionType::Absolute,
                width: px(2),
                height: px(14),
                display: Display::None,
                ..default()
            },
            UiTransform::from_translation(Val2::percent(-50., -100.)),
            BackgroundColor(CREAM),
            ZIndex(4),
            children![(
                Node {
                    position_type: PositionType::Absolute,
                    left: px(1),
                    width: px(12),
                    height: px(8),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.94, 0.16, 0.07)),
                BorderColor::all(INK)
            )],
        ));
        p.spawn((
            Mark::Heading,
            Node {
                position_type: PositionType::Absolute,
                width: px(6),
                height: px(6),
                border: UiRect::all(px(1)),
                ..default()
            },
            UiTransform {
                translation: Val2::percent(-50., -50.),
                rotation: Rot2::degrees(45.),
                ..default()
            },
            BorderColor::all(INK),
            BackgroundColor(CREAM),
            ZIndex(3),
        ));
    });
}

pub(super) fn update(
    route: Res<Route>,
    target: Res<MoveTarget>,
    orbit: Res<OrbitCamera>,
    player: Single<&Transform, With<Player>>,
    mut marks: Query<(&Mark, &mut Node)>,
) {
    let here = player.translation.xz();
    let forward = Vec2::new(-orbit.yaw.sin(), -orbit.yaw.cos());
    // Route is a stack, so sample from its end point to keep the trail still as we walk.
    let stride = route.points.len().div_ceil(DOTS).max(3);
    for (mark, mut node) in &mut marks {
        let point = match mark {
            Mark::Heading => Some(here + forward * 5.5),
            Mark::Destination => target.0.map(|p| p.xz()),
            Mark::Trail(i) => target
                .0
                .and_then(|_| route.points.get((i + 1) * stride - 1).copied()),
        };
        let display = if point.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if let Some(p) = point {
            let x = percent(50. + p.x / 1.16);
            let y = percent(50. + p.y / 1.16);
            if node.left != x || node.top != y {
                node.left = x;
                node.top = y;
            }
        }
    }
}
