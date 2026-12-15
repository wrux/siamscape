use super::*;
use crate::{content::EquipmentSlot, protocol::CombatInput};

#[derive(Component, Clone, Copy)]
pub(super) enum Control {
    Style(usize),
    Auto,
    Strike { compact: bool },
    Spell { compact: bool },
    Special,
    Gear(EquipmentSlot),
}

#[derive(Component, Clone, Copy)]
pub(super) enum Caption {
    Equipment,
    Level,
    Category,
    Progress,
    Stats,
    Training,
    Guide,
    Button(Control),
}

#[derive(Component)]
pub(super) struct Icon(Control);

#[derive(Component)]
pub(super) struct TrainingMeter(usize, bool);

fn button(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    control: Control,
    width: f32,
    height: f32,
) {
    let equipment = matches!(control, Control::Gear(_));
    let square = matches!(
        control,
        Control::Style(_) | Control::Spell { compact: false } | Control::Strike { compact: false }
    );
    let auto = matches!(control, Control::Auto);
    let icon = square || equipment || auto;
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
                column_gap: px(if equipment { 2 } else { 5 }),
                ..default()
            },
        ))
        .with_children(|b| {
            if icon {
                b.spawn((
                    Icon(control),
                    if auto {
                        ImageNode::new(assets.load("ui/style-auto.png"))
                    } else {
                        ImageNode::default()
                    },
                    Node {
                        width: px(if square { 42 } else { 30 }),
                        height: px(if square { 42 } else { 30 }),
                        ..default()
                    },
                ));
            }
            if let Control::Gear(slot) = control {
                b.spawn(Node {
                    width: px(106),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|labels| {
                    labels.spawn(lettering(assets, &format!("{slot:?}"), 15., GOLD, true));
                    labels.spawn((
                        Caption::Button(control),
                        lettering(assets, "", 15., CREAM, true),
                        bevy::text::LineHeight::Px(15.),
                        TextLayout::justify(Justify::Center),
                    ));
                });
                return;
            }
            b.spawn((
                Caption::Button(control),
                lettering(
                    assets,
                    "",
                    if square { 18. } else { 16. },
                    if square || auto { GOLD } else { CREAM },
                    true,
                ),
                bevy::text::LineHeight::Px(18.),
                TextLayout::justify(Justify::Center),
            ));
        });
}

pub(super) fn setup(
    commands: &mut Commands,
    assets: &AssetServer,
    fight: Entity,
    gear: Entity,
    portrait: Handle<Image>,
    game: &crate::content::GameDefinitions,
) {
    let center = || Node {
        width: percent(100),
        align_items: AlignItems::Center,
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        ..default()
    };
    commands.entity(fight).with_children(|parent| {
        let mut layout = center();
        layout.row_gap = px(4);
        parent.spawn(layout).with_children(|p| {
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
                button(g, assets, Control::Spell { compact: false }, 124., 72.);
                button(g, assets, Control::Strike { compact: false }, 124., 72.);
            });
            // Full grids move the spell or manual turn action beside Auto.
            p.spawn(Node {
                column_gap: px(5),
                ..default()
            })
            .with_children(|row| {
                button(row, assets, Control::Auto, 253., 46.);
                button(row, assets, Control::Spell { compact: true }, 98., 46.);
                button(row, assets, Control::Strike { compact: true }, 98., 46.);
            });
            button(p, assets, Control::Special, 253., 30.);
            p.spawn((
                Caption::Category,
                lettering(assets, "", 16., GOLD, true),
                bevy::text::LineHeight::Px(16.),
            ));
            p.spawn((
                Node {
                    width: px(253),
                    height: px(26),
                    padding: UiRect::top(px(2)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.035, 0.025, 0.75)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Caption::Progress,
                    lettering(assets, "", 16., CREAM, true),
                    bevy::text::LineHeight::Px(16.),
                ));
                let slots = game
                    .combat
                    .iter()
                    .flat_map(|c| &c.styles)
                    .map(|style| style.skills().count())
                    .max()
                    .unwrap_or(1);
                for i in 0..slots {
                    for track in [true, false] {
                        panel.spawn((
                            TrainingMeter(i, track),
                            Node {
                                position_type: PositionType::Absolute,
                                bottom: px(0),
                                height: px(4),
                                ..default()
                            },
                            BackgroundColor(GOLD),
                        ));
                    }
                }
            });
        });
    });
    commands.entity(gear).with_children(|parent| {
        parent.spawn(center()).with_children(|p| {
            p.spawn((Caption::Level, lettering(assets, "", 20., GOLD, true)));
            p.spawn(Node {
                column_gap: px(6),
                ..default()
            })
            .with_children(|row| {
                portrait::panel(row, portrait);
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                })
                .with_children(|slots| {
                    for slot in [
                        EquipmentSlot::Hands,
                        EquipmentSlot::Back,
                        EquipmentSlot::Waist,
                    ] {
                        button(slots, assets, Control::Gear(slot), 152., 60.);
                    }
                });
            });
            p.spawn((
                Node {
                    width: percent(100),
                    height: px(29),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.09, 0.065, 0.04)),
                children![(Caption::Stats, lettering(assets, "", 17., GOLD, true))],
            ));
            p.spawn((Caption::Training, lettering(assets, "", 16., CREAM, true)));
            p.spawn((
                Caption::Guide,
                lettering(assets, "", 15., GOLD, false),
                TextLayout::justify(Justify::Center),
            ));
        });
    });
}

