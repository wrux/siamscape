//! Quest books follow the same live station or patrol as journal navigation.
use super::*;
use crate::{
    game::{FollowCamera, OrbitCamera},
    world::WorldInteractable,
};
use journal::Source;

#[derive(Resource, Default)]
pub(crate) enum OpenJournal {
    #[default]
    None,
    Quest(usize),
    Diary(usize),
    Collection(usize),
}

#[derive(Component)]
pub(crate) struct BookMark(pub usize);
#[derive(Component)]
pub(crate) struct Dot(usize);

pub(super) fn setup(
    commands: &mut Commands,
    map: Entity,
    assets: &AssetServer,
    db: &ContentDatabase,
) {
    let book = assets.load("ui/quests.png");
    for i in 0..db.game.quests.len() {
        commands.spawn((
            BookMark(i),
            RelativeCursorPosition::default(),
            Visibility::Hidden,
            GlobalZIndex(-6),
            UiTransform::from_translation(Val2::percent(-50., -100.)),
            Node {
                position_type: PositionType::Absolute,
                width: px(30),
                height: px(30),
                border_radius: BorderRadius::all(percent(50)),
                border: UiRect::all(px(2)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.07, 0.055)),
            BorderColor::all(GOLD),
            children![(
                ImageNode::new(book.clone()),
                Node {
                    width: px(21),
                    height: px(21),
                    ..default()
                }
            )],
        ));
        commands.entity(map).with_child((
            Dot(i),
            ZIndex(1),
            UiTransform::from_translation(Val2::percent(-50., -50.)),
            Node {
                position_type: PositionType::Absolute,
                width: px(8),
                height: px(8),
                display: Display::None,
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(percent(50)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.12, 0.32)),
            BorderColor::all(GOLD),
        ));
    }
}

pub(crate) fn update(
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    tracking: Res<Tracking>,
    scale: Res<UiScale>,
    orbit: Res<OrbitCamera>,
    camera: Single<(&Camera, &GlobalTransform), With<FollowCamera>>,
    player: Single<&GlobalTransform, With<Player>>,
    objects: Query<(&WorldInteractable, &GlobalTransform, Option<&Visibility>), Without<BookMark>>,
    mut books: Query<(
        &BookMark,
        &mut Node,
        &mut Visibility,
        &mut BorderColor,
        &RelativeCursorPosition,
    )>,
    mut dots: Query<(&Dot, &mut Node, &mut BorderColor), Without<BookMark>>,
    mut sites: Local<Vec<Option<(Vec3, f32, Color)>>>,
) {
    let here = player.translation().xz();
    let (camera, transform) = camera.into_inner();
    let viewport = camera.logical_viewport_size().unwrap_or_default() / scale.0;
    sites.clear();
    for (i, quest) in db.game.quests.iter().enumerate() {
        let tracked = tracking.source == Some(Source::Quest(i));
        let status = session.state.quests.get(&quest.id).map(String::as_str);
        let target = if tracked {
            tracking
                .station
                .map(|s| db.world.objects[s.chosen].id.as_str())
        } else {
            quest.destination(
                status,
                session
                    .state
                    .quest_steps
                    .get(&quest.id)
                    .copied()
                    .unwrap_or_default(),
                &session.state.inventory,
            )
        };
        let site = target
            .and_then(|id| objects.iter().find(|(obj, _, _)| obj.object_id == id))
            .filter(|(obj, pose, visible)| {
                obj.pick_size.y > 0.
                    && *visible != Some(&Visibility::Hidden)
                    && pose.translation().xz().distance_squared(here) < 46. * 46.
            })
            .map(|(obj, pose, _)| {
                let tint = if tracked || status == Some("started") {
                    Color::srgb(0.32, 0.95, 0.86)
                } else if status == Some("completed") {
                    Color::srgb(0.69, 0.72, 1.)
                } else {
                    GOLD
                };
                (pose.translation(), obj.pick_size.y, tint)
            });
        sites.push(site);
    }
    for (dot, mut node, mut edge) in &mut dots {
        if let Some((pos, _, colour)) =
            sites[dot.0].filter(|(p, _, _)| p.xz().distance_squared(here) > 3.5 * 3.5)
        {
            wayfinding::place(&mut node, pos.xz(), here, orbit.yaw);
            edge.set_if_neq(BorderColor::all(colour));
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
    for (mark, mut node, mut visible, mut edge, cursor) in &mut books {
        let placement = sites[mark.0].and_then(|(pos, height, colour)| {
            if pos.xz().distance_squared(here) > 18. * 18. {
                return None;
            }
            let top = pos + Vec3::Y * (height + 0.15);
            if db.world.terrain_blocks(transform.translation(), top) {
                return None;
            }
            let mut at = (camera.world_to_viewport(transform, top).ok()? / scale.0).round();
            if at.x < 16. || at.x > viewport.x - 16. || at.y < 32. || at.y > viewport.y {
                return None;
            }
            // Stable content order keeps each objective independently clickable.
            let mut slot = 0;
            let mut count = 0;
            for (index, site) in sites.iter().enumerate() {
                if site.is_some_and(|(other, _, _)| other == pos) {
                    count += 1;
                    slot += usize::from(index < mark.0);
                }
            }
            at.x = journal::book_x(at.x, viewport.x, slot, count);
            Some((at, colour))
        });
        if let Some((at, colour)) = placement {
            if node.left != px(at.x) {
                node.left = px(at.x);
            }
            if node.top != px(at.y) {
                node.top = px(at.y);
            }
            edge.set_if_neq(BorderColor::all(if cursor.cursor_over() {
                Color::WHITE
            } else {
                colour
            }));
            visible.set_if_neq(Visibility::Inherited);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
}
