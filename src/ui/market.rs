mod shop;
pub(crate) mod storage;
use super::*;
use crate::protocol::StorageOrder;
use crate::protocol::{MAX_LOT, MAX_OFFERS, MAX_PRICE, MarketChange, MarketOrder as Order, Offer};

#[derive(Default, Clone)]
pub(crate) enum View {
    #[default]
    Browse,
    Sell,
    Mine,
    List(String, u32, u32),
    Buy(Offer),
}
#[derive(Component, Clone)]
pub(crate) enum Action {
    Close,
    Show(View),
    Page(usize),
    Request(Order),
    Transfer(StorageOrder),
    Quote(Option<crate::protocol::ShopOrder>),
    Trade,
    Quantity(Option<u32>),
    ChestPage(usize, usize),
    SearchItems,
    SortLots,
    ClearSearch,
    SetAmount,
    ApplyAmount,
    CancelAmount,
}

#[derive(Resource, Default)]
pub(crate) struct Market {
    counter: Option<String>,
    chest: Option<storage::Chest>,
    shop: Option<shop::WindowState>,
    root: Option<Entity>,
    pending: bool,
    dirty: bool,
    view: View,
    page: usize,
    offers: Vec<Offer>,
    query: String,
    searching: bool,
    per_item: bool,
    notice: String,
}
impl Market {
    fn browse(&self, name: impl Fn(&str) -> String) -> Vec<&Offer> {
        let query = self.query.trim().to_lowercase();
        let mut lots: Vec<_> = self
            .offers
            .iter()
            .filter(|o| {
                !o.mine
                    && !o.sold
                    && (query.is_empty() || name(&o.item).to_lowercase().contains(&query))
            })
            .collect();
        if self.per_item {
            // Compare fractions before rounding display prices. Break ties by
            // the cheaper total, then the earliest listing.
            lots.sort_by(|a, b| {
                (u64::from(a.price) * u64::from(b.quantity))
                    .cmp(&(u64::from(b.price) * u64::from(a.quantity)))
                    .then(a.price.cmp(&b.price))
                    .then(a.id.cmp(&b.id))
            });
        }
        lots
    }

    pub fn open(&self) -> bool {
        self.counter.is_some()
    }
    pub fn start(&mut self, id: String) {
        *self = Self {
            counter: Some(id),
            root: self.root.take(),
            pending: true,
            dirty: true,
            ..default()
        };
    }
    pub fn open_shop(&mut self, id: String, index: usize, online: bool) {
        self.start(id);
        self.pending = online;
        self.shop = Some(shop::WindowState { index, order: None });
    }
    pub fn shop_response(&mut self, id: String, notice: String) {
        if self.shop.is_some() && self.counter.as_ref() == Some(&id) {
            self.pending = false;
            self.dirty = true;
            self.notice = notice;
        }
    }
    pub fn open_chest(&mut self, id: String, online: bool) {
        self.start(id);
        self.pending = online;
        self.chest = Some(storage::Chest::new());
    }
    pub fn storage_response(&mut self, id: String, notice: String) {
        if self.chest.is_some() && self.counter.as_ref() == Some(&id) {
            self.pending = false;
            self.dirty = true;
            self.notice = notice;
        }
    }
    pub fn close(&mut self) {
        self.counter = None;
        self.dirty = true;
    }
    pub fn exchange_open(&self) -> bool {
        self.open() && self.chest.is_none() && self.shop.is_none()
    }

    pub fn update_lot(&mut self, change: MarketChange) {
        if !self.exchange_open() || !change.apply(&mut self.offers) {
            return;
        }
        // Never replace a reviewed lot with the next one in the list.
        self.dirty |= match &self.view {
            View::Browse => true,
            View::Buy(lot) => matches!(change, MarketChange::Removed { id } if lot.id == id),
            _ => false,
        };
    }

    pub fn sold(&mut self, sales: &[Offer]) {
        if !self.exchange_open() {
            return;
        }
        for row in &mut self.offers {
            if row.mine && !row.sold && sales.iter().any(|sale| sale.id == row.id) {
                row.sold = true;
                self.dirty = true;
            }
        }
    }