pub(super) fn update(
    mut page: ResMut<Page>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    trim: Res<Trim>,
    mut session: ResMut<GameSession>,
    network: Res<NetworkClient>,
    mut menu: ResMut<crate::pointer::Menu>,
    mut commands: Commands,
    window: Single<&Window>,
    scale: Res<UiScale>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mut buttons: Query<(&Control, &RelativeCursorPosition, &mut Node, &mut ImageNode)>,
    mut labels: Query<(&Caption, &mut Text)>,
    mut meters: Query<(&TrainingMeter, &mut Node, &mut BackgroundColor), Without<Control>>,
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
    let spell = state.autocast(&db.game);
    let special = bout.map_or(kit.special, |b| b.special);
    let charged = bout.map_or(state.opening_special, |b| b.charged);
    let queued = bout.is_some_and(|b| b.queued);
    let full = kit.styles.len() == 4;
    let show_spell = !db.game.combat_spells.is_empty() && (spell.is_some() || bout.is_none());
    let show_strike = spell.is_none() && state.manual_combat && bout.is_some();
    let compact_action = full && (show_spell || show_strike);
    let training = |s: &crate::content::Style| {
        s.skills()
            .filter_map(|id| db.game.skills.iter().find(|skill| skill.id == id))
            .map(|skill| skill.name.as_str())
            .collect::<Vec<_>>()
            .join(" / ")
    };
    let mut preview = None;
    let mut input = None;
    let mut change = None;
    let mut guide = None;
    for (control, cursor, mut node, mut image) in &mut buttons {
        if matches!(control, Control::Gear(_)) != (*page == Page::Gear) {
            continue;
        }
        let show = match control {
            Control::Style(n) => *n < kit.styles.len(),
            Control::Spell { compact } => *compact == full && show_spell,
            Control::Strike { compact } => *compact == full && show_strike,
            Control::Auto => {
                let width = px(if compact_action { 150. } else { 253. });
                if node.width != width {
                    node.width = width;
                }
                true
            }
            Control::Special => spell.is_none() && kit.special > 0,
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
            Control::Style(n) => spell.is_none() && kit.styles[*n].id == style.id,
            Control::Spell { .. } => spell.is_some(),
            Control::Auto => !state.manual_combat,
            Control::Strike { .. } => queued,
            Control::Special => charged,
            Control::Gear(_) => false,
        };
        let over = cursor.cursor_over() && menu.root.is_none() && !menu.consumed;
        let surface = match control {
            Control::Style(_) | Control::Spell { .. } | Control::Strike { .. }
                if !over && !active =>
            {
                Some("ui/hud-stone.png")
            }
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
        if let Control::Style(n) = *control
            && mouse.just_pressed(MouseButton::Right)
            && let Some(point) = window.cursor_position()
        {
            use crate::pointer::Choice;
            let entry = &kit.styles[n];
            let mut choices = Vec::new();
            for id in entry.skills() {
                if let Some((index, skill)) =
                    db.game.skills.iter().enumerate().find(|(_, s)| s.id == id)
                {
                    let xp = state.skill_xp.get(id).copied().unwrap_or_default();
                    let (level, left) = level_progress(xp);
                    let next = left.map_or_else(
                        || "Max".into(),
                        |v| format!("{} XP left", super::guide::number(v)),
                    );
                    choices.push((
                        format!("{} {}   /   {next}", skill.name, level),
                        Choice::SkillGuide(index, super::guide::GuideTab::Training),
                    ));
                }
            }
            choices.push(("Cancel".into(), Choice::Cancel));
            menu.origin = point;
            menu.open(
                &mut commands,
                window.size() / scale.0,
                point / scale.0,
                &format!("{} training guides", entry.name),
                choices,
            );
            menu.consumed = true;
            continue;
        }
        feedback.hint = Some(match *control {
            Control::Spell { .. } => {
                if bout.is_some() && state.manual_combat {
                    if click {
                        input = Some(CombatInput::Strike);
                    }
                    "Queue the next cast".into()
                } else {
                    if click {
                        *page = Page::Spells;
                    }
                    format!(
                        "Choose a combat spell [{}]",
                        Page::Spells.digit(&state.tab_hud)
                    )
                }
            }
            Control::Style(_) if spell.is_some() && bout.is_some() => {
                feedback.interactive = false;
                "Change styles after this bout".into()
            }
            Control::Style(n) => {
                let s = &kit.styles[n];
                preview = Some(s);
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
                        "{}  /  Trains {}\nRight-click for skill guides",
                        s.name,
                        training(s)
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
            Control::Strike { .. } => {
                if click {
                    input = Some(CombatInput::Strike);
                }
                "Queue your next turn".into()
            }
            Control::Special => {
                feedback.interactive = special > 0;
                if click && special > 0 {
                    input = Some(if bout.is_some() {
                        CombatInput::Special
                    } else {
                        CombatInput::OpeningSpecial { enabled: !charged }
                    });
                }
                if special == 0 {
                    "Special spent this bout".into()
                } else {
                    let when = if bout.is_some() {
                        "next turn"
                    } else {
                        "next bout's opening turn"
                    };
                    let verb = if charged { "Cancel" } else { "Queue" };
                    format!("{verb} +{special} damage\nOn your {when}")
                }
            }
            Control::Gear(slot) => {
                use crate::pointer::Choice;
                let current = worn(slot);
                let (options, missing): (Vec<_>, Vec<_>) = db
                    .game
                    .items
                    .iter()
                    .filter(|item| {
                        item.equipment.as_ref().is_some_and(|e| e.slot == slot)
                            && !state.worn.contains(&item.id)
                    })
                    .partition(|item| state.inventory.get(&item.id).is_some_and(|n| *n > 0));
                let first = options.first().copied();
                let action = current.or(first);
                let picking = current.is_none() && options.len() > 1;
                let can_find = !missing.is_empty();
                if (action.is_some() || can_find)
                    && (mouse.just_pressed(MouseButton::Right)
                        || click && (picking || action.is_none()))
                    && let Some(point) = window.cursor_position()
                {
                    let mut choices = vec![];
                    if let Some(item) = current {
                        choices.push((
                            format!("Remove {}", item.name),
                            Choice::SetWorn(item.id.clone(), false),
                        ));
                    }
                    for item in options {
                        choices.push((
                            format!("Wear {}", item.name),
                            Choice::SetWorn(item.id.clone(), true),
                        ));
                    }
                    for item in missing {
                        let stored = state.storage.get(&item.id).copied().unwrap_or_default();
                        let label = if stored > 0 {
                            format!("{}  /  Chest x{stored}", item.name)
                        } else {
                            format!("Find {}", item.name)
                        };
                        choices.push((label, Choice::Collection(item.id.clone())));
                    }
                    if let Some(item) = current {
                        choices
                            .push(("Collection log".into(), Choice::Collection(item.id.clone())));
                        choices.push(("Examine".into(), Choice::Examine(item.description.clone())));
                    }
                    choices.push(("Cancel".into(), Choice::Cancel));
                    menu.origin = point;
                    menu.open(
                        &mut commands,
                        window.size() / scale.0,
                        point / scale.0,
                        &format!("{slot:?}"),
                        choices,
                    );
                } else if click && let Some(item) = action {
                    change = Some((item.id.clone(), current.is_none()));
                }
                if let Some(item) = action {
                    let guard = item.equipment.as_ref().map_or(0, |e| e.guard);
                    let (verb, sign) = if current.is_some() {
                        ("Remove", "-")
                    } else {
                        ("Wear", "+")
                    };
                    let bonus = if guard > 0 {
                        format!("   ({sign}{guard} Guard)")
                    } else {
                        String::new()
                    };
                    let hint = if picking {
                        format!("Choose {slot:?} equipment")
                    } else {
                        format!("{verb} {}{bonus}", item.name)
                    };
                    guide = Some(hint.clone());
                    hint
                } else if can_find {
                    let hint = format!("Find equipment  /  {slot:?}");
                    guide = Some(hint.clone());
                    hint
                } else {
                    feedback.interactive = false;
                    format!("No equipment for {slot:?} in inventory")
                }
            }
        });
    }
    for (icon, mut art, mut vis) in &mut icons {
        let path = match icon.0 {
            Control::Auto => continue,
            Control::Style(n) if kit.styles.get(n).is_some_and(|s| s.icon.is_some()) => {
                kit.styles[n].icon.as_ref()
            }
            Control::Style(n) if kit.styles.get(n).is_some_and(|s| !s.share_with.is_empty()) => {
                if art
                    .image
                    .path()
                    .is_none_or(|p| p.path() != std::path::Path::new("ui/skills.png"))
                {
                    art.image = assets.load("ui/skills.png");
                }
                vis.set_if_neq(Visibility::Inherited);
                continue;
            }
            Control::Style(n) => skill(n).and_then(|s| s.icon.as_ref()),
            Control::Gear(slot) => worn(slot).and_then(|s| s.icon.as_ref()),
            Control::Spell { .. } => spell.map(|s| &s.icon).or_else(|| {
                db.game
                    .skills
                    .iter()
                    .find(|s| s.id == "sak_yant")?
                    .icon
                    .as_ref()
            }),
            Control::Strike { .. } if style.icon.is_some() => style.icon.as_ref(),
            Control::Strike { .. } => skill(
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
    if *page == Page::Combat {
        let shown = preview.unwrap_or(style);
        let magic = spell.is_some() && preview.is_none();
        let count = if magic { 1 } else { shown.skills().count() };
        for (meter, mut node, mut color) in &mut meters {
            let i = meter.0;
            let id = if magic {
                (i == 0).then_some("sak_yant")
            } else {
                shown.skills().nth(i)
            };
            let Some(id) = id else {
                if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            };
            let xp = state.skill_xp.get(id).copied().unwrap_or_default();
            let fraction = super::guide::percent_complete(xp) / 100.;
            let slot = 253. / count as f32;
            let left = px(slot * i as f32);
            let width =
                px((slot - if count > 1 { 3. } else { 0. }) * if meter.1 { 1. } else { fraction });
            if node.left != left || node.width != width || node.display != Display::Flex {
                node.left = left;
                node.width = width;
                node.display = Display::Flex;
            }
            let tint = if meter.1 {
                Color::srgb(0.29, 0.21, 0.14)
            } else if fraction == 1. {
                GOLD
            } else {
                Color::srgb(0.34, 0.84, 0.68)
            };
            color.set_if_neq(BackgroundColor(tint));
        }
    }
    for (part, mut text) in &mut labels {
        let value = match *part {
            Caption::Equipment if spell.is_some() => "Magic   /   Autocast".into(),
            Caption::Equipment => worn(EquipmentSlot::Hands)
                .map_or_else(|| kit.name.clone(), |item| item.name.clone()),
            Caption::Level => format!("Combat level   {}", state.combat_level()),
            Caption::Progress => {
                let shown = preview.unwrap_or(style);
                let magic = spell.is_some() && preview.is_none();
                if !magic && !shown.share_with.is_empty() {
                    training(shown)
                } else {
                    let id = if magic { "sak_yant" } else { &shown.skill };
                    let name = db
                        .game
                        .skills
                        .iter()
                        .find(|s| s.id == id)
                        .map_or(id, |s| s.name.as_str());
                    let (level, left) =
                        level_progress(state.skill_xp.get(id).copied().unwrap_or_default());
                    match left {
                        Some(xp) => format!(
                            "{name}  {level}    /    {} XP to {}",
                            super::guide::number(xp),
                            level + 1
                        ),
                        None => format!("{name}  {level}    /    Max level"),
                    }
                }
            }
            Caption::Stats => {
                let (power, guard) = crate::actions::bout_stats(state, &db.game);
                let (hp, _) = crate::actions::bout_capacity(state);
                format!("Power  {power}      Guard  {guard}      HP  {hp}")
            }
            Caption::Training if spell.is_some() => format!(
                "{}   /   Trains Magic",
                spell.map_or("", |s| s.name.as_str())
            ),
            Caption::Training if !style.share_with.is_empty() => training(style),
            Caption::Training => format!("{}   /   Trains {}", style.name, training(style)),
            Caption::Guide => guide.clone().unwrap_or_else(|| {
                if let Some(b) = bout {
                    format!(
                        "This bout   Power {}   Guard {}\nGear changes apply next bout",
                        b.power, b.guard
                    )
                } else {
                    "Click character to rotate\nRight-click a slot for gear options".into()
                }
            }),
            Caption::Category if let Some(spell) = spell => format!(
                "{}   /   Power {}",
                spell.name,
                crate::actions::bout_stats(state, &db.game).0
            ),
            Caption::Category => format!("Category   /   {}", kit.name),
            Caption::Button(control) => match control {
                Control::Style(n) => {
                    let Some(entry) = kit.styles.get(n) else {
                        continue;
                    };
                    entry.name.clone()
                }
                Control::Spell { compact: true } => match spell {
                    Some(_) if state.manual_combat && bout.is_some() => {
                        if queued { "Queued" } else { "Cast" }.into()
                    }
                    Some(_) => "Autocast".into(),
                    None => "Spellbook".into(),
                },
                Control::Spell { compact: false } => match spell {
                    Some(_) if state.manual_combat && bout.is_some() => {
                        if queued { "Queued" } else { "Cast" }.into()
                    }
                    Some(s) => s.name.clone(),
                    None => "Spellbook".into(),
                },
                Control::Strike { .. } => if queued { "Queued" } else { "Strike" }.into(),
                Control::Auto => format!(
                    "Auto retaliate\n({})",
                    if state.manual_combat { "Off" } else { "On" }
                ),
                Control::Special => format!(
                    "Special attack    {}",
                    if charged {
                        "Queued"
                    } else if special > 0 {
                        "100%"
                    } else {
                        "0%"
                    }
                ),
                Control::Gear(slot) => worn(slot).map_or("Empty", |i| i.name.as_str()).into(),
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
    if let Some((id, wear)) = change {
        if network.connected {
            network.set_worn(id, wear);
        } else {
            session.state.set_worn(&db.game, &id, wear);
        }
    }
}
