//! The minimap reuses a pool of dots for interactions in streamed chunks.
//! Keep the last drawn position for picking even when a patrol just moved.
use super::*;
use crate::{
    chart::local::{DIAMETER, project},
    chat::Sign,
    game::OrbitCamera,
    world::WorldInteractable,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Marker {
    Site(Entity),
    Pile(u64),
}

#[derive(Component, Default, PartialEq)]
pub(crate) struct Dot(Option<(Marker, Vec2)>);

impl Dot {
    pub fn hit(&self, uv: Vec2) -> Option<(Marker, f32)> {
        let (marker, centre) = self.0?;
        let distance = centre.distance_squared((uv + Vec2::splat(0.5)) * DIAMETER);
        (distance <= 6. * 6.).then_some((marker, distance))
    }
}

pub(super) fn draw(
    mut commands: Commands,
    map: Single<Entity, With<WardMap>>,
    player: Single<&Transform, With<Player>>,
    orbit: Res<OrbitCamera>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    client: Res<NetworkClient>,
    sites: Query<(
        Entity,
        &Transform,
        &WorldInteractable,
        &Sign,
        Option<&Visibility>,
    )>,
    mut dots: Query<(&mut Dot, &mut Node, &mut BackgroundColor, &mut BorderColor)>,
) {
    let here = player.translation.xz();
    let mut pool = dots.iter_mut();
    let mut plot = |marker, centre: Vec2, size: f32, color| {
        let (border, stroke) = match marker {
            Marker::Site(_) => (BorderColor::all(INK), 1.),
            Marker::Pile(_) => (BorderColor::all(Color::srgb(1., 0.21, 0.15)), 2.),
        };
        let dot = Dot(Some((marker, centre)));
        if let Some((mut old, mut node, mut bg, mut edge)) = pool.next() {
            bg.set_if_neq(color);
            edge.set_if_neq(border);
            if old.set_if_neq(dot) || node.width != px(size) {
                node.border = UiRect::all(px(stroke));
                node.display = Display::Flex;
                node.left = px(centre.x);
                node.top = px(centre.y);
                node.width = px(size);
                node.height = px(size);
            }
        } else {
            commands.spawn((
                ChildOf(*map),
                dot,
                color,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(centre.x),
                    top: px(centre.y),
                    width: px(size),
                    height: px(size),
                    border: UiRect::all(px(stroke)),
                    border_radius: BorderRadius::all(percent(50)),
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50., -50.)),
                border,
            ));
        }
    };
    for (entity, pose, action, sign, visibility) in &sites {
        if visibility == Some(&Visibility::Hidden) {
            continue;
        }
        let Some(centre) = project(pose.translation.xz(), here, orbit.yaw) else {
            continue;
        };
        let (size, tint) = match sign {
            Sign::Resident => (7., GOLD),
            Sign::Service => (8., Color::srgb(0.38, 1., 0.91)),
            Sign::Station => (6., Color::srgb(0.89, 0.98, 0.67)),
        };
        let busy = session.work.iter().any(|w| w.object_id == action.object_id)
            && session
                .busy(&db, &action.object_id, &action.interaction_id)
                .is_some();
        let color = BackgroundColor(if busy {
            Color::srgb(0.6, 0.58, 0.55)
        } else {
            tint
        });
        plot(Marker::Site(entity), centre, size, color);
    }
    // The server sends only piles visible to this character. A hollow
    // marker keeps the local player and any site beneath it readable.
    for pile in &client.ground {
        if let Some(centre) = project(pile.position.into(), here, orbit.yaw) {
            plot(
                Marker::Pile(pile.id),
                centre,
                13.,
                BackgroundColor(Color::NONE),
            );
        }
    }
    for (mut slot, mut node, ..) in pool {
        if slot.0.is_some() {
            slot.0 = None;
            node.display = Display::None;
        }
    }
}

#[derive(Component)]
pub(super) struct Ring;
#[derive(Component)]
pub(super) struct Arrow;

pub(super) fn setup(commands: &mut Commands, map: Entity) {
    commands.spawn((
        ChildOf(map),
        Ring,
        Pickable::IGNORE,
        ZIndex(5),
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            width: px(15),
            height: px(15),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(percent(50)),
            ..default()
        },
        BorderColor::all(Color::WHITE),
        UiTransform::from_translation(Val2::percent(-50., -50.)),
    ));
    let chevron = |width, stroke, color| {
        (
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: px(width),
                height: px(width),
                border: UiRect {
                    bottom: px(stroke),
                    right: px(stroke),
                    ..default()
                },
                ..default()
            },
            BorderColor::all(color),
            UiTransform::from_rotation(Rot2::degrees(45.)),
        )
    };
    commands.spawn((
        Arrow,
        Pickable::IGNORE,
        GlobalZIndex(-5),
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: px(32),
            height: px(32),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50., -100.)),
        children![chevron(22., 8., INK), chevron(19., 5., GOLD)],
    ));
}

