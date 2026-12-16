pub(super) mod preview;
pub(crate) mod search;
use super::*;
use crate::{
    game::{MoveTarget, OrbitCamera},
    navigation::Route,
};

#[derive(Component)]
pub(super) struct Needle;

#[derive(Component)]
pub(crate) enum Mark {
    Heading,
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
    Destination,
    Compass,
    Checkpoint,
    Rally(Vec2),
    SocialPlayer(u64),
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

use crate::chart::local::{DIAMETER, WORLD_SPAN, on_rim, project};
const PAD: f32 = 96.;
const TEXELS_PER_UNIT: f32 = 2.;

pub(super) fn place(node: &mut Node, point: Vec2, here: Vec2, yaw: f32) {
    let pos = project(point, here, yaw);
    let display = if pos.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
    if let Some(p) = pos
        && (node.left != px(p.x) || node.top != px(p.y))
    {
        node.left = px(p.x);
        node.top = px(p.y);
    }
}

pub(crate) fn map_rect(world: &crate::content::WorldDefinition) -> Rect {
    let [l, t, r, b] = world.bounds.map(|v| v as f32);
    Rect::new(l, t, r, b)
}

#[derive(Component)]
pub(super) struct Surface {
    overview: Handle<Image>,
    detail: Handle<Image>,
}
#[derive(Component)]
pub(super) struct Overview;
#[derive(Component)]
pub(super) struct Site(usize, Option<crate::chart::search::Service>);

// Keep a press pending until release. Crossing the threshold permanently
// cancels travel, even if the map is clamped or the cursor returns to its start.
#[derive(Default)]
struct MapDrag {
    last: Option<Vec2>,
    moving: bool,
}

impl MapDrag {
    fn step(
        &mut self,
        view: &mut crate::chart::View,
        bounds: Rect,
        cursor: Option<Vec2>,
        pressed: bool,
        released: bool,
    ) -> bool {
        let Some(cursor) = cursor else {
            *self = default();
            return false;
        };
        if pressed {
            self.last = Some(cursor);
            self.moving = false;
        }
        let Some(last) = self.last else { return false };
        if self.moving || ((cursor - last) * crate::chart::PANEL).length() >= 5. {
            self.moving = true;
            if view.level > 0 {
                view.pan(bounds, last - cursor);
            }
            self.last = Some(cursor);
        }
        let click = released && !self.moving;
        if released {
            *self = default();
        }
        click
    }
}

#[derive(Resource, Default)]
pub(crate) struct ChartState {
    pub view: crate::chart::View,
    pub site: Option<(usize, Vec2)>,
    pub entrance: Option<Vec2>,
    cursor: Option<Vec2>,
    drag: MapDrag,
    pub click: bool,
    scroll: f32,
    availability: Option<String>,
}

impl ChartState {
    pub fn over_surface(&self) -> bool {
        self.cursor.is_some()
    }
}

pub(super) fn navigate(
    mut state: ResMut<ChartState>,
    (feedback, scale): (Res<crate::cursor::Feedback>, Res<UiScale>),
    mut search: ResMut<search::Search>,
    atlas: Single<&Node, With<Atlas>>,
    mut surface: Single<(&RelativeCursorPosition, &mut ImageNode, &Surface), Without<Site>>,
    mut overview: Single<&mut Node, (With<Overview>, Without<Atlas>)>,
    mut sites: Query<
        (
            &Site,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut ImageNode,
        ),
        (Without<Overview>, Without<Atlas>),
    >,
    mut wheels: MessageReader<bevy::input::mouse::MouseWheel>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    player: Single<&Transform, With<Player>>,
    db: Res<ContentDatabase>,
    network: Res<NetworkClient>,
    session: Res<GameSession>,
) {
    let bounds = map_rect(&db.world);
    let old = state.view.level;
    state.click = false;
    if atlas.display == Display::None || search.open || search.consumed || search.pending {
        state.drag = default();
        state.cursor = None;
    }
    if atlas.display == Display::None {
        wheels.clear();
        if old == 0 {
            return;
        }
        *state = default();
    } else {
        if search.open {
            wheels.clear();
            return;
        }
        if search.pending {
            search.pending = false;
            if let Some((place, p)) = search.target(&db, &network) {
                state
                    .view
                    .focus(bounds, p, if place.object.is_some() { 4 } else { 3 });
            }
            state.scroll = 0.;
            wheels.clear();
        }
        // Follow a city jump without resetting zoom on each movement sample.
        if let Some(search::Focus::Meeting {
            live: Some(_),
            place,
            ..
        }) = &search.focus
            && !state.view.rect(bounds).contains(place.point)
        {
            let level = state.view.level;
            state.view.focus(bounds, place.point, level);
        }
        state.cursor = surface.0.normalized.filter(|_| surface.0.cursor_over());
        let cursor = state.cursor;
        let mut delta = keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) as i8
            - keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]) as i8;
        for wheel in wheels.read() {
            if cursor.is_some() {
                use bevy::input::mouse::MouseScrollUnit;
                let amount = match wheel.unit {
                    MouseScrollUnit::Line => wheel.y,
                    MouseScrollUnit::Pixel => wheel.y / 72.,
                };
                if amount * state.scroll < 0. {
                    state.scroll = 0.;
                }
                state.scroll += amount;
            }
        }
        let wheel = state.scroll.abs() >= 1.;
        if wheel {
            delta = state.scroll.signum() as i8;
            state.scroll = 0.;
        }
        let home = keys.just_pressed(KeyCode::Home);
        if home {
            search.focus = None;
            state.view = default();
        } else if delta != 0 {
            state.view.zoom(
                bounds,
                delta,
                if wheel { cursor } else { None },
                player.translation.xz(),
            );
        }
        let axis = |plus, minus| f32::from(keys.pressed(plus)) - f32::from(keys.pressed(minus));
        let dir = Vec2::new(
            axis(KeyCode::ArrowRight, KeyCode::ArrowLeft),
            axis(KeyCode::ArrowDown, KeyCode::ArrowUp),
        );
        if home
            || delta != 0
            || dir != Vec2::ZERO
            || search.consumed
            || buttons.just_pressed(MouseButton::Right)
        {
            state.drag = default();
        } else {
            let state = &mut *state;
            let pressed = buttons.just_pressed(MouseButton::Left);
            // Even a short pan can begin and end between two rendered frames.
            let (cursor, pressed) =
                if let (Some(start), Some(delta)) = (cursor, feedback.same_frame_drag()) {
                    state
                        .drag
                        .step(&mut state.view, bounds, cursor, true, false);
                    (Some(start + delta / scale.0 / crate::chart::PANEL), false)
                } else {
                    (cursor, pressed)
                };
            state.click = state.drag.step(
                &mut state.view,
                bounds,
                cursor,
                pressed,
                buttons.just_released(MouseButton::Left),
            );
        }
        if dir != Vec2::ZERO && state.view.level > 0 {
            state
                .view
                .pan(bounds, dir.normalize() * 0.85 * time.delta_secs());
        }
    }

    let view = state.view;
    let area = view.rect(bounds);
    if (old == 0) != (view.level == 0) {
        overview.display = if view.level == 0 {
            Display::Flex
        } else {
            Display::None
        };
        surface.1.image = if view.level == 0 {
            surface.2.overview.clone()
        } else {
            surface.2.detail.clone()
        };
    }
    let rect = (view.level > 0).then(|| {
        // The detailed layer has two texels per world unit and no minimap padding.
        Rect::from_center_size(
            (area.center() - bounds.min) * TEXELS_PER_UNIT,
            area.size() * TEXELS_PER_UNIT,
        )
    });
    if surface.1.rect != rect {
        surface.1.rect = rect;
    }
    if view.level == 0 {
        search.clear_key();
        search.focus = None;
    }
    state.entrance = None;
    state.site = None;
    state.availability = None;
    // Include searched entrances in the same nearest-dot test as stations.
    // A nearby NPC must not intercept a click on the centre of a search ring.
    let mut closest = f32::INFINITY;
    if let Some(cursor) = state.cursor
        && let Some((place, p)) = search.target(&db, &network)
        && area.contains(p)
    {
        let distance =
            ((p - view.point(bounds, cursor)) / area.size() * crate::chart::PANEL).length();
        if distance < 13. {
            closest = distance;
            if let Some(i) = place.object {
                state.site = Some((i, p));
            } else {
                state.entrance = Some(p);
            }
        }
    }
    if view.level < 2 && old < 2 {
        return;
    }
    for (site, mut node, _, _, mut image) in &mut sites {
        let obj = &db.world.objects[site.0];
        let p = network
            .npcs
            .get(&obj.id)
            .copied()
            .map(Vec2::from_array)
            .unwrap_or_else(|| Vec3::from_array(obj.position).xz());
        if view.level < 2 || !area.contains(p) || !search.includes(site.0) {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        }
        let symbol = search.symbol(site.1, view.level);
        let size: f32 = if symbol.is_some() { 24. } else { 10. };
        if node.width != px(size) {
            node.width = px(size);
            node.height = px(size);
        }
        let icon = symbol
            .cloned()
            .unwrap_or_else(|| ImageNode::default().image);
        if image.image != icon {
            image.image = icon;
        }
        let uv = (p - area.min) / area.size();
        let at = chart_node(uv);
        if node.display != Display::Flex || node.left != at.left || node.top != at.top {
            node.display = Display::Flex;
            node.left = at.left;
            node.top = at.top;
        }
        if let Some(cursor) = state.cursor {
            let distance = ((uv - Vec2::splat(0.5) - cursor) * crate::chart::PANEL).length();
            if distance < closest && distance <= (size * 0.5 + 2.).max(8.) {
                closest = distance;
                state.entrance = None;
                state.site = Some((site.0, p));
            }
        }
    }
    for (site, node, mut color, mut border, _) in &mut sites {
        if node.display != Display::None {
            let obj = &db.world.objects[site.0];
            let busy = obj
                .interaction
                .as_deref()
                .and_then(|id| session.busy(&db, &obj.id, id));
            let tint = if state.site.is_some_and(|(i, _)| i == site.0) {
                state.availability = busy.map(|job| job.availability());
                Color::WHITE
            } else if busy.is_some() {
                Color::srgb(0.56, 0.56, 0.57)
            } else if site.1 == Some(crate::chart::search::Service::Bank) {
                Color::srgb(0.12, 0.99, 0.85)
            } else if obj.patrol.is_some() {
                Color::srgb(1., 0.55, 0.22)
            } else {
                GOLD
            };
            let detailed = node.width == px(24.);
            border.set_if_neq(BorderColor::all(if detailed { tint } else { INK }));
            color.set_if_neq(BackgroundColor(if detailed {
                Color::srgb(0.13, 0.085, 0.055)
            } else {
                tint
            }));
        }
    }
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
    let symbols = search::setup(commands, db, assets);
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
                height: px(724),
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
                    lettering(assets, "River Kingdoms", 20., GOLD, true),
                    (
                        search::Part::Open,
                        RelativeCursorPosition::default(),
                        lettering(assets, "Search [/]", 18., GOLD, true)
                    ),
                    (
                        search::Part::Saved,
                        RelativeCursorPosition::default(),
                        lettering(assets, "Saved [B]", 18., GOLD, true)
                    ),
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
                Surface {
                    overview: assets.load("ui/routes.png"),
                    detail: assets
                        .load_builder()
                        .with_settings(|settings: &mut bevy::image::ImageLoaderSettings| {
                            settings.sampler = bevy::image::ImageSampler::linear();
                            settings.sampler.get_or_init_descriptor().mag_filter =
                                bevy::image::ImageFilterMode::Nearest;
                        })
                        .load("ui/terrain.png"),
                },
                MapControl::Chart,
                RelativeCursorPosition::default(),
                ImageNode::new(assets.load("ui/routes.png"))
                    .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                Node {
                    width: px(crate::chart::PANEL.x),
                    height: px(crate::chart::PANEL.y),
                    overflow: Overflow::clip(),
                    flex_shrink: 0.,
                    ..default()
                },
            ))
            .with_children(|chart| {
                preview::setup(chart, assets);
                chart.spawn((
                    search::SearchRing,
                    Node {
                        width: px(34),
                        height: px(34),
                        display: Display::None,
                        border: UiRect::all(px(3)),
                        border_radius: BorderRadius::all(percent(50)),
                        ..chart_node(Vec2::ZERO)
                    },
                    UiTransform::from_translation(Val2::percent(-50., -50.)),
                    BorderColor::all(Color::srgb(1., 0.35, 0.86)),
                    ZIndex(5),
                ));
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
                for (i, obj) in db.world.objects.iter().enumerate() {
                    if obj.interaction.is_none() {
                        continue;
                    }
                    chart.spawn((
                        Site(i, symbols[i]),
                        ImageNode::default().with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                        Node {
                            display: Display::None,
                            width: px(10),
                            height: px(10),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(percent(50)),
                            ..chart_node(Vec2::ZERO)
                        },
                        UiTransform::from_translation(Val2::percent(-50., -50.)),
                        BorderColor::all(INK),
                        BackgroundColor(GOLD),
                        ZIndex(2),
                    ));
                }
                chart
                    .spawn((
                        Overview,
                        Node {
                            width: percent(100),
                            height: percent(100),
                            ..chart_node(Vec2::ZERO)
                        },
                    ))
                    .with_children(|chart| {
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
                    });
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
            search::legend(root, assets);
            search::panel(root, assets);
            root.spawn((MapStatus, lettering(assets, "", 16., CREAM, true)));
        });
    commands.entity(map).with_child((
        Terrain,
        ImageNode::new(assets.load("ui/region.png"))
            .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
        Node {
            position_type: PositionType::Absolute,
            width: px(DIAMETER),
            height: px(DIAMETER),
            border_radius: BorderRadius::all(percent(50)),
            ..default()
        },
    ));

    setup_rally(commands, map);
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
            MapControl::Destination,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                width: px(16),
                height: px(16),
                display: Display::None,
                ..default()
            },
            // Keep the pole's foot on the route endpoint.
            UiTransform::from_translation(Val2::percent(-12.5, -100.)),
            ZIndex(4),
            children![
                (
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(1),
                        bottom: px(0),
                        width: px(2),
                        height: px(14),
                        ..default()
                    },
                    BackgroundColor(CREAM)
                ),
                (
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(3),
                        top: px(2),
                        width: px(12),
                        height: px(8),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.94, 0.16, 0.07)),
                    BorderColor::all(INK)
                )
            ],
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
    state: Res<ChartState>,
    search: Res<search::Search>,
    tracking: Res<journal::Tracking>,
    route: Res<Route>,
    target: Res<MoveTarget>,
    orbit: Res<OrbitCamera>,
    player: Single<&Transform, With<Player>>,
    mut marks: Query<(&Mark, &mut Node), Without<Locator>>,
    mut terrain: Single<(&mut ImageNode, &mut UiTransform), With<Terrain>>,
    mut needle: Single<&mut UiTransform, (With<Needle>, Without<Terrain>)>,
    mut locator: Single<&mut Node, With<Locator>>,
    mut status: Single<&mut Text, With<MapStatus>>,
    controls: Query<(&MapControl, &RelativeCursorPosition)>,
    mut labels: Query<(&MapControl, &mut BackgroundColor), With<CityLabel>>,
    db: Res<ContentDatabase>,
    (cache, network, session): (
        Res<crate::world::ChunkCache>,
        Res<NetworkClient>,
        Res<GameSession>,
    ),
) {
    let here = player.translation.xz();
    let bounds = map_rect(&db.world);
    let centre = here - bounds.min + Vec2::splat(PAD);
    let rect = Some(Rect::from_center_size(
        centre * TEXELS_PER_UNIT,
        Vec2::splat(WORLD_SPAN * TEXELS_PER_UNIT),
    ));
    if terrain.0.rect != rect {
        terrain.0.rect = rect;
    }
    let rotation = Rot2::radians(orbit.yaw);
    if terrain.1.rotation != rotation {
        terrain.1.rotation = rotation;
        needle.rotation = rotation;
    }
    let area = state.view.rect(bounds);
    let uv = (here - area.min) / area.size();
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
    let recipe_step = tracking
        .station
        .filter(|_| {
            tracking.source.is_some_and(|s| {
                matches!(s, journal::Source::Recipe(..)) || s.supply(&db, &session).is_some()
            })
        })
        .map(|stop| {
            if let Some(i) = tracking.withdrawal {
                return format!("Withdraw {}", db.game.items[i].name);
            }
            let step = &db.game.interactions[stop.action];
            if let Some((skill, needed)) = &step.requirement
                && level_progress(
                    session
                        .state
                        .skill_xp
                        .get(skill)
                        .copied()
                        .unwrap_or_default(),
                )
                .0 < *needed
            {
                let name = db
                    .game
                    .skills
                    .iter()
                    .find(|s| s.id == *skill)
                    .map_or(skill.as_str(), |s| s.name.as_str());
                format!("Need {name} {needed}")
            } else {
                step.prompt.clone()
            }
        });
    let caption = if state.drag.moving {
        if state.view.level == 0 {
            "Scroll to zoom in before dragging the terrain.".into()
        } else {
            "Release to finish panning   /   Home resets the map".into()
        }
    } else if search.open {
        "Choose a result to centre the map without travelling.".into()
    } else if let (Some((i, _)), Some(status)) = (state.site, &state.availability) {
        format!(
            "{}  /  {status}   |   Click to teleport",
            db.world.objects[i].name
        )
    } else if pin_hovered {
        if let Some(step) = recipe_step.as_deref() {
            format!(
                "{}  /  {step}  |  Click to teleport or right-click to walk",
                tracking.name
            )
        } else {
            format!("Teleport to {}   |   Right-click to walk", tracking.name)
        }
    } else if let Some((i, _)) = state.site {
        if let Some(quote) = search
            .focused()
            .filter(|p| p.object == Some(i))
            .and_then(|p| p.price.as_ref())
        {
            let verb = if quote.buy { "Buy" } else { "Sell" };
            format!(
                "{verb} {} / {} baht  |  Click teleport / Right-click walk",
                quote.name, quote.unit
            )
        } else {
            format!(
                "{}  |  Click to teleport / Right-click to walk",
                db.world.objects[i].name
            )
        }
    } else if state.entrance.is_some()
        && let Some(place) = search.focused()
    {
        format!("{}  |  Click to teleport / Right-click to walk", place.name)
    } else if let Some(place) = search.focused()
        && let Some(quote) = &place.price
        && search
            .target(&db, &network)
            .is_some_and(|(_, p)| area.contains(p))
    {
        use crate::chart::search::TradeMode;
        let how = match quote.mode {
            TradeMode::Bulk => "Open shop",
            TradeMode::RightClick => "Right-click NPC",
            TradeMode::Dialogue => "Talk",
        };
        format!("{}  /  {} baht each  /  {how}", place.name, quote.unit)
    } else if let Some(search::Focus::Meeting { place, .. }) = &search.focus {
        format!(
            "{}   /   Shared location   |   Click ring to teleport or right-click to walk",
            place.name
        )
    } else if let Some(caption) = search.caption(&db, &network) {
        caption
    } else if state.view.level > 0 {
        let p = state.view.point(bounds, state.cursor.unwrap_or_default());
        let district = db
            .world
            .districts
            .iter()
            .find(|d| {
                let [l, t, r, b] = d.bounds;
                Rect::new(l, t, r, b).contains(p)
            })
            .map_or("Country Roads", |d| d.name.as_str());
        format!(
            "{district} ({:.0}, {:.0})  |  Drag or arrows pan / Home resets  |  Zoom {}",
            p.x, p.y, state.view.level
        )
    } else {
        match (
            hovered.and_then(|id| db.world.districts.iter().find(|d| &d.id == id)),
            nearest,
        ) {
            (Some(city), _) => format!(
                "Teleport to {}   |   Right-click to walk   /   Scroll to zoom",
                city.name
            ),
            (None, Some(city)) => format!(
                "{}  /  {}   |   Near {}   |   Right-click to walk",
                if let Some(step) = recipe_step.as_deref() {
                    step
                } else if matches!(tracking.source, Some(journal::Source::Quest(_))) {
                    "Quest"
                } else {
                    "Training"
                },
                tracking.name,
                city.name
            ),
            (None, None) => format!(
                "Click teleport / Right-click walk / Scroll zoom   {},{}   {} loaded",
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
    let local = route.trail::<DOTS>(here, false);
    let chart = route.trail::<DOTS>(here, true);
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
                    Mark::LongTrail(i) => target.point().and(chart[*i]),
                    _ => tracking.point,
                };
                if let Some(p) = sample.filter(|p| area.contains(*p)) {
                    let at = chart_node((p - area.min) / area.size());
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
            Mark::Pin => tracking.point.map(|point| on_rim(point, here, 11.)),
            Mark::Heading => Some(here + forward * 5.5),
            Mark::Destination => target
                .point()
                .and_then(|_| route.points.first())
                .map(|&p| on_rim(p, here, 20.)),
            Mark::Trail(i) => target.point().and(local[*i]),
        };
        if let Some(p) = point {
            place(&mut node, p, here, orbit.yaw);
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
}

#[derive(Component)]
pub(super) struct RallyRing;
#[derive(Component)]
pub(super) struct RallyFlag;
#[derive(Component)]
pub(super) struct RallyName;

const LOTUS: Color = Color::srgb(1., 0.53, 0.74);

fn setup_rally(commands: &mut Commands, map: Entity) {
    commands.entity(map).with_child((
        RallyRing,
        MapControl::Rally(Vec2::ZERO),
        RelativeCursorPosition::default(),
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(20)),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50., -50.)),
        BorderColor::all(LOTUS),
        BackgroundColor(Color::srgba(0.28, 0.04, 0.15, 0.52)),
        ZIndex(6),
    ));
    commands.spawn((
        RallyFlag,
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50., -100.)),
        children![
            (
                RallyName,
                label("", 15., LOTUS),
                Node {
                    padding: UiRect::axes(px(8), px(3)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(INK)
            ),
            (
                Node {
                    width: px(2),
                    height: px(23),
                    ..default()
                },
                BackgroundColor(LOTUS)
            ),
            (
                Node {
                    width: px(10),
                    height: px(10),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(45.)),
                BackgroundColor(LOTUS),
                BorderColor::all(INK)
            )
        ],
    ));
}

