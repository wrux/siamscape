use super::*;
use crate::protocol::ShopOrder;

pub(super) struct WindowState {
    pub index: usize,
    pub order: Option<ShopOrder>,
}

fn icon(p: &mut ChildSpawnerCommands, assets: &AssetServer, path: Option<&str>, size: f32) {
    p.spawn((
        ImageNode::new(assets.load(path.unwrap_or("ui/pack.png").to_owned())),
        Node {
            width: px(size),
            height: px(size),
            ..default()
        },
    ));
}

pub(super) fn draw(
    p: &mut ChildSpawnerCommands,
    market: &Market,
    window: &WindowState,
    db: &ContentDatabase,
    session: &GameSession,
    assets: &AssetServer,
) {
    let stock = &db.game.interactions[window.index].shop;
    let title = db
        .world
        .objects
        .iter()
        .find(|o| Some(&o.id) == market.counter.as_ref())
        .map_or("Provisions", |o| o.name.as_str());
    let state = &session.state;
    let count = |id: &str| state.inventory.get(id).copied().unwrap_or_default();
    let baht = count("baht");
    let balance = |n| guide::number(u64::from(n));
    p.spawn(row()).with_children(|p| {
        p.spawn(lettering(assets, title, 26., GOLD, true));
        p.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(7),
            ..default()
        })
        .with_children(|p| {
            icon(p, assets, Some("ui/baht.png"), 28.);
            p.spawn(lettering(
                assets,
                &format!("{} baht", balance(baht)),
                19.,
                CREAM,
                true,
            ));
        });
        button(p, "X", Action::Close, false);
    });
    if market.pending {
        p.spawn(label("Checking supplies…", 17., GOLD));
        return;
    }
    let item = |id: &str| {
        db.game
            .items
            .iter()
            .find(|i| i.id == id)
            .expect("validated shop item")
    };
    if let Some(order) = &window.order {
        let goods = item(&order.item);
        let owned = count(&order.item);
        let spare = owned.saturating_sub(u32::from(state.worn.contains(&order.item)));
        let available = if order.buy {
            baht / order.unit_price
        } else {
            spare
        };
        let max = available.min(MAX_LOT);
        let verb = if order.buy { "Buy" } else { "Sell" };
        let n = order.quantity;
        let total = n * order.unit_price;
        p.spawn((
            Node {
                column_gap: px(18),
                align_items: AlignItems::Center,
                padding: UiRect::all(px(14)),
                ..default()
            },
            BackgroundColor(INK),
        ))
        .with_children(|p| {
            icon(p, assets, goods.icon.as_deref(), 60.);
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                width: px(500),
                ..default()
            })
            .with_children(|p| {
                p.spawn(lettering(
                    assets,
                    &format!("{verb} {}", goods.name),
                    23.,
                    GOLD,
                    true,
                ));
                p.spawn(lettering(assets, &goods.description, 16., CREAM, false));
            });
        });
        p.spawn(row()).with_children(|p| {
            p.spawn(label(&format!("In pack   {}", balance(owned)), 17., CREAM));
            p.spawn(label(&format!("{} baht each", order.unit_price), 17., GOLD));
        });
        p.spawn(row()).with_children(|p| {
            p.spawn(label("Quantity", 17., CREAM));
            for (text, q) in [
                ("-1", n.saturating_sub(1).max(1)),
                ("1", 1),
                ("5", 5),
                ("10", 10),
                ("+1", (n + 1).min(MAX_LOT)),
                ("Max", max),
            ] {
                if q == 0 || q > max {
                    continue;
                }
                button(
                    p,
                    text,
                    Action::Quote(Some(ShopOrder {
                        quantity: q,
                        ..order.clone()
                    })),
                    q == n,
                );
            }
        });
        p.spawn(label(
            &format!("{verb} {n} x {} for {} baht", goods.name, balance(total)),
            20.,
            GOLD,
        ));
        let check = state.trade(&db.game, stock, order);
        match &check {
            Ok((next, _)) => {
                p.spawn(label(
                    &format!(
                        "Balance after trade   {} baht",
                        balance(next.inventory.get("baht").copied().unwrap_or_default())
                    ),
                    17.,
                    CREAM,
                ));
            }
            Err(reason) => {
                p.spawn(label(reason, 17., Color::srgb(1., 0.56, 0.42)));
            }
        }
        p.spawn(row()).with_children(|p| {
            button(p, "Back", Action::Quote(None), false);
            if check.is_ok() {
                button(
                    p,
                    if order.buy {
                        "Confirm purchase"
                    } else {
                        "Confirm sale"
                    },
                    Action::Trade,
                    true,
                );
            }
        });
        return;
    }
    const PER_PAGE: usize = 5;
    let pages = stock.len().div_ceil(PER_PAGE);
    p.spawn(lettering(
        assets,
        if market.notice.is_empty() {
            "Prices are per item. Choose Buy or Sell to review a trade."
        } else {
            &market.notice
        },
        17.,
        GOLD,
        false,
    ));
    for line in stock.iter().skip(market.page * PER_PAGE).take(PER_PAGE) {
        let goods = item(&line.item);
        p.spawn((
            Node {
                height: px(48),
                padding: UiRect::horizontal(px(10)),
                ..row()
            },
            BackgroundColor(INK),
        ))
        .with_children(|p| {
            icon(p, assets, goods.icon.as_deref(), 35.);
            p.spawn((
                Node {
                    width: px(156),
                    ..default()
                },
                lettering(assets, &goods.name, 18., CREAM, true),
            ));
            let mut caption = format!("Pack  {}", balance(count(&line.item)));
            let mut tint = CREAM;
            if let Some(up) = &goods.upgrade {
                let current = level_progress(state.skill_xp.get(&up.skill).copied().unwrap_or(0)).0;
                caption.push_str(&format!("  /  Lv {}", up.level));
                if current < up.level {
                    tint = Color::srgb(1., 0.55, 0.38);
                }
            }
            p.spawn((
                Node {
                    width: px(126),
                    ..default()
                },
                lettering(assets, &caption, 16., tint, false),
            ));
            for (buy, price, verb) in [(true, line.buy, "Buy"), (false, line.sell, "Sell")] {
                button(
                    p,
                    &format!("{verb}  {price}"),
                    Action::Quote(Some(ShopOrder {
                        item: line.item.clone(),
                        buy,
                        unit_price: price,
                        quantity: 1,
                    })),
                    buy,
                );
            }
        });
    }
    if pages > 1 {
        p.spawn(row()).with_children(|p| {
            if market.page > 0 {
                button(p, "Previous", Action::Page(market.page - 1), false);
            }
            p.spawn(label(&format!("{} / {pages}", market.page + 1), 16., CREAM));
            if market.page + 1 < pages {
                button(p, "Next", Action::Page(market.page + 1), false);
            }
        });
    }
}
