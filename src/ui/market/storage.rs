use super::*;
// The storage window has two independent five-column grids.
const PAGE_SIZE: usize = 5 * 4;
use crate::protocol::{PlayerGameState, StorageOrder};

#[derive(Default)]
pub(super) struct Chest {
    pub pages: [usize; 2],
    pub quantity: Option<u32>,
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
    let line = if market.pending {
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
        head.spawn(label("Private storage   /   All cities", 16., CREAM));
        button(head, "X", Action::Close, false);
    });
    p.spawn(row()).with_children(|bar| {
        bar.spawn(label("Move", 16., GOLD));
        for (n, title) in [
            (Some(1), "1"),
            (Some(5), "5"),
            (Some(10), "10"),
            (None, "All"),
        ] {
            button(bar, title, Action::Quantity(n), chest.quantity == n);
        }
        button(
            bar,
            "Store spare items",
            Action::Transfer(StorageOrder::StoreSpare),
            false,
        );
    });
    p.spawn(row()).with_children(|both| {
        for (side, items) in [&state.inventory, &state.storage].into_iter().enumerate() {
            let deposit = side == 0;
            let slots: Vec<_> = if deposit {
                state
                    .pack_slots
                    .iter()
                    .map(|id| {
                        id.as_ref()
                            .and_then(|key| db.game.items.iter().find(|i| i.id == *key))
                    })
                    .collect()
            } else {
                db.game
                    .items
                    .iter()
                    .filter(|i| items.contains_key(&i.id))
                    .map(Some)
                    .collect()
            };
            let pages = slots.len().div_ceil(PAGE_SIZE).max(1);
            let page = chest.pages[side].min(pages - 1);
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
                    let title = if deposit { "Pack" } else { "Chest" };
                    h.spawn(label(&format!("{title}   {}", items.len()), 18., GOLD));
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
                        let count = items[id];
                        let quantity = chest.quantity.unwrap_or(count).min(count);
                        let worn = deposit && state.worn.contains(id);
                        let verb = if deposit { "Store" } else { "Take" };
                        let note = if worn && quantity == count {
                            "   /   Removes worn gear"
                        } else {
                            ""
                        };
                        let order = if deposit {
                            StorageOrder::Deposit {
                                item: id.clone(),
                                quantity,
                            }
                        } else {
                            StorageOrder::Withdraw {
                                item: id.clone(),
                                quantity,
                            }
                        };
                        cell.insert((
                            Action::Transfer(order),
                            Hover(format!(
                                "{verb} {quantity} x {}   /   {count} here{note}",
                                item.name
                            )),
                            RelativeCursorPosition::default(),
                        ));
                        if worn {
                            cell.insert(BorderColor::all(Color::srgb(0.28, 0.88, 0.84)));
                        }
                        cell.with_children(|p| {
                            p.spawn((
                                ImageNode::new(assets.load(
                                    item.icon.clone().unwrap_or_else(|| "ui/pack.png".into()),
                                )),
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
                                label(&amount, 13., GOLD),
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
    p.spawn((Hint, label(&m.notice, 16., GOLD)));
    p.spawn(label(
        "Bulk storage keeps worn gear equipped. Press Esc to close.",
        14.,
        CREAM,
    ));
}
