use super::*;
use crate::{
    pointer::Choice,
    protocol::{XpHud, XpPosition, XpSize, XpSource},
};

const JADE: Color = Color::srgb(0.42, 0.94, 0.78);
const EDGE: Color = Color::srgb(0.68, 0.46, 0.22);

fn option(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    text: &str,
    icon: Option<&str>,
    active: bool,
    choice: Choice,
) {
    parent
        .spawn((
            choice,
            RelativeCursorPosition::default(),
            BackgroundColor(Color::NONE),
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                height: px(34),
                align_items: AlignItems::Center,
                justify_content: if icon.is_some() {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                padding: UiRect::horizontal(px(6)),
                column_gap: px(6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BorderColor::all(if active {
                JADE
            } else {
                Color::srgb(0.37, 0.25, 0.16)
            }),
        ))
        .with_children(|p| {
            if let Some(path) = icon {
                p.spawn((
                    ImageNode::new(assets.load(path.to_owned())),
                    Node {
                        width: px(22),
                        height: px(22),
                        ..default()
                    },
                ));
            }
            p.spawn(lettering(
                assets,
                text,
                16.,
                if active { JADE } else { CREAM },
                true,
            ));
        });
}

pub(super) fn setup(
    commands: &mut Commands,
    assets: &AssetServer,
    db: &ContentDatabase,
    settings: &XpHud,
) -> Entity {
    let select = |source| {
        Choice::Xp(XpHud {
            visible: true,
            source,
            ..settings.clone()
        })
    };
    let row = || Node {
        column_gap: px(4),
        ..default()
    };
    commands
        .spawn((
            GlobalZIndex(100),
            BackgroundColor(INK),
            BorderColor::all(EDGE),
            Node {
                position_type: PositionType::Absolute,
                top: px(46),
                right: px(236),
                width: px(444),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(9)),
                padding: UiRect::all(px(12)),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    margin: UiRect::bottom(px(5)),
                    ..default()
                },
                children![
                    lettering(assets, "Experience tracker", 22., GOLD, true),
                    lettering(assets, "Esc to close", 14., CREAM, false)
                ],
            ));
            p.spawn(row()).with_children(|r| {
                option(
                    r,
                    assets,
                    "Total XP",
                    None,
                    settings.source == XpSource::Total,
                    select(XpSource::Total),
                );
                option(
                    r,
                    assets,
                    "Session XP",
                    None,
                    settings.source == XpSource::Session,
                    select(XpSource::Session),
                );
                option(
                    r,
                    assets,
                    "Reset session XP",
                    None,
                    false,
                    Choice::ResetSessionXp,
                );
            });
            p.spawn(lettering(assets, "Track a skill", 16., GOLD, true));
            for skills in db.game.skills.chunks(3) {
                p.spawn(row()).with_children(|r| {
                    for skill in skills {
                        let src = XpSource::Skill(skill.id.clone());
                        option(
                            r,
                            assets,
                            &skill.name,
                            skill.icon.as_deref(),
                            settings.source == src,
                            select(src),
                        );
                    }
                });
            }
            p.spawn(lettering(
                assets,
                "Tracker position and size",
                16.,
                GOLD,
                true,
            ));
            p.spawn(row()).with_children(|r| {
                for (title, position) in [
                    ("Left", XpPosition::Left),
                    ("Centre", XpPosition::Center),
                    ("Right", XpPosition::Right),
                ] {
                    option(
                        r,
                        assets,
                        title,
                        None,
                        settings.position == position,
                        Choice::Xp(XpHud {
                            position,
                            visible: true,
                            ..settings.clone()
                        }),
                    );
                }
            });
            p.spawn(row()).with_children(|r| {
                for (title, size) in [
                    ("Compact", XpSize::Compact),
                    ("Normal", XpSize::Normal),
                    ("Large", XpSize::Large),
                ] {
                    option(
                        r,
                        assets,
                        title,
                        None,
                        settings.size == size,
                        Choice::Xp(XpHud {
                            size,
                            visible: true,
                            ..settings.clone()
                        }),
                    );
                }
            });
            p.spawn(Node {
                margin: UiRect::top(px(6)),
                ..row()
            })
            .with_children(|r| {
                option(
                    r,
                    assets,
                    if settings.mute_drops {
                        "Show XP drops"
                    } else {
                        "Hide XP drops"
                    },
                    None,
                    false,
                    Choice::Xp(XpHud {
                        mute_drops: !settings.mute_drops,
                        ..settings.clone()
                    }),
                );
                option(
                    r,
                    assets,
                    if settings.visible {
                        "Hide tracker"
                    } else {
                        "Show tracker"
                    },
                    None,
                    false,
                    Choice::Xp(XpHud {
                        visible: !settings.visible,
                        ..settings.clone()
                    }),
                );
                option(
                    r,
                    assets,
                    if settings.detailed_drops {
                        "Group drops"
                    } else {
                        "Detailed drops"
                    },
                    None,
                    false,
                    Choice::Xp(XpHud {
                        detailed_drops: !settings.detailed_drops,
                        ..settings.clone()
                    }),
                );
            });
        })
        .id()
}