pub(super) fn highlight(
    menu: Res<crate::pointer::Menu>,
    feedback: Res<crate::cursor::Feedback>,
    rows: Query<(&crate::pointer::Choice, &RelativeCursorPosition)>,
    objects: Query<(
        Entity,
        &WorldInteractable,
        &GlobalTransform,
        Option<&Visibility>,
    )>,
    dots: Query<&Dot>,
    players: Query<
        (&wayfinding::MapControl, &Node),
        (With<PlayerDot>, Without<Ring>, Without<Arrow>),
    >,
    camera: Single<(&Camera, &GlobalTransform), With<crate::game::FollowCamera>>,
    scale: Res<UiScale>,
    db: Res<ContentDatabase>,
    time: Res<Time>,
    mut ring: Single<&mut Node, With<Ring>>,
    mut arrow: Single<&mut Node, (With<Arrow>, Without<Ring>)>,
) {
    use crate::pointer::Choice;
    if let Some(id) = menu.player().or(feedback.player) {
        let centre = players.iter().find_map(|(control, node)| {
            if matches!(control, wayfinding::MapControl::SocialPlayer(peer) if *peer == id)
                && node.display != Display::None
                && let (Val::Px(x), Val::Px(y)) = (node.left, node.top)
            {
                Some(Vec2::new(x, y))
            } else {
                None
            }
        });
        place(&mut ring, centre);
        place(&mut arrow, None);
        return;
    }
    let pile = if menu.root.is_some() {
        rows.iter()
            .find_map(|(choice, cursor)| match choice {
                Choice::Take(id) if cursor.cursor_over() => Some(*id),
                _ => None,
            })
            .or_else(|| menu.pile())
    } else {
        feedback.map_pile
    };
    if let Some(id) = pile {
        let centre = dots
            .iter()
            .filter_map(|d| d.0)
            .find_map(|(marker, pos)| (marker == Marker::Pile(id)).then_some(pos));
        place(&mut ring, centre);
        place(&mut arrow, None);
        return;
    }
    let selected = if menu.root.is_some() {
        let station = rows
            .iter()
            .find_map(|(choice, cursor)| match choice {
                Choice::Station(_, action, _) | Choice::Use(_, action) if cursor.cursor_over() => {
                    Some(action.object_id.as_str())
                }
                _ => None,
            })
            .or_else(|| menu.site());
        station.and_then(|id| objects.iter().find(|(_, a, ..)| a.object_id == id))
    } else {
        feedback
            .map_site
            .or(feedback.hovered)
            .and_then(|id| objects.get(id).ok())
    }
    .filter(|(_, _, _, v)| *v != Some(&Visibility::Hidden));
    let position = selected.and_then(|(id, ..)| {
        dots.iter()
            .filter_map(|d| d.0)
            .find_map(|(entity, position)| (Marker::Site(id) == entity).then_some(position))
    });
    place(&mut ring, position);
    let at = selected.and_then(|(_, action, pose, _)| {
        if menu.root.is_none() && feedback.map_site.is_none() {
            return None;
        }
        let (cam, view) = *camera;
        let top = pose.translation() + Vec3::Y * (action.pick_size.y + 0.12);
        if db.world.terrain_blocks(view.translation(), top) {
            return None;
        }
        let point = cam.world_to_viewport(view, top).ok()? / scale.0;
        let viewport = cam.logical_viewport_size()? / scale.0;
        let at = point - Vec2::Y * (4. + 3. * (time.elapsed_secs() * 4.).sin());
        (at.x >= 16. && at.x <= viewport.x - 16. && at.y >= 32. && at.y <= viewport.y)
            .then_some(at.round())
    });
    place(&mut arrow, at);
}