    pub fn receive(&mut self, offers: Vec<Offer>, notice: String) {
        if !self.exchange_open() {
            return;
        }
        self.offers = offers;
        self.notice = notice;
        self.pending = false;
        self.dirty = true;
    }
}
const EDGE: Color = Color::srgb(0.69, 0.47, 0.2);
const DARK: Color = Color::srgb(0.105, 0.062, 0.046);
fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(8),
        ..default()
    }
}
fn button(p: &mut ChildSpawnerCommands, text: &str, action: Action, active: bool) {
    p.spawn((
        action,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(12), px(6)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(if active { GOLD } else { EDGE }),
        BackgroundColor(INK),
        children![label(text, 17., if active { GOLD } else { CREAM })],
    ));
}
// Offers settle in whole baht for the entire lot. Round only the comparison.
fn unit_quote(total: u32, quantity: u32) -> String {
    let cents = (total * 100 + quantity / 2) / quantity;
    let prefix = if (total * 100) % quantity == 0 {
        ""
    } else {
        "About "
    };
    let fraction = if cents % 100 == 0 {
        String::new()
    } else {
        format!(".{:02}", cents % 100)
    };
    format!("{prefix}{}{fraction} baht each", cents / 100)
}

fn draw(
    p: &mut ChildSpawnerCommands,
    m: &Market,
    db: &ContentDatabase,
    session: &GameSession,
    assets: &AssetServer,
    can_trade: bool,
) {
    if let Some(shop) = &m.shop {
        shop::draw(p, m, shop, db, session, assets);
        return;
    }
    if let Some(chest) = &m.chest {
        storage::draw(p, m, chest, db, &session.state, assets);
        return;
    }
    use Action::*;
    use View::*;
    let count = |id: &str| session.state.inventory.get(id).copied().unwrap_or_default();
    let goods = |p: &mut ChildSpawnerCommands, id: &str, n: u32| {
        let item = db.game.items.iter().find(|i| i.id == id);
        let path = item
            .and_then(|i| i.icon.clone())
            .unwrap_or_else(|| "ui/pack.png".into());
        p.spawn((
            Node {
                width: px(34),
                height: px(34),
                ..default()
            },
            ImageNode::new(assets.load(path)),
        ));
        let name = item.map_or(id, |i| i.name.as_str());
        p.spawn(label(&format!("{name}  x{n}"), 18., CREAM));
    };
    p.spawn(row()).with_children(|p| {
        p.spawn(label("Chatuchak Exchange", 25., GOLD));
        goods(p, "baht", count("baht"));
        button(p, "X", Close, false);
    });
    let slots = m.offers.iter().filter(|o| o.mine).count();
    p.spawn(row()).with_children(|p| {
        button(p, "Browse", Show(Browse), matches!(m.view, Browse | Buy(_)));
        if can_trade {
            button(p, "Sell", Show(Sell), matches!(m.view, Sell | List(..)));
            button(
                p,
                &format!("My offers  {slots}/{MAX_OFFERS}"),
                Show(Mine),
                matches!(m.view, Mine),
            );
        } else {
            p.spawn(label("Test account   /   Browse only", 15., CREAM));
        }
        button(p, "Refresh", Request(Order::Browse), false);
    });
    if m.pending {
        p.spawn(label("Checking the ledger...", 17., GOLD));
        return;
    }
    if matches!(m.view, Browse) {
        p.spawn(row()).with_children(|p| {
            let title = if m.searching {
                format!("{}_", m.query)
            } else if m.query.is_empty() {
                "Search items   [/]".into()
            } else {
                m.query.clone()
            };
            button(p, &title, SearchItems, m.searching);
            if !m.query.is_empty() || m.searching {
                button(p, "Clear", ClearSearch, false);
            }
            button(
                p,
                if m.per_item {
                    "Lowest per item"
                } else {
                    "Lowest total"
                },
                SortLots,
                m.per_item,
            );
        });
    }
    if !m.notice.is_empty() {
        p.spawn(label(&m.notice, 16., GOLD));
    }
    let proceeds: u32 = m
        .offers
        .iter()
        .filter(|o| o.mine && o.sold)
        .map(|o| o.price)
        .sum();
    if proceeds > 0 && matches!(m.view, Mine | Browse) {
        p.spawn(label(
            &format!("{proceeds} baht ready to collect in My offers"),
            17.,
            Color::srgb(0.66, 0.86, 0.42),
        ));
    }
    match &m.view {
        List(id, n, price) => {
            let limit = count(id).min(MAX_LOT);
            p.spawn(row()).with_children(|p| {
                goods(p, id, *n);
                p.spawn(label(&format!("{limit} available"), 16., GOLD));
            });
            for (title, value, max, qty) in [
                ("Quantity", *n, limit, true),
                ("Total baht", *price, MAX_PRICE, false),
            ] {
                p.spawn(row()).with_children(|p| {
                    p.spawn(label(title, 18., CREAM));
                    for delta in [-10i32, -1, 0, 1, 10] {
                        if delta == 0 {
                            p.spawn(label(&value.to_string(), 20., GOLD));
                            continue;
                        }
                        let v = value.saturating_add_signed(delta).clamp(1, max.max(1));
                        button(
                            p,
                            &format!("{delta:+}"),
                            Show(if qty {
                                List(id.clone(), v, *price)
                            } else {
                                List(id.clone(), *n, v)
                            }),
                            false,
                        );
                    }
                });
            }
            p.spawn(row()).with_children(|p| {
                p.spawn(label(&unit_quote(*price, *n), 17., GOLD));
                if let Some(guide) = db
                    .game
                    .items
                    .iter()
                    .find(|i| i.id == *id)
                    .and_then(|i| i.market_price)
                    .and_then(|v| v.checked_mul(*n))
                    .filter(|v| (1..=MAX_PRICE).contains(v))
                {
                    button(
                        p,
                        &format!("Use guide total   {guide} baht"),
                        Show(List(id.clone(), *n, guide)),
                        false,
                    );
                }
            });
            p.spawn(label(
                "Changing quantity keeps the total fixed. Goods are held until sold or cancelled.",
                16.,
                CREAM,
            ));
            button(
                p,
                &format!("List {n} for {price} baht total"),
                Request(Order::List {
                    item: id.clone(),
                    quantity: *n,
                    price: *price,
                }),
                true,
            );
        }
        Buy(o) => {
            p.spawn(row()).with_children(|p| {
                goods(p, &o.item, o.quantity);
                p.spawn(label(&format!("{} baht total", o.price), 18., GOLD));
            });
            if !m.offers.contains(o) {
                p.spawn(label("This lot is no longer available.", 18., GOLD));
                button(p, "Back to listings", Show(Browse), false);
                return;
            }
            p.spawn(row()).with_children(|p| {
                p.spawn(label(&unit_quote(o.price, o.quantity), 17., GOLD));
                if can_trade && let Some(left) = count("baht").checked_sub(o.price) {
                    p.spawn(label(
                        &format!("After purchase   {} baht", guide::number(left.into())),
                        17.,
                        CREAM,
                    ));
                }
            });
            if !can_trade {
                p.spawn(label(
                    "This lot is sold as a whole. A regular account is required to buy it.",
                    17.,
                    CREAM,
                ));
            } else if count("baht") >= o.price {
                button(
                    p,
                    "Confirm purchase",
                    Request(Order::Buy { id: o.id }),
                    true,
                );
            } else {
                p.spawn(label(
                    &format!(
                        "You need {} more baht for this lot.",
                        o.price - count("baht")
                    ),
                    17.,
                    GOLD,
                ));
            }
            button(p, "Back", Show(Browse), false);
        }
        _ => {
            let mut entries = Vec::new();
            if matches!(m.view, Sell) {
                if slots >= MAX_OFFERS {
                    p.spawn(label(
                        "Collect or cancel an offer to free a slot.",
                        17.,
                        GOLD,
                    ));
                    return;
                }
                for item in &db.game.items {
                    if let Some(price) = item.market_price
                        && count(&item.id) > 0
                    {
                        entries.push((
                            &item.id,
                            count(&item.id),
                            format!("{price} baht each"),
                            "Set price",
                            Show(List(item.id.clone(), 1, price)),
                        ));
                    }
                }
            } else {
                let lots = if matches!(m.view, Mine) {
                    m.offers.iter().filter(|o| o.mine).collect()
                } else {
                    m.browse(|id| {
                        db.game
                            .items
                            .iter()
                            .find(|i| i.id == id)
                            .map_or_else(|| id.into(), |i| i.name.clone())
                    })
                };
                for o in lots {
                    let (text, action) = if !o.mine {
                        (if can_trade { "Buy" } else { "View" }, Show(Buy(o.clone())))
                    } else if o.sold {
                        ("Collect", Request(Order::Collect { id: o.id }))
                    } else {
                        ("Cancel", Request(Order::Cancel { id: o.id }))
                    };
                    entries.push((
                        &o.item,
                        o.quantity,
                        if matches!(m.view, Browse) && m.per_item {
                            format!(
                                "{}\n{} baht total",
                                unit_quote(o.price, o.quantity),
                                o.price
                            )
                        } else {
                            format!("{} baht total", o.price)
                        },
                        text,
                        action,
                    ));
                }
            }
            if entries.is_empty() {
                p.spawn(label(
                    match m.view {
                        Sell => "Your pack has no goods to sell.",
                        Mine => "You have no offers. Choose Sell to list goods.",
                        Browse if !m.query.trim().is_empty() => "No listings match your search.",
                        _ => "No other players have goods for sale yet.",
                    },
                    18.,
                    CREAM,
                ));
                p.spawn(label(
                    if matches!(m.view, Browse) && !m.query.trim().is_empty() {
                        "Clear the search or refresh the listings."
                    } else {
                        "Right-click the counter to earn basil and 2 baht."
                    },
                    16.,
                    GOLD,
                ));
            }
            let pages = entries.len().div_ceil(4);
            let page = m.page.min(pages.saturating_sub(1));
            for (id, n, price, text, action) in entries.into_iter().skip(page * 4).take(4) {
                p.spawn((
                    Node {
                        padding: UiRect::all(px(6)),
                        ..row()
                    },
                    BackgroundColor(INK),
                ))
                .with_children(|p| {
                    goods(p, id, n);
                    p.spawn(label(&price, 16., GOLD));
                    button(p, text, action, text == "Collect");
                });
            }
            if pages > 1 {
                p.spawn(row()).with_children(|p| {
                    if page > 0 {
                        button(p, "Previous", Page(page - 1), false);
                    }
                    p.spawn(label(&format!("{} / {pages}", page + 1), 16., CREAM));
                    if page + 1 < pages {
                        button(p, "Next", Page(page + 1), false);
                    }
                });
            }
        }
    }
}