#[derive(PartialEq, Clone, Copy)]
pub(super) enum Value {
    Total(u64),
    Session,
    Skill(usize, u64),
}

#[derive(PartialEq, Clone, Copy)]
pub(super) struct Layout {
    position: XpPosition,
    size: XpSize,
    top: u16,
}

impl Layout {
    pub(super) fn new(settings: &XpHud, fighting: bool) -> Self {
        let top = match settings.position {
            XpPosition::Left => 202, // below the district, goal and time trial
            XpPosition::Center => {
                if fighting {
                    160
                } else {
                    16
                }
            }
            XpPosition::Right => 246, // below the minimap and orbs
        };
        Self {
            position: settings.position,
            size: settings.size,
            top,
        }
    }

    pub(super) fn drops_top(self, settings: &XpHud, fighting: bool) -> u16 {
        if settings.visible && self.position == XpPosition::Center {
            let skill = matches!(settings.source, XpSource::Skill(_));
            self.top
                + match (self.size, skill) {
                    (XpSize::Compact, _) => 48,
                    (XpSize::Normal, true) => 76,
                    (XpSize::Large, true) => 86,
                    (XpSize::Normal, false) => 48,
                    (XpSize::Large, false) => 56,
                }
        } else if fighting {
            160
        } else {
            16
        }
    }
}

pub(super) fn render(
    mut commands: Commands,
    assets: Res<AssetServer>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    mut shown: Local<Option<(Entity, Value, Layout)>>,
) {
    let settings = &session.state.xp_hud;
    let value = settings.visible.then(|| match &settings.source {
        XpSource::Session => Value::Session,
        XpSource::Skill(id) => db
            .game
            .skills
            .iter()
            .position(|s| s.id == *id)
            .map(|index| {
                Value::Skill(
                    index,
                    session.state.skill_xp.get(id).copied().unwrap_or_default(),
                )
            })
            .unwrap_or_else(|| Value::Total(total_xp(&session, &db))),
        _ => Value::Total(total_xp(&session, &db)),
    });
    let layout = Layout::new(settings, pack::active_bout(&session).is_some());
    if value.map(|v| (v, layout)) == shown.map(|(_, v, l)| (v, l)) {
        return;
    }
    if let Some((old, _, _)) = shown.take() {
        commands.entity(old).despawn();
    }
    let Some(value) = value else { return };
    let (font, icon, width, gap) = match layout.size {
        XpSize::Compact => (14., 22., 188., 4.),
        XpSize::Normal => (16., 32., 220., 7.),
        XpSize::Large => (19., 38., 254., 9.),
    };
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(layout.top as f32),
                width: percent(100),
                padding: UiRect::horizontal(px(12)),
                justify_content: match layout.position {
                    XpPosition::Left => JustifyContent::Start,
                    XpPosition::Center => JustifyContent::Center,
                    XpPosition::Right => JustifyContent::End,
                },
                ..default()
            },
            Pickable::IGNORE,
            bevy::ui::FocusPolicy::Pass,
        ))
        .id();
    let mut panel = commands.spawn((
        ChildOf(root),
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(10), px(gap)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            column_gap: px(9),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(INK),
        BorderColor::all(EDGE),
    ));
    panel.with_children(|p| match value {
        Value::Session => {
            p.spawn(lettering(&assets, "Session XP", font, GOLD, true));
            p.spawn((
                SessionRate::new(None, None),
                lettering(&assets, "", font, JADE, true),
            ));
        }
        Value::Total(xp) => {
            p.spawn(lettering(&assets, "Total XP", font, GOLD, true));
            p.spawn(lettering(
                &assets,
                &guide::number(xp),
                font + 2.,
                CREAM,
                true,
            ));
        }
        Value::Skill(index, xp) => {
            let skill = &db.game.skills[index];
            let (progress, fraction) = guide::progress(xp);
            p.spawn((
                ImageNode::new(
                    assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into())),
                ),
                Node {
                    width: px(icon),
                    height: px(icon),
                    ..default()
                },
            ));
            p.spawn(Node {
                width: px(width),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..default()
            })
            .with_children(|column| {
                column.spawn((
                    Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    children![
                        lettering(
                            &assets,
                            &format!("{}  {}", skill.name, level_progress(xp).0),
                            font,
                            GOLD,
                            true
                        ),
                        lettering(
                            &assets,
                            &format!("{} XP", guide::number(xp)),
                            font,
                            CREAM,
                            true
                        )
                    ],
                ));
                column.spawn((
                    Node {
                        height: px(5),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.16, 0.09)),
                    children![(
                        Node {
                            width: percent(fraction),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(JADE)
                    )],
                ));
                if layout.size != XpSize::Compact {
                    column.spawn(lettering(&assets, &progress, font - 1., CREAM, false));
                }
            });
        }
    });
    *shown = Some((root, value, layout));
}

