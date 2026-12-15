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
    Compass,
    Pin,
    ChartPin,
    PinButtons,
    LongTrail(usize),
    Destination,
    Trail(usize),
}

const DOTS: usize = 64;

#[derive(Component)]
pub(crate) enum MapControl {
    Run,
    Toggle,
    City(String),
    Chart,
    Objective,
    ClearPin,
}

#[derive(Component)]
pub(crate) struct Atlas;
#[derive(Component)]
pub(super) struct Terrain;
#[derive(Component)]
pub(super) struct Locator;
#[derive(Component)]
pub(super) struct MapStatus;
#[derive(Component)]
pub(super) struct CityLabel;

const SCALE: f32 = 2.;
const SIZE: Vec2 = Vec2::new(194., 168.);
const SIDE: f32 = 144.;
const PAD: f32 = 96.;

pub(crate) fn unproject(uv: Vec2, here: Vec2, yaw: f32) -> Vec2 {
    here + Rot2::radians(-yaw) * (uv * SIZE / SCALE)
}

pub(super) fn place(node: &mut Node, point: Vec2, here: Vec2, yaw: f32) {
    let delta = Rot2::radians(yaw) * (point - here) * SCALE;
    let display = if delta.abs().cmple(SIZE * 0.5).all() {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
    if display == Display::Flex {
        let p = delta + SIZE * 0.5;
        if node.left != px(p.x) || node.top != px(p.y) {
            node.left = px(p.x);
            node.top = px(p.y);
        }
    }
}

pub(crate) fn map_rect(world: &crate::content::WorldDefinition) -> Rect {
    let [l, t, r, b] = world.bounds.map(|v| v as f32);
    Rect::new(l, t, r, b)
}

fn chart_node(uv: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(uv.x * 100.),
        top: percent(uv.y * 100.),
        ..default()
    }
}

fn pin(mark: Mark) -> impl Bundle {
    (
        mark,
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            width: px(14),
            height: px(14),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        UiTransform {
            translation: Val2::percent(-50., -50.),
            rotation: Rot2::degrees(45.),
            ..default()
        },
        BorderColor::all(Color::srgb(0.38, 1., 0.88)),
        ZIndex(4),
        children![(
            Node {
                width: percent(100),
                height: percent(100),
                border: UiRect::all(px(2)),
                ..default()
            },
            BorderColor::all(Color::srgb(0.025, 0.22, 0.23))
        )],
    )
}

