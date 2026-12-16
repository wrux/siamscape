//! World-space combat feedback, projected into the HUD below interactive panels.
use super::*;
use crate::{
    game::{FollowCamera, Player},
    network::RemotePlayer,
    protocol::{Fighter, HIT_SECONDS},
    world::WorldInteractable,
};
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    ui::FocusPolicy,
};
use std::collections::HashMap;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, artwork)
        .add_systems(PostUpdate, project.after(TransformSystems::Propagate));
}

#[derive(Resource)]
struct Badges {
    damage: Handle<Image>,
    block: Handle<Image>,
}

fn artwork(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Eight enamel points, brass rim, dark edge. Build once at twice display size.
    let mut badge = |base: [f32; 3]| {
        let size = 80;
        let mut pixels = Vec::with_capacity(size * size * 4);
        for y in 0..size {
            for x in 0..size {
                let pos = Vec2::new(x as f32 - 39.5, y as f32 - 39.5);
                let radius = pos.length();
                let rim = 29. + 10. * (0.5 + 0.5 * (8. * pos.to_angle()).cos()).powi(3);
                let color = if radius > rim {
                    [0, 0, 0, 0]
                } else if radius > rim - 2. {
                    [32, 15, 13, 255]
                } else if radius > rim - 4. {
                    [249, 187, 94, 255]
                } else if radius > rim - 7. {
                    [93, 49, 27, 255]
                } else {
                    let light = (1. - pos.y / 80. - radius / 115.).clamp(0.48, 1.25);
                    let [r, g, b] = base.map(|v| (v * light) as u8);
                    [r, g, b, 255]
                };
                pixels.extend(color);
            }
        }
        images.add(Image::new(
            Extent3d {
                width: size as u32,
                height: size as u32,
                ..default()
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ))
    };
    commands.insert_resource(Badges {
        damage: badge([219., 51., 31.]),
        block: badge([42., 126., 191.]),
    });
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Mark {
    Bar(Fighter),
    Number(Fighter, u16),
}
struct Parts {
    root: Entity,
    fill: Option<Entity>,
}

fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    badges: &Badges,
    mark: &Mark,
    at: Vec2,
    fraction: f32,
) -> Parts {
    let mut node = Node {
        position_type: PositionType::Absolute,
        left: px(at.x),
        top: px(at.y),
        ..default()
    };
    let mut fill = None;
    let root = match mark {
        Mark::Bar(_) => {
            node.width = px(48);
            node.height = px(7);
            node.border = UiRect::all(px(1));
            let strip = commands
                .spawn((
                    Node {
                        width: percent(fraction * 100.),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.29, 0.92, 0.28)),
                    FocusPolicy::Pass,
                    Pickable::IGNORE,
                ))
                .id();
            fill = Some(strip);
            commands
                .spawn((
                    node,
                    GlobalZIndex(-2),
                    FocusPolicy::Pass,
                    Pickable::IGNORE,
                    BackgroundColor(Color::srgb(0.77, 0.105, 0.075)),
                    BorderColor::all(Color::srgb(0.095, 0.045, 0.03)),
                ))
                .add_child(strip)
                .id()
        }
        Mark::Number(_, amount) => {
            node.width = px(40);
            node.height = px(40);
            node.align_items = AlignItems::Center;
            node.justify_content = JustifyContent::Center;
            commands
                .spawn((
                    node,
                    GlobalZIndex(-1),
                    FocusPolicy::Pass,
                    Pickable::IGNORE,
                    ImageNode::new(if *amount == 0 {
                        badges.block.clone()
                    } else {
                        badges.damage.clone()
                    }),
                    children![(
                        crate::ui::lettering(
                            assets,
                            &amount.to_string(),
                            if *amount < 100 { 20. } else { 14. },
                            Color::WHITE,
                            true
                        ),
                        bevy::ui::widget::TextShadow {
                            offset: Vec2::new(1., 1.5),
                            color: Color::BLACK
                        },
                        FocusPolicy::Pass,
                        Pickable::IGNORE
                    )],
                ))
                .id()
        }
    };
    Parts { root, fill }
}

fn project(
    mut commands: Commands,
    session: Res<GameSession>,
    content: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    badges: Res<Badges>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<FollowCamera>>,
    players: Query<
        (&GlobalTransform, Option<&RemotePlayer>),
        Or<(With<Player>, With<RemotePlayer>)>,
    >,
    residents: Query<(&GlobalTransform, &WorldInteractable)>,
    mut nodes: Query<&mut Node>,
    mut visible: Local<HashMap<Mark, Parts>>,
) {
    if visible.is_empty()
        && session.hits.is_empty()
        && !session.work.iter().any(|w| w.bout.is_some())
    {
        return;
    }
    let (camera, view) = camera.into_inner();
    let mut next = HashMap::with_capacity(visible.len());
    let mut draw = |mark: Mark, height: f32, offset: Vec2, fraction: f32| {
        let target = match &mark {
            Mark::Bar(t) | Mark::Number(t, _) => t,
        };
        let position = match target {
            Fighter::Player(id) => players
                .iter()
                .find(|(_, r)| r.map_or(session.actor, |a| a.id) == *id)
                .map(|(t, _)| t.translation()),
            Fighter::Trainer(id) => residents
                .iter()
                .find(|(_, npc)| npc.object_id == *id)
                .map(|(t, _)| t.translation()),
        };
        let Some(pos) = position else {
            return;
        };
        if pos.distance_squared(view.translation()) > 42. * 42. {
            return;
        }
        let top = pos + Vec3::Y * height;
        if content.world.terrain_blocks(view.translation(), top) {
            return;
        }
        let Ok(screen) = camera.world_to_viewport(view, top) else {
            return;
        };
        let at = (screen / scale.0 + offset).round();
        let parts = if let Some(parts) = visible.remove(&mark) {
            if let Ok(mut node) = nodes.get_mut(parts.root) {
                if node.left != px(at.x) {
                    node.left = px(at.x);
                }
                if node.top != px(at.y) {
                    node.top = px(at.y);
                }
            }
            if let Some(fill) = parts.fill
                && let Ok(mut node) = nodes.get_mut(fill)
            {
                let width = percent(fraction * 100.);
                if node.width != width {
                    node.width = width;
                }
            }
            parts
        } else {
            spawn(&mut commands, &assets, &badges, &mark, at, fraction)
        };
        next.insert(mark, parts);
    };
    for job in &session.work {
        let (Some(owner), Some(bout)) = (job.owner, &job.bout) else {
            continue;
        };
        let Some(rules) = content
            .game
            .interactions
            .iter()
            .find(|d| d.id == job.interaction_id)
            .and_then(|d| d.bout.as_ref())
        else {
            continue;
        };
        for (target, current, max) in [
            (Fighter::Player(owner), bout.health, bout.maximum),
            (
                Fighter::Trainer(job.object_id.clone()),
                bout.opponent,
                rules.health,
            ),
        ] {
            draw(
                Mark::Bar(target),
                2.38,
                Vec2::new(-24., -5.),
                current as f32 / max.max(1) as f32,
            );
        }
    }
    for hit in &session.hits {
        let age = (1. - hit.remaining / HIT_SECONDS).clamp(0., 1.);
        draw(
            Mark::Number(hit.target.clone(), hit.amount),
            1.28,
            Vec2::new(-20., -20. - 12. * age),
            0.,
        );
    }
    for (_, old) in visible.drain() {
        commands.entity(old.root).despawn();
    }
    *visible = next;
}
