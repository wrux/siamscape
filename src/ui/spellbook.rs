//! The spellbook reads the costs, outputs and timings from the same actions as the server.
use super::*;
use crate::{
    content::GameAction,
    game::{MoveTarget, PendingInteraction},
    pointer::{Choice, Menu},
};

const PER_PAGE: usize = 6;

#[derive(Component)]
pub(super) struct Spell {
    method: usize,
    page: usize,
}
#[derive(Component)]
pub(super) struct Heading;
#[derive(Component)]
pub(super) enum Line {
    Title,
    Result,
    Cost,
    Status,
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
                height: px(29),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            lettering(assets, "", 19., GOLD, true),
            TextLayout::justify(Justify::Center),
        ));
        p.spawn(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::px(3, 90.),
            grid_auto_rows: vec![GridTrack::px(78.)],
            row_gap: px(4),
            column_gap: px(4),
            ..default()
        })
        .with_children(|grid| {
            let spells = db
                .game
                .interactions
                .iter()
                .enumerate()
                .filter_map(|(i, d)| Some((i, d, d.spell_icon.as_ref()?)));
            for (n, (method, d, path)) in spells.enumerate() {
                let level = d.requirement.as_ref().map_or(1, |(_, n)| *n);
                grid.spawn((
                    Spell {
                        method,
                        page: n / PER_PAGE,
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
                            ImageNode::new(assets.load(path.clone())),
                            Node {
                                width: px(34),
                                height: px(34),
                                ..default()
                            }
                        ),
                        (
                            lettering(assets, &d.prompt, 15., CREAM, true),
                            bevy::text::LineHeight::Px(16.)
                        ),
                        (
                            lettering(assets, &format!("Lvl {level}"), 14., GOLD, true),
                            bevy::text::LineHeight::Px(15.)
                        )
                    ],
                ));
            }
        });
        p.spawn((
            Node {
                height: px(29),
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
    page: Res<Page>,
    db: Res<ContentDatabase>,
    trim: Res<Trim>,
    mut session: ResMut<GameSession>,
    client: Res<NetworkClient>,
    mut menu: ResMut<Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    (mut commands, window, scale): (Commands, Single<&Window>, Res<UiScale>),
    (mut target, mut pending): (ResMut<MoveTarget>, ResMut<PendingInteraction>),
    (mut book, mut last): (Local<usize>, Local<Option<usize>>),
    heading: Single<(&mut Text, &RelativeCursorPosition), With<Heading>>,
    mut tiles: Query<(&Spell, &RelativeCursorPosition, &mut Node, &mut ImageNode)>,
    mut lines: Query<(&Line, &mut Text), Without<Heading>>,
) {
    if *page != Page::Spells {
        return;
    }
    let state = &session.state;
    let level = level_progress(state.skill_xp.get("sak_yant").copied().unwrap_or_default()).0;
    let busy = session
        .work
        .iter()
        .find(|w| w.owner == Some(session.actor) || w.gathering_for(session.actor));
    let pages = tiles.iter().count().div_ceil(PER_PAGE);
    let (mut title, header) = heading.into_inner();
    let interactive = menu.root.is_none() && !menu.consumed;
    let mut heading = format!("Spellbook    /    Magic {level}");
    if pages > 1 {
        if interactive && header.cursor_over() {
            feedback.interactive = true;
            if mouse.just_pressed(MouseButton::Left) {
                *book = (*book + 1) % pages;
                *last = None;
            }
        }
        heading.push_str(&format!("     {} / {pages}  >", *book + 1));
    }
    if title.0 != heading {
        title.0 = heading;
    }
    let mut clicked = None;
    let mut hover = None;
    for (tile, cursor, mut node, mut image) in &mut tiles {
        let display = if tile.page == *book {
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
        let d = &db.game.interactions[tile.method];
        let count = d.repeat_count(&state.inventory);
        let ready = count > 0 && d.requirement.as_ref().is_none_or(|(_, n)| level >= *n);
        let over = interactive && cursor.cursor_over();
        let active = busy.is_some_and(|w| w.interaction_id == d.id);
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
            feedback.interactive = ready && busy.is_none();
            if feedback.interactive {
                if mouse.just_pressed(MouseButton::Right)
                    && let Some(point) = window.cursor_position()
                {
                    let mut choices = vec![("Cast once".into(), Choice::Cast(d.id.clone(), false))];
                    if count > 1 {
                        choices.push((format!("Cast {count}"), Choice::Cast(d.id.clone(), true)));
                    }
                    choices.push(("Cancel".into(), Choice::Cancel));
                    menu.origin = point;
                    menu.open(
                        &mut commands,
                        window.size() / scale.0,
                        point / scale.0,
                        &d.prompt,
                        choices,
                    );
                } else if mouse.just_pressed(MouseButton::Left) {
                    clicked = Some(&d.id);
                }
            }
        }
    }
    if hover.is_some() {
        *last = hover;
    }
    let Some(index) = hover
        .or_else(|| {
            busy.and_then(|w| {
                db.game
                    .interactions
                    .iter()
                    .position(|d| d.id == w.interaction_id && d.spell_icon.is_some())
            })
        })
        .or(*last)
        .or_else(|| {
            tiles
                .iter()
                .filter(|(t, ..)| t.page == *book)
                .map(|(t, ..)| t.method)
                .min()
        })
    else {
        return;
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
    let status = if let Some(w) = busy {
        if w.casting_for(session.actor) {
            format!("Casting   {:.1}s   /   Esc to stop", w.remaining)
        } else {
            "Finish your current action first".into()
        }
    } else if let Some((_, n)) = &d.requirement
        && level < *n
    {
        format!("Requires level {n} Magic")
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
