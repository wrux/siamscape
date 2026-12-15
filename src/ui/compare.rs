use super::*;

const HIGH: Color = Color::srgb(0.67, 0.9, 0.45);

fn scores(p: &mut ChildSpawnerCommands, mine: u16, theirs: u16, size: f32) {
    for (value, other) in [(mine, theirs), (theirs, mine)] {
        p.spawn(Node {
            width: px(38),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child(label(
            &value.to_string(),
            size,
            if value > other { HIGH } else { CREAM },
        ));
    }
}

pub(super) fn render(
    mut commands: Commands,
    network: Res<NetworkClient>,
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    assets: Res<AssetServer>,
    mut panel: Local<Option<Entity>>,
) {
    // A comparison is a snapshot, held until dismissal or leaving range.
    let Some(other) = &network.comparison else {
        if let Some(entity) = panel.take() {
            commands.entity(entity).despawn();
        }
        return;
    };
    if panel.is_some() {
        return;
    }
    let skills = &db.game.skills;
    let mut totals = (0u16, 0u16);
    let rows: Vec<_> = skills
        .iter()
        .filter_map(|skill| {
            let theirs = u16::from(*other.levels.get(&skill.id)?);
            let mine = u16::from(
                level_progress(
                    session
                        .state
                        .skill_xp
                        .get(&skill.id)
                        .copied()
                        .unwrap_or_default(),
                )
                .0,
            );
            totals.0 += mine;
            totals.1 += theirs;
            Some((skill, mine, theirs))
        })
        .collect();
    let row = || Node {
        align_items: AlignItems::Center,
        ..default()
    };
    let mut root = commands.spawn((
        GlobalZIndex(120),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            ..row()
        },
        BackgroundColor(Color::BLACK.with_alpha(0.42)),
    ));
    *panel = Some(root.id());
    root.with_children(|outer| {
        outer
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(2)),
                    padding: UiRect::all(px(16)),
                    row_gap: px(10),
                    ..row()
                },
                BorderColor::all(GOLD),
                BackgroundColor(Color::srgb(0.105, 0.062, 0.046)),
            ))
            .with_children(|p| {
                p.spawn(label(
                    &format!("Skills   /   You   &   {}", other.name),
                    22.,
                    GOLD,
                ));
                p.spawn(Node {
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|cols| {
                    for column in rows.chunks(rows.len().div_ceil(3).max(1)) {
                        cols.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(2),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(Node {
                                justify_content: JustifyContent::FlexEnd,
                                ..row()
                            })
                            .with_children(|head| {
                                for title in ["You", "Them"] {
                                    head.spawn(Node {
                                        width: px(38),
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    })
                                    .with_child(label(title, 13., GOLD));
                                }
                            });
                            for (skill, mine, theirs) in column {
                                col.spawn((
                                    Node {
                                        height: px(35),
                                        ..row()
                                    },
                                    BackgroundColor(INK),
                                ))
                                .with_children(|cell| {
                                    cell.spawn((
                                        ImageNode::new(
                                            assets.load(
                                                skill
                                                    .icon
                                                    .clone()
                                                    .unwrap_or_else(|| "ui/skills.png".into()),
                                            ),
                                        ),
                                        Node {
                                            width: px(26),
                                            height: px(26),
                                            margin: UiRect::horizontal(px(4)),
                                            ..default()
                                        },
                                    ));
                                    cell.spawn(Node {
                                        width: px(80),
                                        ..default()
                                    })
                                    .with_child(lettering(
                                        &assets,
                                        &skill.name,
                                        14.,
                                        CREAM,
                                        true,
                                    ));
                                    scores(cell, *mine, *theirs, 16.);
                                });
                            }
                        });
                    }
                });
                p.spawn(row()).with_children(|total| {
                    total.spawn(label("Total level    ", 17., GOLD));
                    scores(total, totals.0, totals.1, 17.);
                });
                p.spawn(label(
                    "Higher levels appear in green. Click anywhere or press Esc to close.",
                    14.,
                    CREAM,
                ));
            });
    });
}