// Keep the flag transparent to world clicks. Only the minimap ring initiates travel.
pub(super) fn show_rally(
    network: Res<NetworkClient>,
    db: Res<ContentDatabase>,
    scale: Res<UiScale>,
    orbit: Res<OrbitCamera>,
    here: Single<&Transform, With<Player>>,
    camera: Single<(&Camera, &GlobalTransform), With<crate::game::FollowCamera>>,
    ring: Single<(&mut Node, &mut MapControl), With<RallyRing>>,
    mut flag: Single<&mut Node, (With<RallyFlag>, Without<RallyRing>)>,
    mut name: Single<&mut Text, With<RallyName>>,
) {
    let (mut dot, mut target) = ring.into_inner();
    let Some(mark) = &network.rally else {
        if dot.display != Display::None {
            dot.display = Display::None;
        }
        if flag.display != Display::None {
            flag.display = Display::None;
        }
        return;
    };
    let p = mark.point;
    *target = MapControl::Rally(p);
    let centre = here.translation.xz();
    place(&mut dot, on_rim(p, centre, 12.), centre, orbit.yaw);
    let pulse = px(19. + 3. * (mark.sent.elapsed().as_secs_f32() * 6.).sin());
    dot.width = pulse;
    dot.height = pulse;
    let point = Vec3::new(p.x, db.world.height(p) + 0.12, p.y);
    if !db.world.terrain_blocks(camera.1.translation(), point)
        && let Ok(at) = camera.0.world_to_viewport(camera.1, point)
    {
        flag.display = Display::Flex;
        flag.left = px(at.x / scale.0);
        flag.top = px(at.y / scale.0);
        if name.0 != mark.caption {
            name.0.clone_from(&mark.caption);
        }
    } else {
        flag.display = Display::None;
    }
}

