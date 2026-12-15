use super::*;
use crate::{
    content::ContentDatabase,
    pointer::Choice,
    ui::{CREAM, lettering},
};

pub(crate) fn gallery(
    commands: &mut Commands,
    assets: &AssetServer,
    db: &ContentDatabase,
    session: &GameSession,
    bounds: Vec2,
    cursor: Vec2,
) -> Entity {
    let width = 354.;
    let height = 240.;
    let gold = Color::srgb(1., 0.81, 0.43);
    let unlocked = Emote::ALL
        .iter()
        .filter(|&&kind| session.state.locked_emote(&db.game, kind).is_none())
        .count();
    commands
        .spawn((
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                width: px(width),
                height: px(height),
                left: px((cursor.x - width + 20.).clamp(0., (bounds.x - width).max(0.))),
                top: px((cursor.y - height - 22.).clamp(0., (bounds.y - height).max(0.))),
                border: UiRect::all(px(2)),
                padding: UiRect::all(px(9)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(INK),
            BorderColor::all(gold),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                children![
                    lettering(
                        assets,
                        &format!("Gestures    {unlocked} / {}", Emote::ALL.len()),
                        19.,
                        gold,
                        true
                    ),
                    (
                        Choice::Cancel,
                        RelativeCursorPosition::default(),
                        BackgroundColor(Color::NONE),
                        lettering(assets, "Close [Esc]", 16., CREAM, true)
                    )
                ],
            ));
            for group in Emote::ALL.chunks(3) {
                root.spawn(Node {
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|row| {
                    for &kind in group {
                        let icon = match kind {
                            Emote::Wai => "ui/prayer.png",
                            Emote::Wave => "ui/feather.png",
                            Emote::Cheer => "ui/sun-tile.png",
                            Emote::Lotus => "ui/dance-fan.png",
                            Emote::Reel => "ui/river_prawn.png",
                            Emote::Drum => "ui/agility.png",
                        };
                        let locked = session.state.locked_emote(&db.game, kind).is_some();
                        let tint = if locked {
                            Color::srgb(0.72, 0.64, 0.53)
                        } else {
                            gold
                        };
                        let mut art = ImageNode::new(assets.load(icon));
                        if locked {
                            art.color = Color::WHITE.with_alpha(0.46);
                        }
                        row.spawn((
                            Choice::Gesture(kind),
                            RelativeCursorPosition::default(),
                            Node {
                                width: px(106),
                                height: px(80),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                flex_direction: FlexDirection::Column,
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BorderColor::all(if locked {
                                Color::srgb(0.43, 0.29, 0.19)
                            } else {
                                gold
                            }),
                            BackgroundColor(Color::NONE),
                            children![
                                (
                                    art,
                                    Node {
                                        width: px(37),
                                        height: px(37),
                                        ..default()
                                    }
                                ),
                                lettering(assets, kind.name(), 16., tint, true),
                                lettering(
                                    assets,
                                    if locked { "View quest" } else { "Perform" },
                                    13.,
                                    if locked {
                                        tint
                                    } else {
                                        Color::srgb(0.45, 0.93, 0.76)
                                    },
                                    true
                                )
                            ],
                        ));
                    }
                });
            }
            root.spawn(lettering(
                assets,
                "Complete quests to learn more gestures.",
                15.,
                CREAM,
                false,
            ));
        })
        .id()
}