// Update only the text. Rebuilding the tooltip each second would invalidate
// its layout while the pointer is still over the same skill.
#[derive(Component)]
pub(super) struct SessionRate {
    skill: Option<usize>,
    remaining: Option<u64>,
    last: Option<(u64, u64)>,
}

impl SessionRate {
    pub(super) fn new(skill: Option<usize>, remaining: Option<u64>) -> Self {
        Self {
            skill,
            remaining,
            last: None,
        }
    }

    fn caption(&self, gained: u64, seconds: u64) -> String {
        let skill = self.skill.is_some();
        let gain = guide::number(gained);
        if gained == 0 || seconds < 60 {
            return if skill {
                format!("Session   +{gain} XP")
            } else {
                gain
            };
        }
        let hourly =
            ((u128::from(gained) * 3600) / u128::from(seconds)).min(u128::from(u64::MAX)) as u64;
        let rate = if hourly == 0 {
            "<1".into()
        } else {
            guide::number(hourly)
        };
        if !skill {
            return format!("{gain}   /   {rate} XP/h");
        }
        let mut text = format!("+{gain} XP   /   {rate} XP/h");
        if let Some(left) = self.remaining {
            let eta = (u128::from(left) * u128::from(seconds)).div_ceil(u128::from(gained));
            let duration = match eta {
                0..=59 => format!("{eta}s"),
                60..=3599 => format!("{}m", eta.div_ceil(60)),
                3600..=86399 => format!("{}h {}m", eta / 3600, eta % 3600 / 60),
                _ => format!("{}d", eta.div_ceil(86400)),
            };
            text.push_str(&format!("   /   ~{duration} left"));
        }
        text
    }
}

pub(super) fn refresh_rate(
    tracking: Res<gains::Tracking>,
    mut rows: Query<(&mut SessionRate, &mut Text)>,
) {
    for (mut rate, mut text) in &mut rows {
        let sample = tracking.0.session(rate.skill);
        if rate.last != Some(sample) {
            rate.last = Some(sample);
            text.set_if_neq(Text::new(rate.caption(sample.0, sample.1)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_uses_full_session_and_eta_uses_unrounded_gains() {
        let row = SessionRate::new(Some(0), Some(83));
        assert_eq!(row.caption(0, 120), "Session   +0 XP");
        assert_eq!(row.caption(30, 59), "Session   +30 XP");
        assert_eq!(
            row.caption(30, 60),
            "+30 XP   /   1,800 XP/h   /   ~3m left"
        );
        assert_eq!(row.caption(30, 120), "+30 XP   /   900 XP/h   /   ~6m left");
        assert_eq!(
            SessionRate::new(None, None).caption(30, 60),
            "30   /   1,800 XP/h"
        );
        assert_eq!(
            SessionRate::new(Some(0), None).caption(30, 60),
            "+30 XP   /   1,800 XP/h"
        );
        assert!(row.caption(1, 7200).contains("<1 XP/h"));
        assert!(row.caption(u64::MAX, 60).contains("XP/h"));
    }
}
