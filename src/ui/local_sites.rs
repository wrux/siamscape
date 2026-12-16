//! The minimap reuses a pool of dots for interactions in streamed chunks.
//! Keep the last drawn position for picking even when a patrol just moved.
use super::*;
use crate::{
    chart::local::{DIAMETER, project},
    chat::Sign,
    game::OrbitCamera,
    world::WorldInteractable,
};

#[derive(Component, Default, PartialEq)]
pub(crate) struct Dot(Option<(Entity, Vec2)>);

impl Dot {
    pub fn hit(&self, uv: Vec2) -> Option<(Entity, f32)> {
        let (entity, centre) = self.0?;
        let distance = centre.distance_squared((uv + Vec2::splat(0.5)) * DIAMETER);
        (distance <= 6. * 6.).then_some((entity, distance))
    }
}

pub(super) fn draw(
    mut commands: Commands,
    map: Single<Entity, With<WardMap>>,
    player: Single<&Transform, With<Player>>,
    orbit: Res<OrbitCamera>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    sites: Query<(
        Entity,
        &Transform,
        &WorldInteractable,
        &Sign,
        Option<&Visibility>,
    )>,
    mut dots: Query<(&mut Dot, &mut Node, &mut BackgroundColor)>,
) {
    let here = player.translation.xz();
    let mut pool = dots.iter_mut();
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
        let dot = Dot(Some((entity, centre)));
        if let Some((mut old, mut node, mut bg)) = pool.next() {
            bg.set_if_neq(color);
            if old.set_if_neq(dot) || node.width != px(size) {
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
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(percent(50)),
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50., -50.)),
                BorderColor::all(INK),
            ));
        }
    }
    for (mut slot, mut node, _) in pool {
        if slot.0.is_some() {
            slot.0 = None;
            node.display = Display::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_pool_tracks_turns_movement_depletion_and_chunk_removal() {
        let mut app = App::new();
        app.init_resource::<OrbitCamera>()
            .init_resource::<GameSession>()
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
        assert_eq!((first[0].0, first[1].0), (a, b));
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
        assert_eq!(rotated[0].0, a);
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
        assert_eq!(moved[0].0, b);
        app.world_mut()
            .get_mut::<Transform>(b)
            .unwrap()
            .translation
            .x = 65.;
        assert!(hits(&mut app, Vec2::new(0., 0.07)).is_empty());
        let c = app.world_mut().spawn(site("new", 17.)).id();
        assert_eq!(hits(&mut app, Vec2::new(0., 0.07))[0].0, c);
        let world = app.world_mut();
        assert_eq!(world.query::<&Dot>().iter(world).count(), 2);
    }
}
