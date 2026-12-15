use super::*;
const SIZE: usize = 3;
const SELECTED: Color = Color::srgb(0.39, 0.19, 0.09);

#[derive(Component, Clone, Copy)]
pub(super) enum Entry {
    Previous,
    Next,
    Title(usize),
    Detail,
}

fn button(p: &mut ChildSpawnerCommands, entry: Entry, title: &str) {
    p.spawn((
        entry,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(7), px(5)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.53, 0.36, 0.18)),
        BackgroundColor(INK),
        label(title, 15., CREAM),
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
        p.spawn((Entry::Detail, label("", 14., CREAM)));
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
    mut entries: Query<(
        &Entry,
        &mut Text,
        &mut TextColor,
        &mut Node,
        Option<(&RelativeCursorPosition, &mut BackgroundColor)>,
    )>,
) {
    let quests = &content.game.quests;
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
                    Entry::Detail => continue,
                };
                break;
            }
        }
    }
    for (entry, mut text, mut color, mut node, button) in &mut entries {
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
