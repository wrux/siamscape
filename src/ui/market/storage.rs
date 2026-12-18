use super::*;
// The storage window has two independent five-column grids.
const PAGE_SIZE: usize = 5 * 4;
use crate::protocol::{PlayerGameState, StorageOrder};

#[derive(Default)]
pub(super) struct Chest {
    pages: [usize; 2],
    filtered_pages: [usize; 2],
    pub searching: bool,
    pub query: String,
    pub amount: Option<String>,
    custom: Option<u32>,
    pub quantity: Option<u32>,
    pub withdrawal: Option<journal::Withdrawal>,
}

impl Chest {
    pub(super) fn new() -> Self {
        Self {
            quantity: Some(1),
            ..default()
        }
    }

    fn filtering(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub(super) fn pages_mut(&mut self) -> &mut [usize; 2] {
        if self.filtering() {
            &mut self.filtered_pages
        } else {
            &mut self.pages
        }
    }

    fn parsed_amount(&self) -> Option<u32> {
        self.amount
            .as_ref()
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n > 0)
    }

    pub(super) fn apply_amount(&mut self) {
        if let Some(value) = self.parsed_amount() {
            self.custom = Some(value);
            self.quantity = Some(value);
            self.amount = None;
        }
    }
}

fn edit_field(field: &mut String, key: KeyCode, text: Option<&str>, numeric: bool) {
    if key == KeyCode::Backspace {
        field.pop();
    } else if let Some(text) = text {
        let limit: usize = if numeric { 10 } else { 20 };
        field.extend(
            text.chars()
                .filter(|c| {
                    if numeric {
                        c.is_ascii_digit()
                    } else {
                        !c.is_control()
                    }
                })
                .take(limit.saturating_sub(field.chars().count())),
        );
    }
}

// Capture text before movement, tab shortcuts and world input run.
pub(crate) fn keyboard(
    mut market: ResMut<Market>,
    mut events: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    let m = &mut *market;
    if !m.open() || m.shop.is_some() {
        events.clear();
        return;
    }
    let Some(chest) = m.chest.as_mut() else {
        if m.pending || !matches!(m.view, View::Browse) {
            events.clear();
            return;
        }
        let mut consumed = m.searching;
        for event in events.read().filter(|e| e.state.is_pressed()) {
            if !m.searching {
                if event.key_code == KeyCode::Slash && !event.repeat {
                    consumed = true;
                    m.searching = true;
                    m.dirty = true;
                }
                continue;
            }
            m.dirty = true;
            match event.key_code {
                KeyCode::Escape => {
                    m.query.clear();
                    m.searching = false;
                    m.page = 0;
                }
                KeyCode::Enter | KeyCode::NumpadEnter => m.searching = false,
                key => {
                    edit_field(&mut m.query, key, event.text.as_deref(), false);
                    m.page = 0;
                }
            }
        }
        if consumed {
            keys.reset_all();
        }
        return;
    };
    let mut consumed = chest.searching || chest.amount.is_some();
    for event in events.read().filter(|e| e.state.is_pressed()) {
        if !chest.searching && chest.amount.is_none() {
            if event.key_code == KeyCode::Slash && !event.repeat {
                consumed = true;
                chest.searching = true;
                m.dirty = true;
            }
            continue;
        }
        m.dirty = true;
        match event.key_code {
            KeyCode::Escape => {
                if chest.searching {
                    chest.query.clear();
                }
                chest.searching = false;
                chest.amount = None;
            }
            KeyCode::Enter | KeyCode::NumpadEnter => {
                chest.searching = false;
                chest.apply_amount();
            }
            key => {
                let numeric = chest.amount.is_some();
                let field = chest.amount.as_mut().unwrap_or(&mut chest.query);
                edit_field(field, key, event.text.as_deref(), numeric);
                if !numeric {
                    chest.filtered_pages = [0; 2];
                }
            }
        }
    }
    if consumed {
        keys.reset_all();
    }
}
#[derive(Component)]
pub(crate) struct Hint;
#[derive(Component)]
pub(crate) struct Hover(String);

