//! Local progress for server-timed gathering, production and spell batches.
use super::*;
use crate::content::GameAction;

#[derive(Component)]
pub(crate) struct Stop;
#[derive(Component)]
pub(super) struct Panel;
#[derive(Component)]
pub(super) struct Fill;
#[derive(Component)]
pub(super) struct Icon;
#[derive(Component)]
pub(super) enum Caption {
    Title,
    Count,
    Phase,
    Eta,
}

pub(super) fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let row = || Node {
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..default()
    };
    let text = |kind, size, colour| {
        (
            kind,
            lettering(&assets, "", size, colour, true),
            TextLayout::no_wrap(),
        )
    };
    commands.spawn((
        Panel,
        RelativeCursorPosition::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: px(14),
            bottom: px(210),
            align_items: AlignItems::Center,
            column_gap: px(12),
            padding: UiRect::axes(px(12), px(8)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.11, 0.065, 0.04, 0.96)),
        BorderColor::all(Color::srgb(0.69, 0.48, 0.24)),
        children![
            (
                Icon,
                ImageNode::default(),
                Node {
                    width: px(36),
                    height: px(36),
                    ..default()
                }
            ),
            (
                Node {
                    width: px(305),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                },
                children![
                    (
                        row(),
                        children![
                            text(Caption::Title, 18., GOLD),
                            text(Caption::Count, 16., CREAM)
                        ]
                    ),
                    (
                        Node {
                            height: px(8),
                            border: UiRect::all(px(1)),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.47, 0.32, 0.16)),
                        BackgroundColor(Color::BLACK),
                        children![(
                            Fill,
                            Node {
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(GOLD)
                        )]
                    ),
                    (
                        row(),
                        children![
                            text(Caption::Phase, 15., CREAM),
                            text(Caption::Eta, 15., GOLD)
                        ]
                    )
                ]
            ),
            (
                Stop,
                RelativeCursorPosition::default(),
                ImageNode::default().with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                Node {
                    width: px(82),
                    height: px(38),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![lettering(&assets, "Stop [Esc]", 16., CREAM, true)]
            )
        ],
    ));
}

pub(super) fn update(
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    trim: Res<Trim>,
    atlas: Single<&Node, (With<wayfinding::Atlas>, Without<Panel>, Without<Fill>)>,
    guide: Res<guide::Guide>,
    market: Res<market::Market>,
    talk: Res<dialogue::Conversation>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut fill: Single<(&mut Node, &mut BackgroundColor), (With<Fill>, Without<Panel>)>,
    mut icon: Single<&mut ImageNode, With<Icon>>,
    mut stop: Single<(&RelativeCursorPosition, &mut ImageNode), (With<Stop>, Without<Icon>)>,
    mut captions: Query<(&Caption, &mut Text)>,
) {
    let active = session
        .work
        .iter()
        .find(|w| w.gathering_for(session.actor))
        .and_then(|job| {
            let def = db
                .game
                .interactions
                .iter()
                .find(|d| d.id == job.interaction_id)?;
            Some((job, def, job.gathering.as_ref()?, job.batch_time(def)?))
        });
    let Some((job, def, series, (remaining, total))) = active.filter(|_| {
        atlas.display == Display::None && !guide.open() && !market.open() && !talk.open()
    }) else {
        if panel.display != Display::None {
            panel.display = Display::None;
        }
        return;
    };
    if panel.display != Display::Flex {
        panel.display = Display::Flex;
    }
    let (cursor, button) = &mut *stop;
    trim.paint(button, true, cursor.cursor_over());
    let asset = def
        .actions
        .iter()
        .find_map(|action| {
            let GameAction::GrantExperience { skill_id, .. } = action else {
                return None;
            };
            db.game
                .skills
                .iter()
                .find(|s| s.id == *skill_id)?
                .icon
                .as_deref()
        })
        .unwrap_or("ui/skills.png");
    if icon
        .image
        .path()
        .is_none_or(|p| p.path() != std::path::Path::new(asset))
    {
        icon.image = assets.load(asset.to_owned());
    }
    let phase = if job.yielding() {
        "Resuming"
    } else if job.owner.is_none() {
        "Resource recovering"
    } else {
        "Working"
    };
    let (bar, tint) = &mut *fill;
    // Shared resources show completed rounds only. Neither the bar nor
    // an estimated finish time should give away the respawn clock.
    let progress = if def.recovery_ms > 0 {
        series.completed as f32 / series.total as f32
    } else {
        1. - remaining / total
    };
    let width = percent(100. * progress.clamp(0., 1.));
    if bar.width != width {
        bar.width = width;
    }
    tint.set_if_neq(BackgroundColor(if job.owner.is_some() {
        Color::srgb(0.32, 0.78, 0.52)
    } else {
        GOLD
    }));
    for (field, mut text) in &mut captions {
        let next = match field {
            Caption::Title => def.working.as_ref().unwrap_or(&def.prompt).clone(),
            Caption::Count => format!("{} / {} done", series.completed, series.total),
            Caption::Phase if job.owner.is_none() => phase.into(),
            Caption::Phase => format!("{phase}   {:.1}s", job.remaining),
            Caption::Eta if def.recovery_ms > 0 => String::new(),
            Caption::Eta => format!("About {}s left", remaining.ceil() as u32),
        };
        if next != text.0 {
            text.0 = next;
        }
    }
}