fn place(node: &mut Node, at: Option<Vec2>) {
    if let Some(p) = at {
        if node.display != Display::Flex || node.left != px(p.x) || node.top != px(p.y) {
            node.display = Display::Flex;
            node.left = px(p.x);
            node.top = px(p.y);
        }
    } else if node.display != Display::None {
        node.display = Display::None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drop_markers_follow_the_visible_snapshot_and_camera() {
        let mut app = App::new();
        app.init_resource::<OrbitCamera>()
            .init_resource::<GameSession>()
            .init_resource::<ContentDatabase>()
            .init_resource::<NetworkClient>()
            .add_systems(Update, draw);
        app.world_mut().spawn(WardMap);
        app.world_mut().spawn((Player, Transform::default()));
        app.world_mut().resource_mut::<OrbitCamera>().yaw = 0.;
        let hit = |app: &mut App, uv| {
            app.update();
            let world = app.world_mut();
            world
                .query::<&Dot>()
                .iter(world)
                .find_map(|d| d.hit(uv).map(|h| h.0))
        };
        let east = Vec2::X * 0.1;
        assert_eq!(hit(&mut app, east), None);
        app.world_mut()
            .resource_mut::<NetworkClient>()
            .ground
            .push(crate::protocol::GroundItem {
                id: 8,
                item: "rice".into(),
                quantity: 2,
                position: [10., 0.],
                public: false,
            });
        assert_eq!(hit(&mut app, east), Some(Marker::Pile(8)));
        app.world_mut().resource_mut::<OrbitCamera>().yaw = std::f32::consts::FRAC_PI_2;
        assert_eq!(hit(&mut app, east), None);
        let rotated = Vec2::Y * 0.1;
        assert_eq!(hit(&mut app, rotated), Some(Marker::Pile(8)));
        app.world_mut()
            .resource_mut::<NetworkClient>()
            .ground
            .clear();
        assert_eq!(hit(&mut app, rotated), None);
    }

    #[test]
    fn map_pool_tracks_turns_movement_depletion_and_chunk_removal() {
        let mut app = App::new();
        app.init_resource::<OrbitCamera>()
            .init_resource::<GameSession>()
            .init_resource::<NetworkClient>()
            .insert_resource(ContentDatabase {
                game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
                ..default()
            })
            .add_systems(Update, draw);
        let world = app.world_mut();
        world.spawn(WardMap);
        world.resource_mut::<OrbitCamera>().yaw = 0.;
        let player = world.spawn((Player, Transform::default())).id();
        let site = |id: &str, x: f32| {
            (
                Transform::from_xyz(x, 0., 0.),
                Sign::Station,
                WorldInteractable {
                    object_id: id.into(),
                    interaction_id: "cut_bamboo".into(),
                    name: "Bamboo".into(),
                    batch: default(),
                    pick_size: Vec3::ONE,
                    radius: 0.,
                    extra_pick_boxes: vec![],
                    stock_resource: None,
                },
            )
        };
        let a = world.spawn(site("bend_bamboo", 15.)).id();
        let b = world.spawn(site("bend_culms", 17.)).id();
        let hits = |app: &mut App, uv: Vec2| {
            app.update();
            let world = app.world_mut();
            let mut hits: Vec<_> = world
                .query::<(&Dot, &BackgroundColor)>()
                .iter(world)
                .filter_map(|(d, c)| d.hit(uv).map(|(e, dist)| (e, dist, c.0)))
                .collect();
            hits.sort_by(|a, b| a.1.total_cmp(&b.1));
            hits
        };
        let first = hits(&mut app, Vec2::new(0.15, 0.));
        assert_eq!(first.len(), 2);
        assert_eq!((first[0].0, first[1].0), (Marker::Site(a), Marker::Site(b)));
        app.world_mut().resource_mut::<OrbitCamera>().yaw = std::f32::consts::FRAC_PI_2;
        assert!(hits(&mut app, Vec2::new(0.15, 0.)).is_empty());
        app.world_mut()
            .resource_mut::<GameSession>()
            .work
            .push(crate::protocol::Work {
                object_id: "bend_bamboo".into(),
                interaction_id: "cut_bamboo".into(),
                owner: None,
                remaining: 7.,
                work_ms: None,
                gathering: None,
                bout: None,
            });
        let rotated = hits(&mut app, Vec2::new(0., 0.15));
        assert_eq!(rotated[0].0, Marker::Site(a));
        assert_ne!(rotated[0].2, first[0].2);
        assert_eq!(rotated[1].2, first[1].2);
        app.world_mut().entity_mut(a).insert(Visibility::Hidden);
        assert_eq!(hits(&mut app, Vec2::new(0., 0.15)).len(), 1);
        app.world_mut().despawn(a);
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = 10.;
        let moved = hits(&mut app, Vec2::new(0., 0.07));
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].0, Marker::Site(b));
        app.world_mut()
            .get_mut::<Transform>(b)
            .unwrap()
            .translation
            .x = 65.;
        assert!(hits(&mut app, Vec2::new(0., 0.07)).is_empty());
        let c = app.world_mut().spawn(site("new", 17.)).id();
        assert_eq!(hits(&mut app, Vec2::new(0., 0.07))[0].0, Marker::Site(c));
        let world = app.world_mut();
        assert_eq!(world.query::<&Dot>().iter(world).count(), 2);
    }
}