pub(crate) fn update(
    mut commands: Commands,
    mut market: ResMut<Market>,
    tracking: Res<journal::Tracking>,
    client: Res<NetworkClient>,
    mut session: ResMut<GameSession>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut buttons: Query<(
        &Action,
        &RelativeCursorPosition,
        &mut BackgroundColor,
        Has<storage::Hover>,
    )>,
) {
    let m = &mut *market;
    if m.open()
        && keys.any_just_pressed([
            KeyCode::Escape,
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
        ])
    {
        m.close();
    }
    // The journal and the storage response can update on different frames.
    if let Some(chest) = &mut m.chest
        && chest.withdrawal != tracking.withdrawal
    {
        chest.withdrawal = tracking.withdrawal;
        m.dirty = true;
    }
    if m.open() && !m.dirty {
        for (action, pos, mut bg, slot) in &mut buttons {
            let selected = matches!(action,Action::Quantity(n) if m.chest.as_ref().is_some_and(|c|c.quantity==*n))
                || matches!(
                    action,
                    Action::Transfer(StorageOrder::KeepSlots { enabled: false })
                );
            bg.set_if_neq(BackgroundColor(if selected {
                Color::srgb(0.03, 0.36, 0.3)
            } else if pos.cursor_over() {
                Color::srgb(0.36, 0.21, 0.09)
            } else if matches!(
                action,
                Action::Transfer(
                    StorageOrder::Deposit { .. }
                        | StorageOrder::Withdraw { .. }
                        | StorageOrder::ReleaseSlot { .. }
                )
            ) {
                DARK
            } else {
                INK
            }));
            if !pos.cursor_over() {
                continue;
            }
            let alternate;
            // Only a storage grid slot offers the leave-one right click.
            let action = if slot
                && mouse.just_pressed(MouseButton::Right)
                && let Action::Transfer(StorageOrder::Withdraw { item, .. }) = action
            {
                alternate = Action::Transfer(StorageOrder::WithdrawSpare { item: item.clone() });
                &alternate
            } else if mouse.just_pressed(MouseButton::Left) {
                action
            } else {
                continue;
            };
            if m.pending && matches!(action, Action::Transfer(_)) {
                continue;
            }
            if let Some(chest) = &mut m.chest {
                if chest.amount.is_some()
                    && !matches!(
                        action,
                        Action::ApplyAmount | Action::CancelAmount | Action::Close
                    )
                {
                    continue;
                }
                chest.searching = false;
            }
            m.searching = false;
            m.dirty = true;
            m.notice.clear();
            match action.clone() {
                Action::Close => m.close(),
                Action::Quote(order) => {
                    if let Some(shop) = &mut m.shop {
                        shop.order = order;
                    }
                }
                Action::Trade => {
                    let Some(shop) = &mut m.shop else { continue };
                    let Some(order) = shop.order.take() else {
                        continue;
                    };
                    if client.connected {
                        m.pending = true;
                        client.shop(m.counter.clone().unwrap(), Some(order));
                    } else {
                        match session.state.trade(
                            &db.game,
                            &db.game.interactions[shop.index].shop,
                            &order,
                        ) {
                            Ok((next, notice)) => {
                                session.state = next;
                                m.notice = notice;
                            }
                            Err(reason) => m.notice = reason.into(),
                        }
                    }
                }
                Action::Quantity(q) => {
                    if let Some(chest) = &mut m.chest {
                        chest.quantity = q;
                    }
                }
                Action::ChestPage(side, page) => {
                    if let Some(chest) = &mut m.chest {
                        chest.pages_mut()[side] = page;
                    }
                }
                Action::SearchItems => {
                    if let Some(chest) = &mut m.chest {
                        chest.searching = true;
                    } else {
                        m.searching = true;
                    }
                }
                Action::ClearSearch => {
                    if let Some(chest) = &mut m.chest {
                        chest.query.clear();
                    } else {
                        m.query.clear();
                        m.page = 0;
                    }
                }
                Action::SortLots => {
                    m.per_item = !m.per_item;
                    m.page = 0;
                }
                Action::SetAmount => m.chest.as_mut().unwrap().amount = Some(String::new()),
                Action::ApplyAmount => m.chest.as_mut().unwrap().apply_amount(),
                Action::CancelAmount => m.chest.as_mut().unwrap().amount = None,
                Action::Transfer(order) => {
                    if client.connected {
                        client.storage(m.counter.clone().unwrap(), order);
                        m.pending = true;
                        m.dirty = false;
                    } else {
                        match session.state.transfer(&db.game, &order) {
                            Ok((next, notice)) => {
                                session.state = next;
                                m.notice = notice;
                            }
                            Err(reason) => m.notice = reason.into(),
                        }
                    }
                }
                Action::Show(view) => {
                    if !matches!(
                        (&m.view, &view),
                        (View::Browse, View::Buy(_)) | (View::Buy(_), View::Browse)
                    ) {
                        m.page = 0;
                    }
                    m.view = view;
                }
                Action::Page(page) => m.page = page,
                Action::Request(order) => {
                    m.view = match order {
                        Order::Buy { .. } => View::Browse,
                        Order::Browse if !matches!(m.view, View::Mine) => View::Browse,
                        _ => View::Mine,
                    };
                    m.page = 0;
                    m.pending = true;
                    client.market(m.counter.clone().unwrap(), order);
                }
            }
            break;
        }
    }
    if !m.dirty {
        return;
    }
    m.dirty = false;
    if let Some(root) = m.root.take() {
        commands.entity(root).despawn();
    }
    if !m.open() {
        return;
    }
    m.root = Some(
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                GlobalZIndex(130),
                BackgroundColor(Color::BLACK.with_alpha(0.45)),
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: px(if m.chest.is_some() || m.shop.is_some() {
                            662
                        } else {
                            548
                        }),
                        min_height: px(438),
                        max_width: percent(98),
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(px(2)),
                        padding: UiRect::all(px(18)),
                        row_gap: px(12),
                        ..default()
                    },
                    BorderColor::all(EDGE),
                    BackgroundColor(DARK),
                ))
                .with_children(|p| {
                    draw(
                        p,
                        m,
                        &db,
                        &session,
                        &assets,
                        client.traders.contains(&session.actor),
                    )
                });
            })
            .id(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_compares_exact_unit_prices_and_excludes_private_rows() {
        let lot = |id, quantity, price| Offer {
            id,
            quantity,
            price,
            item: "holy_basil".into(),
            mine: false,
            sold: false,
        };
        let mut m = Market {
            offers: vec![
                lot(1, 98, 1),
                lot(2, 99, 1),
                lot(3, 1, 5),
                lot(4, 2, 6),
                Offer {
                    mine: true,
                    ..lot(5, 1, 7)
                },
                Offer {
                    sold: true,
                    ..lot(6, 1, 8)
                },
                Offer {
                    item: "rice".into(),
                    ..lot(7, 1, 9)
                },
            ],
            query: "  HOLY b ".into(),
            ..default()
        };
        let ids = |m: &Market| {
            m.browse(|id| id.replace('_', " "))
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&m), [1, 2, 3, 4]);
        m.per_item = true;
        assert_eq!(unit_quote(1, 98), unit_quote(1, 99));
        assert_eq!(ids(&m), [2, 1, 4, 3]);
        m.query.clear();
        assert_eq!(ids(&m), [2, 1, 4, 3, 7]);
        m.start("exchange_counter".into());
        assert!(!m.per_item && m.query.is_empty() && m.offers.is_empty());
    }

    #[test]
    fn public_updates_keep_reviews_bound_to_the_original_lot() {
        let lot = |id, price| Offer {
            id,
            quantity: 1,
            price,
            item: "holy_basil".into(),
            mine: false,
            sold: false,
        };
        let mut m = Market::default();
        m.start("counter".into());
        let reviewed = lot(3, 8);
        let own = Offer {
            mine: true,
            ..lot(1, 99)
        };
        m.receive(
            vec![own.clone(), lot(2, 5), reviewed.clone()],
            String::new(),
        );
        m.view = View::Buy(reviewed.clone());
        m.dirty = false;
        m.query = "basil".into();
        m.page = 1;
        m.per_item = true;
        let new = MarketChange::Listed { offer: lot(4, 5) };
        m.update_lot(new.clone());
        m.update_lot(new);
        m.update_lot(MarketChange::Removed { id: 1 });
        assert!(!m.dirty);
        assert_eq!(m.offers, vec![own, lot(2, 5), lot(4, 5), reviewed.clone()]);
        m.update_lot(MarketChange::Removed { id: 3 });
        assert!(m.dirty && !m.offers.contains(&reviewed));
        assert!(matches!(&m.view, View::Buy(o) if *o==reviewed));
        assert!(m.per_item && m.query == "basil" && m.page == 1);
        m.open_chest("chest".into(), true);
        m.update_lot(MarketChange::Listed { offer: lot(8, 3) });
        assert!(m.offers.is_empty() && m.pending);
        m.close();
        m.update_lot(MarketChange::Listed { offer: lot(9, 4) });
        assert!(m.offers.is_empty());
    }

    #[test]
    fn unit_prices_distinguish_exact_and_rounded_lots() {
        assert_eq!(unit_quote(9999, 1), "9999 baht each");
        assert_eq!(unit_quote(6, 3), "2 baht each");
        assert_eq!(unit_quote(3, 2), "1.50 baht each");
        assert_eq!(unit_quote(5, 3), "About 1.67 baht each");
        assert_eq!(unit_quote(1, 99), "About 0.01 baht each");
    }

    #[test]
    fn sale_updates_only_the_sellers_row_without_closing_the_current_page() {
        let mut m = Market::default();
        m.start("exchange_counter".into());
        let lot = Offer {
            id: 1,
            item: "holy_basil".into(),
            quantity: 2,
            price: 4,
            mine: true,
            sold: false,
        };
        m.receive(
            vec![
                lot.clone(),
                Offer {
                    id: 2,
                    ..lot.clone()
                },
            ],
            String::new(),
        );
        m.view = View::Mine;
        m.dirty = false;
        let sale = Offer { sold: true, ..lot };
        m.sold(std::slice::from_ref(&sale));
        assert!(m.dirty && matches!(m.view, View::Mine));
        assert!(m.offers[0].sold && !m.offers[1].sold);
        m.dirty = false;
        m.sold(&[sale]);
        assert!(!m.dirty);
    }
}
