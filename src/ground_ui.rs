//! Project the same grouped piles for rendering and pointer hit testing.
use crate::{
    content::ContentDatabase, game::FollowCamera, network::NetworkClient, protocol::GroundItem,
};
use bevy::prelude::*;

pub struct Stack<'a> {
    pub center: Vec2,
    pub items: Vec<&'a GroundItem>,
}

pub fn project<'a>(
    client: &'a NetworkClient,
    db: &ContentDatabase,
    camera: &Camera,
    view: &GlobalTransform,
    scale: f32,
) -> Vec<Stack<'a>> {
    let mut stacks: Vec<Stack> = Vec::new();
    for item in client.ground.iter().rev() {
        let p = Vec2::from_array(item.position);
        let world = Vec3::new(p.x, db.world.height(p) + 0.15, p.y);
        if db.world.terrain_blocks(view.translation(), world) {
            continue;
        }
        let Ok(point) = camera.world_to_viewport(view, world) else {
            continue;
        };
        let center = point / scale;
        if let Some(stack) = stacks
            .iter_mut()
            .find(|s| (s.center - center).abs().max_element() < 32.)
        {
            stack.items.push(item);
        } else {
            stacks.push(Stack {
                center,
                items: vec![item],
            });
        }
    }
    stacks
}

#[derive(Component, PartialEq)]
pub struct Marker(u64, bool, usize);

pub fn draw(
    mut commands: Commands,
    client: Res<NetworkClient>,
    db: Res<ContentDatabase>,
    cameras: Query<(&Camera, &GlobalTransform), With<FollowCamera>>,
    scale: Res<UiScale>,
    assets: Res<AssetServer>,
    mut markers: Query<(Entity, &Marker, &mut Node)>,
) {
    if client.ground.is_empty() && markers.is_empty() {
        return;
    }
    let Ok((camera, view)) = cameras.single() else {
        return;
    };
    let mut stacks = project(&client, &db, camera, view, scale.0);
    let key = |s: &Stack| Marker(s.items[0].id, s.items[0].public, s.items.len());
    for (entity, marker, mut node) in &mut markers {
        if let Some(i) = stacks.iter().position(|s| key(s) == *marker) {
            let p = stacks.swap_remove(i).center;
            node.left = px(p.x - 16.);
            node.top = px(p.y - 16.);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for stack in stacks {
        let item = stack.items[0];
        let tint = if item.public {
            Color::srgb(0.43, 0.94, 0.73)
        } else {
            Color::srgb(1., 0.77, 0.34)
        };
        let icon = db
            .game
            .items
            .iter()
            .find(|d| d.id == item.item)
            .and_then(|d| d.icon.clone());
        commands
            .spawn((
                key(&stack),
                GlobalZIndex(-7),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(stack.center.x - 16.),
                    top: px(stack.center.y - 16.),
                    width: px(32),
                    height: px(32),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(percent(50)),
                    ..default()
                },
                BorderColor::all(tint),
                BackgroundColor(Color::srgba(0.1, 0.06, 0.03, 0.91)),
            ))
            .with_children(|parent| {
                if let Some(icon) = icon {
                    parent.spawn((
                        ImageNode::new(assets.load(icon)),
                        Pickable::IGNORE,
                        Node {
                            width: px(23),
                            height: px(23),
                            ..default()
                        },
                    ));
                } else {
                    parent.spawn((Text::new("?"), TextColor(tint), Pickable::IGNORE));
                }
                if stack.items.len() > 1 || item.quantity > 1 {
                    let badge = if stack.items.len() > 1 {
                        format!("+{}", stack.items.len() - 1)
                    } else {
                        item.quantity.to_string()
                    };
                    parent.spawn((
                        Text::new(badge),
                        TextFont {
                            font_size: FontSize::Px(12.),
                            ..default()
                        },
                        TextColor(tint),
                        Pickable::IGNORE,
                        BackgroundColor(Color::srgb(0.08, 0.05, 0.02)),
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(-5),
                            bottom: px(-5),
                            ..default()
                        },
                    ));
                }
            });
    }
}
