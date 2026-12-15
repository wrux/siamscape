use super::*;
use crate::{content::EquipmentSlot, protocol::CombatInput};

#[derive(Component, Clone, Copy)]
pub(super) enum Control {
    Style(usize),
    Auto,
    Strike,
    Special,
    Gear(EquipmentSlot),
}

#[derive(Component, Clone, Copy)]
pub(super) enum Caption {
    Equipment,
    Level,
    Category,
    Button(Control),
}

#[derive(Component)]
pub(super) struct Icon(Control);

fn button(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    control: Control,
    width: f32,
    height: f32,
) {
    let square = matches!(control, Control::Style(_) | Control::Strike);
    let icon = matches!(
        control,
        Control::Style(_) | Control::Gear(_) | Control::Strike
    );
    parent
        .spawn((
            control,
            RelativeCursorPosition::default(),
            ImageNode::new(assets.load("ui/hud-tab.png"))
                .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
            Node {
                width: px(width),
                height: px(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: if square {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: px(10),
                ..default()
            },
        ))
        .with_children(|b| {
            if icon {
                b.spawn((
                    Icon(control),
                    ImageNode::default(),
                    Node {
                        width: px(30),
                        height: px(30),
                        ..default()
                    },
                ));
            }
            b.spawn((
                Caption::Button(control),
                lettering(assets, "", 16., CREAM, true),
                bevy::text::LineHeight::Px(17.),
                TextLayout::justify(Justify::Center),
            ));
        });
}

pub(super) fn setup(commands: &mut Commands, assets: &AssetServer, fight: Entity, gear: Entity) {
    let center = || Node {
        width: percent(100),
        align_items: AlignItems::Center,
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        ..default()
    };
    commands.entity(fight).with_children(|parent| {
        parent.spawn(center()).with_children(|p| {
            p.spawn((
                Caption::Equipment,
                lettering(assets, "", 22., GOLD, true),
                bevy::text::LineHeight::Px(22.),
            ));
            p.spawn((
                Caption::Level,
                lettering(assets, "", 16., CREAM, true),
                bevy::text::LineHeight::Px(16.),
            ));
            p.spawn(Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::px(2, 124.),
                grid_auto_rows: vec![GridTrack::px(72.)],
                column_gap: px(5),
                row_gap: px(4),
                ..default()
            })
            .with_children(|g| {
                for n in 0..4 {
                    button(g, assets, Control::Style(n), 124., 72.);
                }
                button(g, assets, Control::Strike, 124., 72.);
            });
            button(p, assets, Control::Auto, 253., 36.);
            button(p, assets, Control::Special, 253., 30.);
            p.spawn((Caption::Category, lettering(assets, "", 16., GOLD, true)));
        });
    });
    commands.entity(gear).with_children(|parent| {
        parent.spawn(center()).with_children(|p| {
            p.spawn(lettering(assets, "Worn equipment", 21., GOLD, true));
            for slot in [
                EquipmentSlot::Hands,
                EquipmentSlot::Back,
                EquipmentSlot::Waist,
            ] {
                button(p, assets, Control::Gear(slot), 254., 64.);
            }
            p.spawn(lettering(
                assets,
                "Select an item to remove it.",
                15.,
                CREAM,
                false,
            ));
        });
    });
}

pub(super) fn update(
    page: Res<Page>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    trim: Res<Trim>,
    mut session: ResMut<GameSession>,
    network: Res<NetworkClient>,
    menu: Res<crate::pointer::Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mut buttons: Query<(&Control, &RelativeCursorPosition, &mut Node, &mut ImageNode)>,
    mut labels: Query<(&Caption, &mut Text)>,
    mut icons: Query<(&Icon, &mut ImageNode, &mut Visibility), Without<Control>>,
) {
    if !matches!(*page, Page::Combat | Page::Gear) {
        return;
    }
    let state = &session.state;
    let Some((kit, style)) = state.combat(&db.game) else {
        return;
    };
    let worn = |slot| {
        db.game.items.iter().find(|i| {
            i.equipment.as_ref().is_some_and(|e| e.slot == slot) && state.worn.contains(&i.id)
        })
    };
    let skill = |n: usize| {
        kit.styles
            .get(n)
            .and_then(|s| db.game.skills.iter().find(|t| t.id == s.skill))
    };
    let bout = pack::active_bout(&session);
    let special = bout.map_or(kit.special, |b| b.special);
    let charged = bout.is_some_and(|b| b.charged);
    let queued = bout.is_some_and(|b| b.queued);
    let mut input = None;
    let mut remove = None;
    for (control, cursor, mut node, mut image) in &mut buttons {
        if matches!(control, Control::Gear(_)) != (*page == Page::Gear) {
            continue;
        }
        let show = match control {
            Control::Style(n) => *n < kit.styles.len(),
            Control::Strike => kit.styles.len() < 4 && state.manual_combat && bout.is_some(),
            Control::Special => kit.special > 0,
            _ => true,
        };
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if !show {
            continue;
        }
        let active = match control {
            Control::Style(n) => kit.styles[*n].id == style.id,
            Control::Auto => !state.manual_combat,
            Control::Strike => queued,
            Control::Special => charged,
            Control::Gear(_) => false,
        };
        let over = cursor.cursor_over() && menu.root.is_none() && !menu.consumed;
        let surface = match control {
            Control::Style(_) | Control::Strike if !over && !active => Some("ui/hud-stone.png"),
            Control::Special if !over && !charged && special > 0 => Some("ui/hud-energy.png"),
            _ => None,
        };
        if let Some(path) = surface {
            if image
                .image
                .path()
                .is_none_or(|p| p.path() != std::path::Path::new(path))
            {
                image.image = assets.load(path);
            }
        } else {
            trim.paint(&mut image, active, over);
        }
        if !over {
            continue;
        }
        let click = mouse.just_pressed(MouseButton::Left);
        feedback.interactive = true;
        feedback.hint = Some(match *control {
            Control::Style(n) => {
                let s = &kit.styles[n];
                if active && state.manual_combat && bout.is_some() {
                    if click {
                        input = Some(CombatInput::Strike);
                    }
                    "Queue your next turn".into()
                } else {
                    if click {
                        input = Some(CombatInput::Style {
                            category: kit.id.clone(),
                            style: s.id.clone(),
                        });
                    }
                    format!(
                        "{}  /  Trains {}",
                        s.name,
                        skill(n).map_or("", |t| t.name.as_str())
                    )
                }
            }
            Control::Auto => {
                if click {
                    input = Some(CombatInput::Auto {
                        enabled: state.manual_combat,
                    });
                }
                "Automatically return each turn during a practice bout".into()
            }
            Control::Strike => {
                if click {
                    input = Some(CombatInput::Strike);
                }
                "Queue your next turn".into()
            }
            Control::Special => {
                if click && bout.is_some() && special > 0 {
                    input = Some(CombatInput::Special);
                }
                format!(
                    "+{} damage on your next turn  /  Once per bout",
                    kit.special
                )
            }
            Control::Gear(slot) => {
                if let Some(item) = worn(slot) {
                    if click {
                        remove = Some(item.id.clone());
                    }
                    format!("Remove {}", item.name)
                } else {
                    "Wear an item from your pack".into()
                }
            }
        });
    }
    for (icon, mut art, mut vis) in &mut icons {
        let path = match icon.0 {
            Control::Style(n) => skill(n).and_then(|s| s.icon.as_ref()),
            Control::Gear(slot) => worn(slot).and_then(|s| s.icon.as_ref()),
            Control::Strike => skill(
                kit.styles
                    .iter()
                    .position(|s| s.id == style.id)
                    .unwrap_or(0),
            )
            .and_then(|s| s.icon.as_ref()),
            _ => None,
        };
        if let Some(path) = path {
            if art
                .image
                .path()
                .is_none_or(|p| p.path() != std::path::Path::new(path))
            {
                art.image = assets.load(path.clone());
            }
            vis.set_if_neq(Visibility::Inherited);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
    for (part, mut text) in &mut labels {
        let value = match *part {
            Caption::Equipment => worn(EquipmentSlot::Hands)
                .map_or_else(|| kit.name.clone(), |item| item.name.clone()),
            Caption::Level => format!("Combat level   {}", state.combat_level()),
            Caption::Category => format!("Category   /   {}", kit.name),
            Caption::Button(control) => match control {
                Control::Style(n) => {
                    if let Some(s) = skill(n) {
                        format!("{}\n{}", kit.styles[n].name, s.name)
                    } else {
                        continue;
                    }
                }
                Control::Strike => if queued { "Queued" } else { "Strike" }.into(),
                Control::Auto => format!(
                    "Auto retaliate   ({})",
                    if state.manual_combat { "Off" } else { "On" }
                ),
                Control::Special => format!(
                    "Special attack    {}",
                    if charged {
                        "Ready!"
                    } else if special > 0 {
                        "100%"
                    } else {
                        "0%"
                    }
                ),
                Control::Gear(slot) => format!(
                    "{slot:?}\n{}",
                    worn(slot).map_or("Empty", |i| i.name.as_str())
                ),
            },
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let Some(input) = input {
        if network.connected {
            network.combat(input);
        } else {
            let GameSession {
                work, state, actor, ..
            } = &mut *session;
            crate::actions::combat_input(&db.game, state, work, *actor, input);
        }
    }
    if let Some(id) = remove {
        if network.connected {
            network.set_worn(id, false);
        } else {
            session.state.set_worn(&db.game, &id, false);
        }
    }
}