#[cfg(test)]
mod drag_tests {
    use super::*;
    use crate::chart::View;

    #[test]
    fn terrain_follows_pointer_and_backtracking_does_not_teleport() {
        let bounds = Rect::new(-600., -600., 600., 600.);
        for level in 0..=5 {
            let mut view = View::default();
            if level > 0 {
                view.focus(bounds, Vec2::ZERO, level);
            }
            let mut drag = MapDrag::default();
            let start = Vec2::new(-0.2, 0.1);
            let end = Vec2::new(0.2, -0.15);
            let anchor = view.point(bounds, start);
            assert!(!drag.step(&mut view, bounds, Some(start), true, false));
            assert!(!drag.step(&mut view, bounds, Some(end), false, false));
            if level > 0 {
                assert!(anchor.distance(view.point(bounds, end)) < 0.001);
            }
            assert!(!drag.step(&mut view, bounds, Some(start), false, true));
            assert!(anchor.distance(view.point(bounds, start)) < 0.001);
        }
    }

    #[test]
    fn release_distinguishes_click_jitter_from_drag_and_cancel() {
        let bounds = Rect::new(-600., -600., 600., 600.);
        let mut view = View::default();
        let mut drag = MapDrag::default();
        let origin = Some(Vec2::ZERO);
        assert!(drag.step(&mut view, bounds, origin, true, true));
        for (pixels, click) in [(3., true), (6., false)] {
            drag.step(&mut view, bounds, origin, true, false);
            assert_eq!(
                drag.step(
                    &mut view,
                    bounds,
                    Some(Vec2::X * pixels / crate::chart::PANEL),
                    false,
                    true
                ),
                click
            );
        }
        drag.step(&mut view, bounds, origin, true, false);
        drag.step(&mut view, bounds, None, false, false);
        assert!(!drag.step(&mut view, bounds, origin, false, true));
    }
}
