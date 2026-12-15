use super::*;
#[derive(Resource, Default)]
pub(super) struct Tracking {
    quest: Option<usize>,
    pub point: Option<Vec2>,
    pub name: String,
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

fn button(p: &mut ChildSpawnerCommands, entry: Entry, title: &str) {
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
        label(
            title,
            if matches!(entry, Entry::Track | Entry::Walk) {
                13.
            } else {
                15.
            },
            CREAM,
        ),
    ));
}
pub(super) fn setup(commands: &mut Commands, pane: Entity, count: usize) {
    commands.entity(pane).with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|p| {
            p.spawn(label("Quest journal", 17., GOLD));
            if count > SIZE {
                button(p, Entry::Previous, "<");
                button(p, Entry::Next, ">");
            }
        });
        for i in 0..count.min(SIZE) {
            button(p, Entry::Title(i), "");
        }
        p.spawn(Node {
            column_gap: px(5),
            ..default()
        })
        .with_children(|row| {
            button(row, Entry::Track, "Track");
            button(row, Entry::Walk, "Walk");
        });
        p.spawn((Entry::Detail, label("", 13., CREAM)));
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
    let state = &session.state;
    let destination = |index: usize| {
        let q = quests.get(index)?;
        let id = q.destination(
            state.quests.get(&q.id).map(String::as_str),
            state.quest_steps.get(&q.id).copied().unwrap_or_default(),
            &state.inventory,
        )?;
        let obj = content.world.objects.iter().find(|obj| obj.id == id)?;
        let point = residents
            .iter()
            .find(|(npc, _)| npc.object_id == id)
            .map_or(Vec3::from_array(obj.position), |(_, t)| t.translation);
        Some((obj.name.as_str(), point))
    };
    if let Some(index) = tracking.quest {
        if let Some((name, point)) = destination(index) {
            tracking.point = Some(point.xz());
            if tracking.name != name {
                tracking.name = name.into();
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
                        if matches!(entry, Entry::Track) && tracking.quest == Some(*selected) {
                            *tracking = default();
                        } else if let Some((name, point)) = destination(*selected) {
                            *tracking = Tracking {
                                quest: Some(*selected),
                                point: Some(point.xz()),
                                name: name.into(),
                            };
                            if matches!(entry, Entry::Walk) {
                                pending.0 = None;
                                let stop = crate::navigation::approach(
                                    &content.world,
                                    player.translation.xz(),
                                    point.xz(),
                                );
                                target.0 = Some(Vec3::new(stop.x, point.y, stop.y));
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
    let selected_target = destination(*selected);
    for (entry, mut text, mut color, mut node, button) in &mut entries {
        if matches!(entry, Entry::Track | Entry::Walk) {
            let Some((name, _)) = selected_target else {
                if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            };
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let pinned = matches!(entry, Entry::Track) && tracking.quest == Some(*selected);
            let value = if matches!(entry, Entry::Walk) {
                format!("Walk: {name}")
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
