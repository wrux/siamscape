//! The spellbook reads the costs, outputs and timings from the same actions as the server.
use super::*;
use crate::{
    content::GameAction,
    game::{MoveTarget, PendingInteraction},
    pointer::{Choice, Menu},
};

mod list;
use crate::protocol::SpellKind;
use list::{Book, Method};

#[derive(Component, Clone, Copy)]
pub(super) enum Filter {
    Kind(SpellKind),
    Ready,
}

#[derive(Component)]
pub(super) struct Spell {
    method: Method,
    supplies: Vec<(String, Choice)>,
}
#[derive(Component)]
pub(super) struct SpellIcon;
#[derive(Component)]
pub(super) struct Heading;
#[derive(Component)]
pub(super) enum Line {
    Title,
    Result,
    Cost,
    Status,
}

// Resolve once when building the book. The map pin follows changing pack
// contents through the same recipe chain that the workshop guide uses.
fn supply_links(db: &ContentDatabase, method: Method) -> Vec<(String, Choice)> {
    let Method::Utility(index) = method else {
        return vec![];
    };
    let mut links = vec![];
    for action in &db.game.interactions[index].actions {
        let GameAction::ConsumeItem { item_id, .. } = action else {
            continue;
        };
        let Some(supply) = db
            .game
            .workshop_routes
            .iter()
            .flatten()
            .find(|s| &s.item == item_id && !s.needs.is_empty())
        else {
            continue;
        };
        let Some(station) = db.world.objects.iter().position(|o| o.id == supply.at) else {
            continue;
        };
        let Some(recipe) = db.game.producer(&db.world.objects[station], supply) else {
            continue;
        };
        if let Some(item) = db.game.items.iter().find(|i| &i.id == item_id) {
            links.push((
                format!("Make {}  /  Map", item.name),
                Choice::MapSupply(station, recipe),
            ));
        }
    }
    links
}

