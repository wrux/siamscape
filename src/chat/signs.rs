//! Short, clickable names on nearby residents and services. World labels share
//! screen space with other players, but never displace speech or quest books.
use super::{SpeakerTarget, layout};
use crate::{
    content::{ContentDatabase, PrefabDefinition},
    game::{FollowCamera, GameSession, Player},
    protocol::WorldLabels,
    ui::{lettering, quest_marks::BookMark},
    world::WorldInteractable,
};
use bevy::{
    prelude::*,
    ui::{FocusPolicy, RelativeCursorPosition, widget::TextShadow},
};

const LIMIT: usize = 9;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Resident,
    Service,
    Station,
}

impl Sign {
    pub fn new(db: &ContentDatabase, prefab: &PrefabDefinition, interaction: &str) -> Self {
        if let Some(def) = db.game.interactions.iter().find(|d| d.id == interaction) {
            if def.market || def.storage || !def.shop.is_empty() {
                return Self::Service;
            }
            if def.dialogue.is_some() || prefab.character.is_some() {
                return Self::Resident;
            }
        }
        Self::Station
    }

    fn color(self) -> Color {
        match self {
            Self::Resident => Color::srgb(1., 0.85, 0.28),
            Self::Service => Color::srgb(0.38, 1., 0.91),
            Self::Station => Color::srgb(0.89, 0.98, 0.67),
        }
    }
}

#[derive(Component, Default)]
pub(crate) struct SignTarget(pub Option<Entity>);

pub(super) fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    // One fixed pool, independent of the number of streamed objects.
    for _ in 0..LIMIT {
        commands.spawn((
            SignTarget::default(),
            lettering(&assets, "", 17., Color::WHITE, true),
            TextLayout::no_wrap(),
            TextShadow {
                offset: Vec2::new(1.3, 1.6),
                color: Color::BLACK,
            },
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(px(5), px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.04, 0.025, 0.56)),
            UiTransform::from_translation(Val2::percent(-50., -100.)),
            Visibility::Hidden,
            RelativeCursorPosition::default(),
            FocusPolicy::Pass,
            GlobalZIndex(-8),
        ));
    }
}

pub(super) fn position(
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<FollowCamera>>,
    local: Single<&GlobalTransform, With<Player>>,
    feedback: Res<crate::cursor::Feedback>,
    objects: Query<
        (
            Entity,
            &WorldInteractable,
            &Sign,
            &GlobalTransform,
            Option<&Visibility>,
        ),
        Without<SignTarget>,
    >,
    reserved: Query<
        (&Node, &ComputedNode, &Visibility),
        (
            Without<SignTarget>,
            Or<(With<SpeakerTarget>, With<BookMark>)>,
        ),
    >,
    mut names: Query<(
        Entity,
        &mut SignTarget,
        &mut Text,
        &mut TextColor,
        &mut Node,
        &ComputedNode,
        &mut Visibility,
    )>,
    mut occupied: Local<Vec<Rect>>,
    mut candidates: Local<Vec<(f32, Entity, Vec2)>>,
    mut free: Local<Vec<Entity>>,
) {
    let mode = session.state.tab_hud.labels;
    let (cam, view) = camera.into_inner();
    let viewport = cam.logical_viewport_size().unwrap_or_default() / scale.0;
    candidates.clear();
    if mode != WorldLabels::Off {
        for (entity, obj, role, pose, visible) in &objects {
            if obj.pick_size.y <= 0.
                || visible == Some(&Visibility::Hidden)
                || (mode == WorldLabels::Nearby && *role == Sign::Station)
            {
                continue;
            }
            let d = pose
                .translation()
                .xz()
                .distance_squared(local.translation().xz());
            if d > 16. * 16. {
                continue;
            }
            let top = pose.translation() + Vec3::Y * (obj.pick_size.y + 0.18);
            if db.world.terrain_blocks(view.translation(), top) {
                continue;
            }
            let Ok(at) = cam.world_to_viewport(view, top) else {
                continue;
            };
            let at = (at / scale.0).round();
            if at.x < 12. || at.y < 28. || at.x > viewport.x - 12. || at.y > viewport.y {
                continue;
            }
            candidates.push((d, entity, at));
        }
        candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        candidates.truncate(if mode == WorldLabels::Nearby {
            4
        } else {
            LIMIT
        });
    }
    occupied.clear();
    for (node, size, visible) in &reserved {
        if *visible == Visibility::Hidden {
            continue;
        }
        if let (Val::Px(x), Val::Px(y)) = (node.left, node.top) {
            let size = size.size() * size.inverse_scale_factor();
            occupied.push(Rect::from_center_size(Vec2::new(x, y - size.y * 0.5), size));
        }
    }
    // Reuse each target's measured text even if proximity order changes.
    free.clear();
    for (entity, mut target, .., mut visible) in &mut names {
        if target
            .0
            .is_none_or(|id| !candidates.iter().any(|c| c.1 == id))
        {
            visible.set_if_neq(Visibility::Hidden);
            if target.0.is_some() {
                target.0 = None;
            }
            free.push(entity);
        }
    }
    for &(_, id, at) in candidates.iter() {
        let Some(slot) = names
            .iter()
            .find(|(_, t, ..)| t.0 == Some(id))
            .map(|n| n.0)
            .or_else(|| free.pop())
        else {
            continue;
        };
        let (_, mut target, mut text, mut tint, mut node, size, mut visible) =
            names.get_mut(slot).unwrap();
        let (_, obj, role, ..) = objects.get(id).unwrap();
        if target.0 != Some(id) {
            target.0 = Some(id);
            text.0.clone_from(&obj.name);
            // Measure the new name before enabling its pointer target.
            continue;
        }
        let color = if feedback.hovered == Some(id) {
            Color::WHITE
        } else if session
            .busy(&db, &obj.object_id, &obj.interaction_id)
            .is_some()
        {
            Color::srgb(0.8, 0.76, 0.71)
        } else {
            role.color()
        };
        tint.set_if_neq(TextColor(color));
        let size = (size.size() * size.inverse_scale_factor()).ceil();
        let Some(pos) = layout::place_sign(&mut occupied, viewport, at, size) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        if node.left != px(pos.x) {
            node.left = px(pos.x);
        }
        if node.top != px(pos.y) {
            node.top = px(pos.y);
        }
        visible.set_if_neq(Visibility::Inherited);
    }
}
