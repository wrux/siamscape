use super::*;
use crate::navigation::Stop;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Source {
    Quest(usize),
    Training(usize, usize),
}

impl Source {
    pub(super) fn stop(
        self,
        db: &ContentDatabase,
        session: &GameSession,
        previous: Option<Stop>,
    ) -> Option<Stop> {
        let primary = self.object(db, &session.state)?;
        let action = match self {
            Self::Training(_, action) => action,
            Self::Quest(_) => {
                let id = db.world.objects[primary].interaction.as_ref()?;
                db.game.interactions.iter().position(|a| &a.id == id)?
            }
        };
        let stop = previous
            .filter(|s| s.primary == primary && s.action == action)
            .unwrap_or(Stop {
                primary,
                chosen: primary,
                action,
            });
        Some(stop.resolve(&db.world, &db.game, &session.work, session.actor))
    }

    pub(super) fn object(
        self,
        db: &ContentDatabase,
        state: &crate::protocol::PlayerGameState,
    ) -> Option<usize> {
        match self {
            Self::Training(i, _) => Some(i),
            Self::Quest(i) => {
                let q = db.game.quests.get(i)?;
                let id = q.destination(
                    state.quests.get(&q.id).map(String::as_str),
                    state.quest_steps.get(&q.id).copied().unwrap_or_default(),
                    &state.inventory,
                )?;
                db.world.objects.iter().position(|o| o.id == id)
            }
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct Tracking {
    pub station: Option<Stop>,
    pub(super) source: Option<Source>,
    pub radius: f32,
    pub point: Option<Vec2>,
    pub name: String,
}

impl Tracking {
    pub(crate) fn pin_training(&mut self, stop: Stop) {
        self.source = Some(Source::Training(stop.primary, stop.action));
        self.station = Some(stop);
    }

    pub(crate) fn resident<'a>(
        &self,
        db: &'a ContentDatabase,
        state: &crate::protocol::PlayerGameState,
    ) -> Option<&'a str> {
        let obj = db.world.objects.get(self.source?.object(db, state)?)?;
        obj.patrol.as_ref().map(|_| obj.id.as_str())
    }
}

const SIZE: usize = 3;
const SELECTED: Color = Color::srgb(0.39, 0.19, 0.09);

#[derive(Component, Clone, Copy)]
pub(super) enum Entry {
    Previous,
    Next,
    Title(usize),
    Detail,
    Track,
    Walk,
}

fn button(p: &mut ChildSpawnerCommands, entry: Entry, title: &str, assets: &AssetServer) {
    p.spawn((
        entry,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(6), px(3)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.53, 0.36, 0.18)),
        BackgroundColor(INK),
        lettering(
            assets,
            title,
            if matches!(entry, Entry::Track | Entry::Walk) {
                15.
            } else {
                17.
            },
            CREAM,
            true,
        ),
    ));
}
pub(super) fn setup(commands: &mut Commands, pane: Entity, count: usize, assets: &AssetServer) {
    commands.entity(pane).with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|p| {
            p.spawn(lettering(assets, "Quest journal", 20., GOLD, true));
            if count > SIZE {
                button(p, Entry::Previous, "<", assets);
                button(p, Entry::Next, ">", assets);
            }
        });
        for i in 0..count.min(SIZE) {
            button(p, Entry::Title(i), "", assets);
        }
        p.spawn(Node {
            column_gap: px(5),
            ..default()
        })
        .with_children(|row| {
            button(row, Entry::Track, "Track", assets);
            button(row, Entry::Walk, "Walk", assets);
        });
        p.spawn((Entry::Detail, lettering(assets, "", 16., CREAM, false)));
    });
}
pub(super) fn update(
    page: Res<Page>,
    content: Res<ContentDatabase>,
    session: Res<GameSession>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<crate::pointer::Menu>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mut selected: Local<usize>,
    mut tracking: ResMut<Tracking>,
    mut target: ResMut<crate::game::MoveTarget>,
    mut pending: ResMut<crate::game::PendingInteraction>,
    player: Single<&Transform, With<Player>>,
    residents: Query<
        (&crate::world::WorldInteractable, &Transform),
        With<crate::navigation::Patrol>,
    >,
    mut entries: Query<(
        &Entry,
        &mut Text,
        &mut TextColor,
        &mut Node,
        Option<(&RelativeCursorPosition, &mut BackgroundColor)>,
    )>,
) {
    let quests = &content.game.quests;
    let tracking_choice = tracking.station;
    let destination = |source: Source| {
        let station = source.stop(&content, &session, tracking_choice)?;
        let obj = &content.world.objects[station.chosen];
        let point = residents
            .iter()
            .find(|(npc, _)| npc.object_id == obj.id)
            .map_or(Vec3::from_array(obj.position), |(_, t)| t.translation);
        Some((obj, point, station))
    };
    if let Some(source) = tracking.source {
        if let Some((obj, point, station)) = destination(source) {
            tracking.station = Some(station);
            tracking.point = Some(point.xz());
            tracking.radius = obj.collision_radius;
            if tracking.name != obj.name {
                tracking.name.clone_from(&obj.name);
            }
        } else {
            *tracking = default();
        }
    }
    if *page != Page::Quests || quests.is_empty() {
        return;
    }
    let pages = quests.len().div_ceil(SIZE);
    let current = *selected / SIZE;
    if !menu.consumed && menu.root.is_none() {
        for (entry, _, _, _, button) in &entries {
            if !button.is_some_and(|(cursor, _)| cursor.cursor_over()) {
                continue;
            }
            feedback.interactive = true;
            if mouse.just_pressed(MouseButton::Left) {
                *selected = match entry {
                    Entry::Previous => (current + pages - 1) % pages * SIZE,
                    Entry::Next => (current + 1) % pages * SIZE,
                    Entry::Title(i) => (current * SIZE + i).min(quests.len() - 1),
                    Entry::Track | Entry::Walk => {
                        if matches!(entry, Entry::Track)
                            && tracking.source == Some(Source::Quest(*selected))
                        {
                            *tracking = default();
                        } else if let Some((obj, point, station)) =
                            destination(Source::Quest(*selected))
                        {
                            *tracking = Tracking {
                                source: Some(Source::Quest(*selected)),
                                station: Some(station),
                                radius: obj.collision_radius,
                                point: Some(point.xz()),
                                name: obj.name.clone(),
                            };
                            if matches!(entry, Entry::Walk) {
                                pending.0 = None;
                                target.visit(
                                    &content.world,
                                    player.translation.xz(),
                                    point.xz(),
                                    obj.patrol.as_ref().map(|_| obj.id.as_str()),
                                );
                                target.station = Some(station);
                            }
                        }
                        break;
                    }
                    Entry::Detail => continue,
                };
                break;
            }
        }
    }
    let selected_target = destination(Source::Quest(*selected));
    for (entry, mut text, mut color, mut node, button) in &mut entries {
        if matches!(entry, Entry::Track | Entry::Walk) {
            let Some((obj, _, _)) = selected_target else {
                if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            };
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let pinned =
                matches!(entry, Entry::Track) && tracking.source == Some(Source::Quest(*selected));
            let value = if matches!(entry, Entry::Walk) {
                format!("Walk: {}", obj.name)
            } else if pinned {
                "Unpin".into()
            } else {
                "Track".into()
            };
            if text.0 != value {
                text.0 = value;
            }
            if let Some((cursor, mut bg)) = button {
                bg.set_if_neq(BackgroundColor(if cursor.cursor_over() {
                    SELECTED
                } else if pinned {
                    Color::srgb(0.05, 0.34, 0.29)
                } else {
                    INK
                }));
            }
            continue;
        }
        let index = match entry {
            Entry::Title(i) => *selected / SIZE * SIZE + i,
            Entry::Detail => *selected,
            _ => continue,
        };
        let Some(q) = quests.get(index) else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        if node.display == Display::None {
            node.display = Display::Flex;
        }
        let status = session.state.quests.get(&q.id).map(String::as_str);
        let value = if let Some((cursor, mut bg)) = button {
            bg.set_if_neq(BackgroundColor(
                if index == *selected || cursor.cursor_over() {
                    SELECTED
                } else {
                    INK
                },
            ));
            color.set_if_neq(TextColor(match status {
                Some("completed") => Color::srgb(0.72, 0.9, 0.47),
                Some(_) => GOLD,
                None => CREAM,
            }));
            q.name.clone()
        } else {
            match status {
                Some("completed") if let Some(best) = session.state.best_ms.get(&q.id) => format!(
                    "Best {:.2}s   /   Laps {}\n{}",
                    *best as f32 / 1000.,
                    session.state.completions.get(&q.id).copied().unwrap_or(1),
                    q.summary
                ),
                Some("completed") if q.repeatable => format!(
                    "Completions  {}   /   Repeatable\n{}",
                    session.state.completions.get(&q.id).copied().unwrap_or(1),
                    q.summary
                ),
                Some("completed") => "Quest complete".to_string(),
                Some(_) => {
                    let step = session
                        .state
                        .quest_steps
                        .get(&q.id)
                        .copied()
                        .unwrap_or_default();
                    q.steps.get(step).map_or_else(
                        || q.summary.clone(),
                        |s| {
                            format!(
                                "{} / {}   {}\n{}",
                                step + 1,
                                q.steps.len(),
                                s.name,
                                s.description
                            )
                        },
                    )
                }
                None => format!("Not started\n{}", q.summary),
            }
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

// Save stable content IDs. Resolve the current quest step and free training
// station again on login, even when the world definitions have been reordered.
pub(super) fn sync_pin(
    mut previous: Local<(u64, Option<Source>)>,
    mut tracking: ResMut<Tracking>,
    network: Res<crate::network::NetworkClient>,
    session: Res<GameSession>,
    content: Res<ContentDatabase>,
) {
    use crate::protocol::MapPin;
    if !network.connected {
        previous.0 = 0;
        return;
    }
    if previous.0 != session.actor {
        let source =
            session.state.map_pin.as_ref().and_then(|pin| match pin {
                MapPin::Quest(id) => content
                    .game
                    .quests
                    .iter()
                    .position(|q| q.id == *id)
                    .map(Source::Quest),
                MapPin::Training { object, action } => Some(Source::Training(
                    content.world.objects.iter().position(|o| {
                        o.id == *object && content.game.offers(o, action, |_| true)
                    })?,
                    content
                        .game
                        .interactions
                        .iter()
                        .position(|a| a.id == *action)?,
                )),
            });
        *tracking = Tracking {
            source,
            ..default()
        };
    } else if tracking.source != previous.1 {
        network.set_pin(tracking.source.map(|source| match source {
            Source::Quest(i) => MapPin::Quest(content.game.quests[i].id.clone()),
            Source::Training(o, a) => MapPin::Training {
                object: content.world.objects[o].id.clone(),
                action: content.game.interactions[a].id.clone(),
            },
        }));
    }
    *previous = (session.actor, tracking.source);
}