pub(super) fn setup(
    commands: &mut Commands,
    pane: Entity,
    db: &ContentDatabase,
    assets: &AssetServer,
) {
    commands.entity(pane).with_children(|p| {
        p.spawn((
            Heading,
            RelativeCursorPosition::default(),
            Node {
                height: px(21),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            lettering(assets, "", 19., GOLD, true),
            TextLayout::justify(Justify::Center),
        ));
        p.spawn(Node {
            height: px(28),
            column_gap: px(4),
            ..default()
        })
        .with_children(|row| {
            for (filter, name, width) in [
                (Filter::Kind(SpellKind::All), "All", 45.),
                (Filter::Kind(SpellKind::Combat), "Combat", 76.),
                (Filter::Kind(SpellKind::Utility), "Utility", 69.),
                (Filter::Ready, "Ready", 76.),
            ] {
                row.spawn((
                    filter,
                    RelativeCursorPosition::default(),
                    ImageNode::new(assets.load("ui/hud-tab.png"))
                        .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                    Node {
                        width: px(width),
                        height: px(28),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![lettering(assets, name, 16., GOLD, true)],
                ));
            }
        });
        p.spawn(Node {
            display: Display::Grid,
            height: px(164),
            grid_template_columns: RepeatedGridTrack::px(3, 90.),
            align_content: AlignContent::Center,
            row_gap: px(4),
            column_gap: px(4),
            ..default()
        })
        .with_children(|grid| {
            let combat = db
                .game
                .combat_spells
                .iter()
                .enumerate()
                .map(|(i, s)| (Method::Battle(i), &s.name, &s.icon, s.level));
            let utility = db
                .game
                .interactions
                .iter()
                .enumerate()
                .filter_map(|(i, d)| {
                    Some((
                        Method::Utility(i),
                        &d.prompt,
                        d.spell_icon.as_ref()?,
                        d.requirement.as_ref()?.1,
                    ))
                });
            for (method, name, path, level) in combat.chain(utility) {
                grid.spawn((
                    Spell {
                        method,
                        supplies: supply_links(db, method),
                    },
                    RelativeCursorPosition::default(),
                    ImageNode::new(assets.load("ui/hud-tab.png"))
                        .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![
                        (
                            SpellIcon,
                            ImageNode::new(assets.load(path.clone())),
                            Node {
                                width: px(30),
                                height: px(30),
                                ..default()
                            }
                        ),
                        (
                            lettering(
                                assets,
                                name,
                                14.,
                                if matches!(method, Method::Battle(_)) {
                                    GOLD
                                } else {
                                    CREAM
                                },
                                true
                            ),
                            bevy::text::LineHeight::Px(16.)
                        ),
                        (
                            lettering(assets, &level.to_string(), 14., GOLD, true),
                            Node {
                                position_type: PositionType::Absolute,
                                top: px(3),
                                left: px(6),
                                ..default()
                            }
                        )
                    ],
                ));
            }
        });
        p.spawn((
            Node {
                height: px(21),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.065, 0.04)),
            children![(Line::Title, lettering(assets, "", 17., GOLD, true))],
        ));
        for (part, color) in [
            (Line::Result, CREAM),
            (Line::Cost, CREAM),
            (Line::Status, GOLD),
        ] {
            p.spawn((
                part,
                lettering(assets, "", 15., color, true),
                TextLayout::justify(Justify::Center),
                bevy::text::LineHeight::Px(16.),
            ));
        }
    });
}

pub(crate) fn cast(
    session: &mut GameSession,
    db: &ContentDatabase,
    client: &NetworkClient,
    target: &mut MoveTarget,
    pending: &mut PendingInteraction,
    id: &str,
    repeat: bool,
) {
    if client.connected {
        client.cast(id.to_owned(), repeat);
    } else if !crate::actions::begin_spell(
        &db.game,
        &mut session.work,
        session.actor,
        &session.state,
        id,
        repeat,
    ) {
        return;
    }
    target.set(None);
    pending.0 = None;
}

pub(super) fn update(
    (page, wheel): (Res<Page>, Res<super::wheel::Wheel>),
    db: Res<ContentDatabase>,
    trim: Res<Trim>,
    mut session: ResMut<GameSession>,
    client: Res<NetworkClient>,
    mut menu: ResMut<Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    (mut commands, window, scale): (Commands, Single<&Window>, Res<UiScale>),
    (mut target, mut pending): (ResMut<MoveTarget>, ResMut<PendingInteraction>),
    mut book: Local<Book>,
    mut filters: Query<(&Filter, &RelativeCursorPosition, &mut ImageNode), Without<Spell>>,
    heading: Single<(&mut Text, &RelativeCursorPosition), With<Heading>>,
    mut tiles: Query<(&Spell, &RelativeCursorPosition, &mut Node, &mut ImageNode)>,
    mut icons: Query<&mut Node, (With<SpellIcon>, Without<Spell>)>,
    mut lines: Query<(&Line, &mut Text), Without<Heading>>,
) {
    if *page != Page::Spells {
        return;
    }
    let mut interactive = menu.root.is_none() && !menu.consumed;
    let hud = session.state.tab_hud;
    for (filter, cursor, mut image) in &mut filters {
        let active = match filter {
            Filter::Kind(kind) => hud.spells == *kind,
            Filter::Ready => hud.ready_only,
        };
        let over = interactive && cursor.cursor_over();
        trim.paint(&mut image, active, over);
        if over {
            feedback.interactive = true;
            if mouse.just_pressed(MouseButton::Left) {
                let mut next = hud;
                match filter {
                    Filter::Kind(kind) => next.spells = *kind,
                    Filter::Ready => next.ready_only = !next.ready_only,
                }
                if next != hud {
                    client.set_tab_hud(&mut session.state, next);
                }
                interactive = false;
            }
        }
    }
    let state = &session.state;
    // Cursor rectangles still describe the old grid until the next layout pass.
    if book.refresh(&db.game, state) {
        interactive = false;
    }
    let level = state.magic_level();
    let selected = state.autocast(&db.game);
    let mut autocast = None;
    let busy = session
        .work
        .iter()
        .find(|w| w.owner == Some(session.actor) || w.gathering_for(session.actor));
    let pages = book.pages();
    let (mut title, header) = heading.into_inner();
    let count = book.visible.len();
    let mut heading = format!(
        "Magic {level}    /    {count} {}",
        if count == 1 { "spell" } else { "spells" }
    );
    if pages > 1 {
        if interactive && wheel.spells != 0 {
            book.page = book.page.saturating_add_signed(wheel.spells).min(pages - 1);
            book.last = None;
            interactive = false;
        }
        if interactive && header.cursor_over() {
            feedback.interactive = true;
            if mouse.just_pressed(MouseButton::Left) {
                book.next();
                interactive = false;
            }
        }
        heading.push_str(&format!("     {} / {pages}  >", book.page + 1));
    }
    if title.0 != heading {
        title.0 = heading;
    }
    let (height, icon_size) = match book.current().len() {
        0..=3 => (112, 60),
        4..=6 => (80, 46),
        _ => (52, 30),
    };
    for mut icon in &mut icons {
        if icon.width != px(icon_size) {
            icon.width = px(icon_size);
            icon.height = px(icon_size);
        }
    }
    let mut clicked = None;
    let mut hover = None;
    for (tile, cursor, mut node, mut image) in &mut tiles {
        let display = if book.current().contains(&tile.method) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if display == Display::None {
            continue;
        }
        if node.height != px(height) {
            node.height = px(height);
        }
        let over = interactive && cursor.cursor_over();
        let ready = tile.method.ready(&db.game, state);
        let active = match tile.method {
            Method::Battle(i) => selected.is_some_and(|a| a.id == db.game.combat_spells[i].id),
            Method::Utility(i) => {
                busy.is_some_and(|w| w.interaction_id == db.game.interactions[i].id)
            }
        };
        trim.paint(&mut image, active, over);
        let tint = if ready || active || over {
            Color::WHITE
        } else {
            Color::srgb(0.39, 0.39, 0.39)
        };
        if image.color != tint {
            image.color = tint;
        }
        if over {
            hover = Some(tile.method);
            let can_cast = ready && busy.is_none();
            feedback.interactive = can_cast || !tile.supplies.is_empty();
            if let Method::Battle(i) = tile.method {
                if can_cast && mouse.just_pressed(MouseButton::Left) {
                    autocast = Some(crate::protocol::CombatInput::Autocast {
                        spell: (!active).then(|| db.game.combat_spells[i].id.clone()),
                    });
                }
                continue;
            }
            let Method::Utility(i) = tile.method else {
                continue;
            };
            let d = &db.game.interactions[i];
            if feedback.interactive
                && mouse.just_pressed(MouseButton::Right)
                && let Some(point) = feedback.position(&window)
            {
                let mut choices = Vec::new();
                if can_cast {
                    choices.push(("Cast once".into(), Choice::Cast(d.id.clone(), false)));
                    let count = d.repeat_count(&state.inventory);
                    if count > 1 {
                        choices.push((format!("Cast {count}"), Choice::Cast(d.id.clone(), true)));
                    }
                }
                choices.extend(tile.supplies.iter().cloned());
                choices.push(("Cancel".into(), Choice::Cancel));
                menu.origin = point;
                menu.open(
                    &mut commands,
                    window.size() / scale.0,
                    point / scale.0,
                    &d.prompt,
                    choices,
                );
            } else if can_cast && mouse.just_pressed(MouseButton::Left) {
                clicked = Some(&d.id);
            }
        }
    }
    if hover.is_some() {
        book.last = hover;
    }
    let current = book.current();
    let active = current.iter().copied().find(|method| match *method {
        Method::Utility(i) => busy.is_some_and(|w| w.interaction_id == db.game.interactions[i].id),
        Method::Battle(i) => {
            busy.is_none_or(|w| !w.casting_for(session.actor))
                && selected.is_some_and(|a| a.id == db.game.combat_spells[i].id)
        }
    });
    let Some(method) = hover
        .or(active)
        .or(book.last)
        .or_else(|| current.first().copied())
    else {
        for (line, mut text) in &mut lines {
            let value = match line {
                Line::Title => "No matching spells",
                Line::Result => "Check your Magic level and supplies.",
                Line::Cost => "",
                Line::Status => {
                    if hud.ready_only {
                        "Turn off Ready to see requirements."
                    } else {
                        "Choose All to see every spell."
                    }
                }
            };
            if text.0 != value {
                text.0 = value.into();
            }
        }
        return;
    };
    let index = match method {
        Method::Battle(i) => {
            let spell = &db.game.combat_spells[i];
            let active = selected.is_some_and(|a| a.id == spell.id);
            let status = if level < spell.level {
                format!("Requires level {} Magic", spell.level)
            } else if busy.is_some() {
                "Finish your current action first".into()
            } else if active {
                "Click to return to melee".into()
            } else {
                "Click to autocast in trainer bouts".into()
            };
            for (line, mut text) in &mut lines {
                let value = match line {
                    Line::Title => format!(
                        "{}    /    {}",
                        spell.name,
                        if active { "Autocast" } else { "Combat" }
                    ),
                    Line::Result => format!(
                        "Power {}    ·    +{} Guard",
                        spell.power_at(level),
                        spell.guard
                    ),
                    Line::Cost => "Each hit trains Magic and Hitpoints".into(),
                    Line::Status => status.clone(),
                };
                if text.0 != value {
                    text.0 = value;
                }
            }
            if let Some(input) = autocast {
                if client.connected {
                    client.combat(input);
                } else {
                    let GameSession {
                        state, work, actor, ..
                    } = &mut *session;
                    crate::actions::combat_input(&db.game, state, work, *actor, input);
                }
            }
            return;
        }
        Method::Utility(i) => i,
    };
    let d = &db.game.interactions[index];
    let name = |id: &str| {
        db.game
            .items
            .iter()
            .find(|i| i.id == id)
            .map_or("?", |i| i.name.as_str())
    };
    let mut cost = vec![];
    let mut result = String::new();
    let mut xp = 0;
    for action in &d.actions {
        match action {
            GameAction::ConsumeItem { item_id, amount } => cost.push(format!(
                "{}  {}/{}",
                name(item_id),
                state.inventory.get(item_id).copied().unwrap_or_default(),
                amount
            )),
            GameAction::GiveItem { item_id, amount } => {
                result = format!("{} x{amount}", name(item_id))
            }
            GameAction::GrantExperience { skill_id, amount } if skill_id == "sak_yant" => {
                xp += amount
            }
            _ => {}
        }
    }
    let has_links = tiles
        .iter()
        .any(|(tile, ..)| tile.method == method && !tile.supplies.is_empty());
    let status = if let Some(w) = busy {
        if w.casting_for(session.actor) {
            format!("Casting   {:.1}s   /   Esc to stop", w.remaining)
        } else {
            "Finish your current action first".into()
        }
    } else if let Some((_, n)) = &d.requirement
        && level < *n
    {
        if has_links {
            format!("Magic {n} needed · Right-click for map")
        } else {
            format!("Requires level {n} Magic")
        }
    } else if has_links && d.repeat_count(&state.inventory) == 0 {
        "Missing items · Right-click for map".into()
    } else if d.repeat_count(&state.inventory) == 0 {
        "Missing ingredients".into()
    } else {
        "Click to cast   /   Right-click for quantity".into()
    };
    for (line, mut text) in &mut lines {
        let value = match line {
            Line::Title => format!("{}    /    +{xp} Magic XP", d.prompt),
            Line::Result => format!(
                "Creates {result}   ·   {:.1}s",
                d.duration_ms as f32 / 1000.
            ),
            Line::Cost => cost.join("     "),
            Line::Status => status.clone(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let Some(id) = clicked {
        cast(
            &mut session,
            &db,
            &client,
            &mut target,
            &mut pending,
            id,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spell_supply_pin_follows_tablet_and_stylus_to_the_correct_desk() {
        let db = ContentDatabase {
            game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        for (key, desk) in [("wind", "sun_desk"), ("eclipse", "moon_desk")] {
            let index = db
                .game
                .interactions
                .iter()
                .position(|d| d.id == format!("cast_{key}"))
                .unwrap();
            let links = supply_links(&db, Method::Utility(index));
            let Choice::MapSupply(station, recipe) = links[0].1 else {
                panic!("missing recipe pin")
            };
            assert_eq!(db.world.objects[station].id, desk);
            let mut session = GameSession::default();
            let source = super::super::journal::Source::Recipe(station, recipe);
            for (supply, expected) in [
                ("", "dig_clay"),
                ("red_clay", "fire_tablet"),
                ("blank_tablet", "borrow_seal_stylus"),
                ("seal_stylus", &format!("inscribe_{key}")),
            ] {
                if !supply.is_empty() {
                    session.state.inventory.insert(supply.into(), 1);
                }
                let stop = source.stop(&db, &session, None).unwrap();
                assert_eq!(db.game.interactions[stop.action].id, expected);
            }
        }
    }
}
