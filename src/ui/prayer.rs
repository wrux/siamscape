use super::*;
use crate::{content::PrayerEffect, protocol::CombatInput};

#[derive(Component)]
pub(super) struct Tile(usize);
#[derive(Component)]
pub(super) enum Caption {
    Title,
    Charges,
    Name,
    Description,
    Hint,
}

pub(super) fn setup(
    commands: &mut Commands,
    pane: Entity,
    db: &ContentDatabase,
    assets: &AssetServer,
) {
    commands.entity(pane).with_children(|p| {
        p.spawn((
            Node {
                height: px(30),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px(8)),
                ..default()
            },
            children![
                (Caption::Title, lettering(assets, "", 19., GOLD, true)),
                (Caption::Charges, lettering(assets, "", 16., CREAM, true))
            ],
        ));
        p.spawn(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::px(3, 90.),
            grid_auto_rows: vec![GridTrack::px(82.)],
            row_gap: px(4),
            column_gap: px(4),
            ..default()
        })
        .with_children(|grid| {
            for (index, prayer) in db.game.prayers.iter().enumerate() {
                grid.spawn((
                    Tile(index),
                    RelativeCursorPosition::default(),
                    ImageNode::new(assets.load("ui/hud-tab.png"))
                        .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BorderColor::all(Color::NONE),
                    children![
                        (
                            ImageNode::new(assets.load(prayer.icon.clone())),
                            Node {
                                width: px(35),
                                height: px(35),
                                ..default()
                            }
                        ),
                        (
                            lettering(assets, &prayer.name, 14., CREAM, true),
                            bevy::text::LineHeight::Px(15.)
                        ),
                        (
                            lettering(assets, &format!("Lvl {}", prayer.level), 14., GOLD, true),
                            bevy::text::LineHeight::Px(15.)
                        )
                    ],
                ));
            }
        });
        p.spawn((
            Node {
                height: px(31),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.065, 0.04)),
            children![(Caption::Name, lettering(assets, "", 18., GOLD, true))],
        ));
        p.spawn((
            Caption::Description,
            lettering(assets, "", 16., CREAM, true),
            TextLayout::justify(Justify::Center),
        ));
        p.spawn((
            Caption::Hint,
            lettering(assets, "", 15., GOLD, true),
            TextLayout::justify(Justify::Center),
        ));
    });
}

pub(super) fn update(
    page: Res<Page>,
    db: Res<ContentDatabase>,
    trim: Res<Trim>,
    mut session: ResMut<GameSession>,
    client: Res<NetworkClient>,
    menu: Res<crate::pointer::Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mut tiles: Query<(
        &Tile,
        &RelativeCursorPosition,
        &mut ImageNode,
        &mut BorderColor,
        &mut UiTransform,
    )>,
    mut captions: Query<(&Caption, &mut Text)>,
) {
    if *page != Page::Prayer {
        return;
    }
    let state = &session.state;
    let bout = pack::active_bout(&session);
    let Some(current) = bout
        .and_then(|b| b.prayer_def(&db.game))
        .or_else(|| state.quick_prayer(&db.game))
    else {
        return;
    };
    let level = state.prayer_level();
    let max = crate::actions::bout_capacity(state).1;
    let charges = bout.map_or(max, |b| b.prayer);
    let active = bout.is_some_and(|b| b.protected);
    let mut shown = current;
    let mut choice = None;
    for (tile, cursor, mut image, mut rim, mut transform) in &mut tiles {
        let prayer = &db.game.prayers[tile.0];
        let selected = prayer.id == current.id;
        let unlocked = level >= prayer.level;
        let available = unlocked && charges >= prayer.cost;
        let over = cursor.cursor_over() && !menu.consumed && menu.root.is_none();
        trim.paint(&mut image, selected, over && available);
        let tint = if available {
            Color::WHITE
        } else {
            Color::srgb(0.43, 0.43, 0.43)
        };
        if image.color != tint {
            image.color = tint;
        }
        rim.set_if_neq(BorderColor::all(if selected && active {
            Color::srgb(0.34, 1., 0.76)
        } else if selected {
            GOLD
        } else {
            Color::NONE
        }));
        let scale = if available {
            Vec2::ONE
        } else {
            Vec2::splat(0.94)
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
        if over {
            shown = prayer;
            feedback.interactive = available;
            if available
                && mouse.just_pressed(MouseButton::Left)
                && !keys.just_pressed(KeyCode::KeyP)
            {
                choice = Some(CombatInput::Prayer {
                    id: prayer.id.clone(),
                });
            }
        }
    }
    let hint = if level < shown.level {
        format!("Requires level {} Prayer", shown.level)
    } else if charges < shown.cost {
        "Not enough charges this bout".into()
    } else if bout.is_some() {
        if active && current.id == shown.id {
            "Click to deactivate".into()
        } else {
            "Click to activate".into()
        }
    } else if current.id == shown.id {
        "Press P during a bout to activate".into()
    } else {
        "Click to set as quick prayer".into()
    };
    for (part, mut text) in &mut captions {
        let value = match part {
            Caption::Title => format!("Prayer   {level}"),
            Caption::Charges => format!("{charges} / {max} charges"),
            Caption::Name => {
                let status = if shown.id != current.id {
                    format!("Level {}", shown.level)
                } else if active {
                    "Active".into()
                } else {
                    "Selected".into()
                };
                format!("{}   /   {status}", shown.name)
            }
            Caption::Description => {
                let effect = shown.effect.description();
                let unit = if shown.cost == 1 { "charge" } else { "charges" };
                format!("{effect}\nCosts {} {unit} per use", shown.cost)
            }
            Caption::Hint => hint.clone(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let Some(input) = choice {
        if client.connected {
            client.combat(input);
        } else {
            let GameSession {
                state, work, actor, ..
            } = &mut *session;
            crate::actions::combat_input(&db.game, state, work, *actor, input);
        }
    }
}

impl PrayerEffect {
    pub(super) fn description(self) -> String {
        match self {
            PrayerEffect::Ward(n) => format!("Block up to {n} damage per hit"),
            PrayerEffect::Focus(n) => format!("Add {n} damage to each strike"),
            PrayerEffect::Mend(n) => format!("Heal up to {n} HP when you strike"),
        }
    }
}
