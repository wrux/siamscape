use super::*;
use bevy::ui::FocusPolicy;

#[derive(Resource, Default)]
pub(crate) struct Tracking(pub crate::xp::Tracker, bool);

impl Tracking {
    pub(crate) fn welcome(
        &mut self,
        actor: u64,
        state: &crate::protocol::PlayerGameState,
        game: &crate::content::GameDefinitions,
    ) {
        self.0 = default();
        self.receive(actor, state, game);
        self.1 = true;
    }

    pub(crate) fn receive(
        &mut self,
        actor: u64,
        state: &crate::protocol::PlayerGameState,
        game: &crate::content::GameDefinitions,
    ) {
        self.1 |= self.0.observe(actor, state, game, 0.);
    }
}

pub(super) fn update(
    mut commands: Commands,
    mut tracking: ResMut<Tracking>,
    mut panel: Local<Option<Entity>>,
    mut last_layout: Local<(u16, bool)>,
    time: Res<Time<Real>>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
) {
    let dirty = std::mem::take(&mut tracking.1);
    let tracker = &mut tracking.0;
    let fighting = pack::active_bout(&session).is_some();
    let settings = &session.state.xp_hud;
    let top = xp_panel::Layout::new(settings, fighting).drops_top(settings, fighting);
    let layout = (top, settings.detailed_drops);
    let moved = std::mem::replace(&mut *last_layout, layout) != layout;
    if !tracker.observe(session.actor, &session.state, &db.game, time.delta_secs())
        && !moved
        && !dirty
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
        if !settings.detailed_drops {
            for reward in tracker.recent.iter().rev().take(4) {
                compact(p, &assets, &db, reward);
            }
            return;
        }
        for gain in tracker
            .recent
            .iter()
            .rev()
            .flat_map(|reward| &reward.gains)
            .take(4)
        {
            let skill = &db.game.skills[gain.skill];
            let before = level_progress(gain.from).0;
            let level = level_progress(gain.to).0;
            let raised = level > before;
            let (progress, fraction) = guide::progress(gain.to);
            let unlocks = if raised {
                db.game
                    .unlocked_between(&skill.id, before, level)
                    .map(|entry| entry.name())
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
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

fn compact(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    db: &ContentDatabase,
    reward: &crate::xp::Reward,
) {
    let raised = |g: &crate::xp::Gain| level_progress(g.to).0 > level_progress(g.from).0;
    let highlight = reward.gains.iter().any(raised);
    p.spawn((
        Node {
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            max_width: px(340),
            padding: UiRect::axes(px(12), px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(9)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.09, 0.055, 0.035, 0.91)),
        BorderColor::all(if highlight {
            GOLD
        } else {
            Color::srgb(0.59, 0.41, 0.21)
        }),
        FocusPolicy::Pass,
    ))
    .with_children(|card| {
        card.spawn(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(5),
            min_width: px(200),
            min_height: px(28),
            flex_wrap: if reward.gains.len() > 6 {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            },
            ..default()
        })
        .with_children(|row| {
            for gain in &reward.gains {
                let skill = &db.game.skills[gain.skill];
                row.spawn((
                    ImageNode::new(
                        assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into())),
                    ),
                    Node {
                        width: px(26),
                        height: px(26),
                        ..default()
                    },
                ));
                if reward.gains.len() == 1 {
                    row.spawn(lettering(assets, &skill.name, 17., CREAM, true));
                }
            }
            row.spawn((
                lettering(
                    assets,
                    &format!("+{} XP", guide::number(reward.total())),
                    21.,
                    GOLD,
                    true,
                ),
                TextLayout::no_wrap(),
            ));
        });
        for gain in reward.gains.iter().filter(|g| raised(g)) {
            let skill = &db.game.skills[gain.skill];
            let level = level_progress(gain.to).0;
            card.spawn(lettering(
                assets,
                &format!("{} level up!   {level}", skill.name),
                18.,
                GOLD,
                true,
            ));
            let unlocks = db
                .game
                .unlocked_between(&skill.id, level_progress(gain.from).0, level)
                .map(|entry| entry.name())
                .collect::<Vec<_>>();
            if !unlocks.is_empty() {
                card.spawn((
                    lettering(
                        assets,
                        &format!("Unlocked {}", unlocks.join(", ")),
                        15.,
                        CREAM,
                        true,
                    ),
                    TextLayout::justify(Justify::Center),
                ));
            }
        }
    });
}