pub(super) fn setup(
    commands: &mut Commands,
    map: Entity,
    assets: &AssetServer,
    db: &ContentDatabase,
) {
    let bounds = map_rect(&db.world);
    commands
        .spawn((
            Atlas,
            GlobalZIndex(170),
            UiTransform::from_translation(Val2::percent(-50., -50.)),
            Node {
                display: Display::None,
                left: percent(50.),
                top: percent(50.),
                width: px(640),
                height: px(684),
                border: UiRect::all(px(3)),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8),
                ..default()
            },
            BorderColor::all(GOLD),
            BackgroundColor(INK),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                children![
                    label("THE RIVER KINGDOMS", 19., GOLD),
                    (
                        Mark::PinButtons,
                        Node {
                            display: Display::None,
                            column_gap: px(18),
                            ..default()
                        },
                        children![
                            (
                                MapControl::Objective,
                                RelativeCursorPosition::default(),
                                label("Teleport to pin", 16., Color::srgb(0.38, 1., 0.88))
                            ),
                            (
                                MapControl::ClearPin,
                                RelativeCursorPosition::default(),
                                label("Unpin", 16., CREAM)
                            )
                        ]
                    ),
                    (
                        MapControl::Toggle,
                        RelativeCursorPosition::default(),
                        label("Close [M]", 16., CREAM)
                    )
                ],
            ));
            root.spawn((
                MapControl::Chart,
                RelativeCursorPosition::default(),
                ImageNode::new(assets.load("ui/routes.png"))
                    .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                Node {
                    width: px(600),
                    height: px(588),
                    flex_shrink: 0.,
                    ..default()
                },
            ))
            .with_children(|chart| {
                chart.spawn((
                    pin(Mark::ChartPin),
                    MapControl::Objective,
                    RelativeCursorPosition::default(),
                ));
                for i in 0..DOTS {
                    chart.spawn((
                        Mark::LongTrail(i),
                        Node {
                            width: px(5),
                            height: px(5),
                            display: Display::None,
                            border_radius: BorderRadius::all(px(3)),
                            ..chart_node(Vec2::ZERO)
                        },
                        UiTransform::from_translation(Val2::percent(-50., -50.)),
                        BackgroundColor(Color::srgb(0.78, 0.12, 0.06)),
                    ));
                }
                for district in db.world.districts.iter().filter(|d| d.city) {
                    let [l, t, r, b] = district.bounds;
                    let uv = (Vec2::new(l + r, t + b) * 0.5 - bounds.min) / bounds.size();
                    chart.spawn((
                        MapControl::City(district.id.clone()),
                        RelativeCursorPosition::default(),
                        Node {
                            width: px(52),
                            height: px(32),
                            ..chart_node(uv)
                        },
                        UiTransform::from_translation(Val2::percent(-50., -75.)),
                    ));
                    let mut node = chart_node(uv);
                    node.padding = UiRect::axes(px(6), px(3));
                    chart.spawn((
                        MapControl::City(district.id.clone()),
                        RelativeCursorPosition::default(),
                        CityLabel,
                        node,
                        UiTransform::from_translation(Val2::percent(
                            -50.,
                            if uv.y > 0.94 { -235. } else { 38. },
                        )),
                        BackgroundColor(INK),
                        children![label(&district.name, 15., GOLD)],
                    ));
                }
                chart.spawn((
                    Locator,
                    Node {
                        width: px(12),
                        height: px(12),
                        border_radius: BorderRadius::all(px(6)),
                        border: UiRect::all(px(2)),
                        ..chart_node(Vec2::ZERO)
                    },
                    UiTransform::from_translation(Val2::percent(-50., -50.)),
                    BackgroundColor(Color::srgb(0.87, 0.12, 0.08)),
                    BorderColor::all(Color::WHITE),
                    ZIndex(3),
                ));
            });
            root.spawn((MapStatus, label("", 14., CREAM)));
        });
    commands.entity(map).with_child((
        Terrain,
        ImageNode::new(assets.load("ui/region.png"))
            .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
        Node {
            position_type: PositionType::Absolute,
            left: px((SIZE.x - SIDE * SCALE) / 2.),
            top: px((SIZE.y - SIDE * SCALE) / 2.),
            width: px(SIDE * SCALE),
            height: px(SIDE * SCALE),
            ..default()
        },
    ));

    commands.entity(map).with_children(|p| {
        p.spawn(pin(Mark::Pin));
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
            Mark::Compass,
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::horizontal(px(3)),
                ..default()
            },
            UiTransform::from_translation(Val2::percent(-50., -50.)),
            BackgroundColor(INK),
            ZIndex(5),
            children![label("N", 13., GOLD)],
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
    tracking: Res<journal::Tracking>,
    route: Res<Route>,
    target: Res<MoveTarget>,
    orbit: Res<OrbitCamera>,
    player: Single<&Transform, With<Player>>,
    mut marks: Query<(&Mark, &mut Node), Without<Locator>>,
    mut terrain: Single<(&mut ImageNode, &mut UiTransform), With<Terrain>>,
    mut locator: Single<&mut Node, With<Locator>>,
    mut status: Single<&mut Text, With<MapStatus>>,
    controls: Query<(&MapControl, &RelativeCursorPosition)>,
    mut labels: Query<(&MapControl, &mut BackgroundColor), With<CityLabel>>,
    db: Res<ContentDatabase>,
    cache: Res<crate::world::ChunkCache>,
) {
    let here = player.translation.xz();
    let bounds = map_rect(&db.world);
    let centre = here - bounds.min + Vec2::splat(PAD);
    let rect = Some(Rect::from_center_size(centre, Vec2::splat(SIDE)));
    if terrain.0.rect != rect {
        terrain.0.rect = rect;
    }
    let rotation = Rot2::radians(orbit.yaw);
    if terrain.1.rotation != rotation {
        terrain.1.rotation = rotation;
    }
    let uv = (here - bounds.min) / bounds.size();
    let at = chart_node(uv);
    if locator.left != at.left || locator.top != at.top {
        locator.left = at.left;
        locator.top = at.top;
    }
    let key = crate::navigation::chunk(here);
    let hovered = controls.iter().find_map(|(control, cursor)| match control {
        MapControl::City(id) if cursor.cursor_over() => Some(id),
        _ => None,
    });
    let nearest = tracking.point.and_then(|point| {
        db.world.districts.iter().filter(|d| d.city).min_by(|a, b| {
            Vec2::from_array(a.entry)
                .distance_squared(point)
                .total_cmp(&Vec2::from_array(b.entry).distance_squared(point))
        })
    });
    for (control, mut color) in &mut labels {
        if let MapControl::City(id) = control {
            let fill = if hovered == Some(id) {
                Color::srgb(0.48, 0.17, 0.06)
            } else if nearest.is_some_and(|city| &city.id == id) {
                Color::srgb(0.035, 0.38, 0.32)
            } else {
                INK
            };
            color.set_if_neq(BackgroundColor(fill));
        }
    }
    let pin_hovered = controls
        .iter()
        .any(|(control, c)| matches!(control, MapControl::Objective) && c.cursor_over());
    let caption = if pin_hovered {
        format!("Teleport to {}   |   Right-click to walk", tracking.name)
    } else {
        match (
            hovered.and_then(|id| db.world.districts.iter().find(|d| &d.id == id)),
            nearest,
        ) {
            (Some(city), _) => format!("Teleport to {}   |   Right-click to walk", city.name),
            (None, Some(city)) => format!(
                "{}  /  {}   |   Near {}   |   Right-click to walk",
                if matches!(tracking.source, Some(journal::Source::Quest(_))) {
                    "Quest"
                } else {
                    "Training"
                },
                tracking.name,
                city.name
            ),
            (None, None) => format!(
                "Click to teleport  /  Right-click to walk   |   {}, {}   |   {} loaded",
                key.x,
                key.y,
                cache.count()
            ),
        }
    };
    if status.0 != caption {
        status.0 = caption;
    }
    let forward = Vec2::new(-orbit.yaw.sin(), -orbit.yaw.cos());
    // Sample the next local stretch of even the longest intercity routes.
    let stride = 3;
    let chart_stride = route.points.len().div_ceil(DOTS).max(8);
    for (mark, mut node) in &mut marks {
        let point = match mark {
            Mark::PinButtons => {
                let display = if tracking.point.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                if node.display != display {
                    node.display = display;
                }
                continue;
            }
            Mark::LongTrail(_) | Mark::ChartPin => {
                let sample = match mark {
                    Mark::LongTrail(i) => target
                        .point()
                        .and_then(|_| route.points.get(i * chart_stride))
                        .copied(),
                    _ => tracking.point,
                };
                if let Some(p) = sample {
                    let at = chart_node((p - bounds.min) / bounds.size());
                    if node.display != Display::Flex || node.left != at.left || node.top != at.top {
                        node.display = Display::Flex;
                        node.left = at.left;
                        node.top = at.top;
                    }
                } else if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            }
            Mark::Pin => tracking.point.map(|point| {
                // Keep distant objectives on the rim along the rotated bearing.
                let delta = point - here;
                let ratio = (rotation * delta * SCALE).abs() / (SIZE * 0.5 - Vec2::splat(11.));
                here + delta / ratio.max_element().max(1.)
            }),
            Mark::Compass => Some(here - Vec2::Y * 36.),
            Mark::Heading => Some(here + forward * 5.5),
            Mark::Destination => target.point().map(|p| p.xz()),
            Mark::Trail(i) => target
                .point()
                .and_then(|_| route.points.iter().rev().nth(i * stride).copied()),
        };
        if let Some(p) = point {
            place(&mut node, p, here, orbit.yaw);
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
}
