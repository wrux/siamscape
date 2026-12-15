use super::*;
use bevy::ui::FocusPolicy;

#[derive(Resource, Default)]
pub(crate) struct Tracking(pub crate::xp::Tracker);

pub(super) fn update(
    mut commands: Commands,
    mut tracking: ResMut<Tracking>,
    mut panel: Local<Option<Entity>>,
    mut last_top: Local<u16>,
    time: Res<Time>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
) {
    let tracker = &mut tracking.0;
    let fighting = pack::active_bout(&session).is_some();
    let settings = &session.state.xp_hud;
    let top = xp_panel::Layout::new(settings, fighting).drops_top(settings, fighting);
    let moved = std::mem::replace(&mut *last_top, top) != top;
    if !tracker.observe(
        session.actor,
        &session.state,
        &db.game.skills,
        time.delta_secs(),
    ) && !moved
    {
        return;
    }
    if let Some(panel) = panel.take() {
        commands.entity(panel).despawn();
    }
    if tracker.recent.is_empty() {
        return;
    }
    let mut root = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(top as f32),
            width: percent(100),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
        FocusPolicy::Pass,
        Pickable::IGNORE,
        GlobalZIndex(5),
    ));
    root.with_children(|p| {
        for gain in tracker.recent.iter().rev().take(4) {
            let skill = &db.game.skills[gain.skill];
            let before = level_progress(gain.from).0;
            let level = level_progress(gain.to).0;
            let raised = level > before;
            let (progress, fraction) = guide::progress(gain.to);
            let unlocks = db
                .game
                .interactions
                .iter()
                .filter(|d| {
                    d.requirement
                        .as_ref()
                        .is_some_and(|(id, n)| id == &skill.id && *n > before && *n <= level)
                })
                .map(|d| d.prompt.as_str())
                .collect::<Vec<_>>();
            p.spawn((
                Node {
                    width: px(344),
                    align_items: AlignItems::Center,
                    column_gap: px(9),
                    padding: UiRect::axes(px(11), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.11, 0.065, 0.04, 0.94)),
                BorderColor::all(if raised {
                    GOLD
                } else {
                    Color::srgb(0.6, 0.4, 0.2)
                }),
                FocusPolicy::Pass,
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: px(33),
                        height: px(33),
                        ..default()
                    },
                    ImageNode::new(
                        assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into())),
                    ),
                ));
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    width: px(276),
                    ..default()
                })
                .with_children(|p| {
                    let title = if raised {
                        format!("{} level up!   {level}", skill.name)
                    } else {
                        skill.name.clone()
                    };
                    p.spawn((
                        Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        children![
                            label(&title, 16., GOLD),
                            label(
                                &format!("+{} XP", guide::number(gain.to - gain.from)),
                                16.,
                                CREAM
                            )
                        ],
                    ));
                    p.spawn((
                        Node {
                            height: px(5),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.36, 0.14, 0.08)),
                        children![(
                            Node {
                                width: percent(fraction),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.55, 0.78, 0.28))
                        )],
                    ));
                    p.spawn(label(&progress, 13., CREAM));
                    if !unlocks.is_empty() {
                        p.spawn(label(
                            &format!("Unlocked {}", unlocks.join(", ")),
                            14.,
                            GOLD,
                        ));
                    }
                });
            });
        }
    });
    *panel = Some(root.id());
}