pub(crate) fn feedback(
    market: Res<Market>,
    buttons: Query<(&Hover, &RelativeCursorPosition)>,
    mut hints: Query<&mut Text, With<Hint>>,
) {
    if !market.open() || market.chest.is_none() {
        return;
    }
    let Ok(mut text) = hints.single_mut() else {
        return;
    };
    let line = if market.chest.as_ref().is_some_and(|c| c.amount.is_some()) {
        "Enter applies the amount. Esc cancels."
    } else if market.pending {
        "Checking the chest..."
    } else if let Some((hover, _)) = buttons.iter().find(|(_, pos)| pos.cursor_over()) {
        &hover.0
    } else if !market.notice.is_empty() {
        &market.notice
    } else {
        "Click a pack item to store it or a chest item to take it."
    };
    if text.0 != line {
        text.0 = line.into();
    }
}

pub(super) fn draw(
    p: &mut ChildSpawnerCommands,
    m: &Market,
    chest: &Chest,
    db: &ContentDatabase,
    state: &PlayerGameState,
    assets: &AssetServer,
) {
    p.spawn(row()).with_children(|head| {
        head.spawn(label("Lotus Chest", 25., GOLD));
        head.spawn(label("All cities", 16., CREAM));
        button(
            head,
            if state.keep_slots {
                "Keep slots: On"
            } else {
                "Keep slots: Off"
            },
            Action::Transfer(StorageOrder::KeepSlots {
                enabled: !state.keep_slots,
            }),
            state.keep_slots,
        );
        button(head, "X", Action::Close, false);
    });
    p.spawn(row()).with_children(|bar| {
        if let Some(amount) = &chest.amount {
            bar.spawn(label(&format!("Move how many?   {amount}_"), 18., GOLD));
            button(bar, "Apply", Action::ApplyAmount, false);
            button(bar, "Cancel", Action::CancelAmount, false);
            return;
        }
        bar.spawn(label("Move", 16., GOLD));
        for (n, title) in [
            (Some(1), "1"),
            (Some(5), "5"),
            (Some(10), "10"),
            (None, "All"),
        ] {
            button(bar, title, Action::Quantity(n), chest.quantity == n);
        }
        if let Some(n) = chest.custom.filter(|n| !matches!(n, 1 | 5 | 10)) {
            button(
                bar,
                &n.to_string(),
                Action::Quantity(Some(n)),
                chest.quantity == Some(n),
            );
        }
        button(bar, "Set X", Action::SetAmount, false);
    });
    p.spawn(row()).with_children(|bar| {
        if let Some(amount) = &chest.amount {
            let help = if !amount.is_empty() && chest.parsed_amount().is_none() {
                "Enter a number from 1 to 4,294,967,295."
            } else {
                "Smaller stacks will move in full."
            };
            bar.spawn((
                label(help, 16., CREAM),
                Node {
                    height: px(34),
                    ..default()
                },
            ));
            return;
        }
        let title = if chest.searching {
            format!("Search   {}_", chest.query)
        } else if chest.filtering() {
            format!("Search   {}", chest.query)
        } else {
            "Search   [/]".into()
        };
        button(bar, &title, Action::SearchItems, chest.searching);
        if chest.searching || chest.filtering() {
            button(bar, "Clear", Action::ClearSearch, false);
        } else {
            if let Some(order) = chest.withdrawal
                && let Some(item) = db.game.items.get(order.item)
                && state.storage.get(&item.id).copied().unwrap_or_default() >= order.quantity
            {
                button(
                    bar,
                    &order.label(db, "Take"),
                    Action::Transfer(StorageOrder::Withdraw {
                        item: item.id.clone(),
                        quantity: order.quantity,
                    }),
                    true,
                );
            }
            button(
                bar,
                "Store spare items",
                Action::Transfer(StorageOrder::StoreSpare),
                false,
            );
        }
    });
    let query = chest.query.to_lowercase();
    p.spawn(row()).with_children(|both| {
        for (side, items) in [&state.inventory, &state.storage].into_iter().enumerate() {
            let deposit = side == 0;
            let mut slots: Vec<_> = if deposit {
                state
                    .pack_slots
                    .iter()
                    .map(|id| {
                        id.as_ref()
                            .and_then(|key| db.game.items.iter().find(|i| i.id == *key))
                    })
                    .collect()
            } else {
                state
                    .chest_layout(&db.game)
                    .into_iter()
                    .map(|id| db.game.items.iter().find(|i| i.id == id))
                    .collect()
            };
            let total = if deposit { items.len() } else { slots.len() };
            let mut title = format!("{}   {}", if deposit { "Pack" } else { "Chest" }, total);
            let current = if chest.filtering() {
                slots.retain(|slot| {
                    slot.is_some_and(|item| item.name.to_lowercase().contains(query.trim()))
                });
                title = format!(
                    "{}   {}/{}",
                    if deposit { "Pack" } else { "Chest" },
                    slots.len(),
                    total
                );
                chest.filtered_pages[side]
            } else {
                chest.pages[side]
            };
            let pages = slots.len().div_ceil(PAGE_SIZE).max(1);
            let page = current.min(pages - 1);
            both.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    padding: UiRect::all(px(8)),
                    ..default()
                },
                BackgroundColor(INK),
            ))
            .with_children(|pane| {
                pane.spawn(row()).with_children(|h| {
                    h.spawn(label(&title, 18., GOLD));
                    if chest.filtering() && slots.is_empty() {
                        h.spawn(label("No matches", 15., CREAM));
                    }
                    if pages > 1 {
                        button(
                            h,
                            "<",
                            Action::ChestPage(side, (page + pages - 1) % pages),
                            false,
                        );
                        h.spawn(label(&format!("{}/{pages}", page + 1), 14., CREAM));
                        button(h, ">", Action::ChestPage(side, (page + 1) % pages), false);
                    }
                });
                pane.spawn(Node {
                    width: px(286),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(4),
                    row_gap: px(4),
                    ..default()
                })
                .with_children(|grid| {
                    for i in 0..PAGE_SIZE {
                        let mut cell = grid.spawn((
                            Node {
                                width: px(54),
                                height: px(47),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.42, 0.29, 0.18)),
                            BackgroundColor(DARK),
                        ));
                        let Some(Some(item)) = slots.get(i + page * PAGE_SIZE) else {
                            continue;
                        };
                        let id = &item.id;
                        let count = items.get(id).copied().unwrap_or_default();
                        let quantity = chest.quantity.unwrap_or(count).min(count);
                        let worn = deposit && state.worn.contains(id);
                        let (order, hint) = if deposit {
                            let note = if worn && quantity == count {
                                " / Removes worn gear"
                            } else {
                                ""
                            };
                            (
                                StorageOrder::Deposit {
                                    item: id.clone(),
                                    quantity,
                                },
                                format!("Store {quantity} x {} / {count} here{note}", item.name),
                            )
                        } else if count == 0 {
                            (
                                StorageOrder::ReleaseSlot { item: id.clone() },
                                format!("Empty slot for {} / Click to release", item.name),
                            )
                        } else {
                            let note = if count > 1 {
                                " / Right-click to leave one"
                            } else if state.keep_slots {
                                " / Keeps the slot"
                            } else {
                                ""
                            };
                            (
                                StorageOrder::Withdraw {
                                    item: id.clone(),
                                    quantity,
                                },
                                format!("Take {quantity} x {} / {count} here{note}", item.name),
                            )
                        };
                        cell.insert((
                            Action::Transfer(order),
                            Hover(hint),
                            RelativeCursorPosition::default(),
                        ));
                        if worn {
                            cell.insert(BorderColor::all(Color::srgb(0.28, 0.88, 0.84)));
                        }
                        cell.with_children(|p| {
                            let mut icon =
                                ImageNode::new(assets.load(
                                    item.icon.clone().unwrap_or_else(|| "ui/pack.png".into()),
                                ));
                            if count == 0 {
                                icon.color = Color::srgba(1., 1., 1., 0.38);
                            }
                            p.spawn((
                                icon,
                                Node {
                                    width: px(37),
                                    height: px(37),
                                    ..default()
                                },
                            ));
                            let amount = match count {
                                1_000_000.. => format!("{}M", count / 1_000_000),
                                100_000.. => format!("{}K", count / 1000),
                                _ => count.to_string(),
                            };
                            p.spawn((
                                label(&amount, 13., if count == 0 { CREAM } else { GOLD }),
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: px(1),
                                    bottom: px(0),
                                    ..default()
                                },
                                BackgroundColor(DARK),
                            ));
                        });
                    }
                });
            });
        }
    });
    // Leave space for a wrapped item hint so hovering never moves the grids.
    p.spawn((
        Hint,
        label(&m.notice, 16., GOLD),
        Node {
            height: px(40),
            ..default()
        },
    ));
    p.spawn(label(
        if chest.amount.is_some() {
            "The new preset lasts until you close the chest."
        } else if chest.searching {
            "Enter keeps the filter. Esc clears the search."
        } else if chest.filtering() {
            "Clear the filter to store all spare items. Esc closes the chest."
        } else {
            "Click a faded icon to release its slot. Esc closes the chest."
        },
        14.,
        CREAM,
    ));
}
