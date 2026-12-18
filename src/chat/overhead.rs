use super::{Chat, Speech, layout};
use crate::{
    chart::local::PlayerRole,
    game::{FollowCamera, GameSession, Player},
    network::{NetworkClient, RemotePlayer},
    ui::label,
};
use bevy::{prelude::*, ui::FocusPolicy};
use std::cmp::Reverse;

#[derive(Component)]
pub(super) struct Nameplate(Entity);

#[derive(Component)]
pub(crate) struct SpeakerTarget(pub u64);

pub(super) fn anchor(id: u64) -> impl Bundle {
    (
        SpeakerTarget(id),
        bevy::ui::RelativeCursorPosition::default(),
        UiTransform::from_translation(Val2::percent(-50., -100.)),
        Visibility::Hidden,
        FocusPolicy::Pass,
        GlobalZIndex(-4),
    )
}

pub(crate) fn nameplate(commands: &mut Commands, actor: Entity, id: u64, name: &str) {
    commands.spawn((
        Nameplate(actor),
        label(name, 14., Color::WHITE),
        TextLayout::no_wrap(),
        BackgroundColor(Color::srgba(0.08, 0.05, 0.03, 0.8)),
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(6), px(2)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        anchor(id),
    ));
}

pub(super) struct Group {
    id: u64,
    rank: u8,
    at: Vec2,
    name: Option<Entity>,
    speech: Option<Entity>,
}

pub(super) fn position(
    mut commands: Commands,
    scale: Res<UiScale>,
    time: Res<Time<Real>>,
    session: Res<GameSession>,
    db: Res<crate::content::ContentDatabase>,
    network: Res<NetworkClient>,
    mut chat: ResMut<Chat>,
    camera: Single<(&Camera, &GlobalTransform), With<FollowCamera>>,
    local: Single<&GlobalTransform, With<Player>>,
    players: Query<(&GlobalTransform, &Name, &RemotePlayer)>,
    (feedback, menu, scenery): (
        Res<crate::cursor::Feedback>,
        Res<crate::pointer::Menu>,
        crate::world::ScenerySight,
    ),
    mut labels: Query<(
        Entity,
        &Nameplate,
        &mut Text,
        &mut TextColor,
        &mut BackgroundColor,
    )>,
    mut bubbles: Query<(Entity, &mut Speech)>,
    mut nodes: Query<
        (&ComputedNode, &mut Node, &mut Visibility),
        Or<(With<Nameplate>, With<Speech>)>,
    >,
    mut groups: Local<Vec<Group>>,
    mut occupied: Local<Vec<Rect>>,
) {
    if labels.is_empty() && bubbles.is_empty() {
        return;
    }
    let (camera, view) = camera.into_inner();
    let viewport = camera.logical_viewport_size().unwrap_or_default() / scale.0;
    let project = |pos: &GlobalTransform| {
        let top = pos.translation() + Vec3::Y * 2.6;
        if db.world.terrain_blocks(view.translation(), top) {
            return Vec2::NAN;
        }
        camera
            .world_to_viewport(view, top)
            .map(|at| (at / scale.0).round())
            .unwrap_or(Vec2::NAN)
    };
    groups.clear();
    occupied.clear();
    for (entity, mut speech) in &mut bubbles {
        speech.remaining -= time.delta_secs();
        let current = chat.bubbles.get(&speech.owner) == Some(&entity);
        if !current
            || speech.remaining <= 0.
            || (speech.owner != session.actor
                && !players
                    .iter()
                    .any(|(_, _, remote)| remote.id == speech.owner))
        {
            if current {
                chat.bubbles.remove(&speech.owner);
            }
            commands.entity(entity).despawn();
        }
    }
    if let Some(&speech) = chat.bubbles.get(&session.actor) {
        groups.push(Group {
            id: session.actor,
            rank: 5,
            at: project(&local),
            name: None,
            speech: Some(speech),
        });
    }
    for (entity, label, mut text, mut color, mut background) in &mut labels {
        let Ok((transform, name, remote)) = players.get(label.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let id = remote.id;
        let (rank, tint) = if network
            .following
            .as_ref()
            .is_some_and(|(leader, _)| *leader == id)
        {
            (4, Color::srgb(0.5, 1., 0.62))
        } else {
            match chat.player_role(id) {
                PlayerRole::Leader => (3, Color::srgb(1., 0.75, 0.18)),
                PlayerRole::Member => (2, Color::srgb(0.27, 1., 0.79)),
                PlayerRole::Friend => (1, Color::srgb(0.86, 0.7, 1.)),
                PlayerRole::Visitor => (0, Color::srgb(1., 0.89, 0.52)),
            }
        };
        let selected = menu.player().or(feedback.player) == Some(id);
        background.set_if_neq(BackgroundColor(if selected {
            Color::srgb(0.49, 0.19, 0.07)
        } else {
            Color::srgba(0.08, 0.05, 0.03, 0.8)
        }));
        color.set_if_neq(TextColor(if selected { Color::WHITE } else { tint }));
        if text.0 != name.as_str() {
            text.0 = name.to_string();
        }
        let at = if transform.translation().distance_squared(view.translation()) < 42. * 42. {
            let at = project(transform);
            if at.is_finite()
                && scenery.obscures(view.translation(), transform.translation() + Vec3::Y * 1.95)
            {
                Vec2::NAN
            } else {
                at
            }
        } else {
            Vec2::NAN
        };
        groups.push(Group {
            id,
            rank,
            at,
            name: Some(entity),
            speech: chat.bubbles.get(&id).copied(),
        });
    }
    // Use stable server ids for ties so movement does not swap lanes every frame.
    // Keep the chosen name visible through a burst of chat. Only a locked
    // menu selection may displace a speaker, so hovering cannot shuffle hits.
    let locked = menu.player();
    groups.sort_unstable_by_key(|g| {
        (
            locked != Some(g.id),
            g.speech.is_none(),
            Reverse(g.rank),
            g.id,
        )
    });
    for group in groups.iter() {
        let size = |entity: Option<Entity>| {
            entity
                .and_then(|e| nodes.get(e).ok())
                .map_or(Vec2::ZERO, |(node, _, _)| {
                    (node.size() * node.inverse_scale_factor()).ceil()
                })
        };
        let name = size(group.name);
        let speech = size(group.speech);
        let gap = if name.y > 0. && speech.y > 0. { 2. } else { 0. };
        let bounds = Vec2::new(name.x.max(speech.x), name.y + speech.y + gap);
        let bottom = layout::place(&mut occupied, viewport, group.at, bounds);
        for (entity, offset) in [(group.name, 0.), (group.speech, name.y + gap)] {
            let Some(entity) = entity else { continue };
            let Ok((measured, mut node, mut visible)) = nodes.get_mut(entity) else {
                continue;
            };
            if let Some(at) = bottom.filter(|_| measured.size().min_element() > 0.) {
                visible.set_if_neq(Visibility::Inherited);
                if node.left != px(at.x) {
                    node.left = px(at.x);
                }
                if node.top != px(at.y - offset) {
                    node.top = px(at.y - offset);
                }
            } else {
                visible.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
