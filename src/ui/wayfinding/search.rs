mod saved;
use super::*;
use crate::chart::search::{GROVES, KEY, Place, Service, index, matches, nearby};
use bevy::input::keyboard::KeyboardInput;

const ROWS: usize = crate::protocol::BOOKMARK_SLOTS;
#[derive(Component)]
pub(crate) struct SearchPanel;
#[derive(Component)]
pub(crate) struct SearchRing;
#[derive(Component)]
pub(crate) enum Part {
    Open,
    Saved,
    Input,
    Result(usize),
    Footer,
}

pub(super) enum Focus {
    Index(usize),
    Saved(usize, Place),
    Meeting {
        revision: u64,
        place: Place,
        live: Option<u64>,
    },
}

#[derive(Default, Resource)]
pub(crate) struct Search {
    pub(super) places: Vec<Place>,
    icons: Vec<(Service, Handle<Image>)>,
    counters: Vec<Option<usize>>,
    saved: Option<saved::Saved>,
    query: String,
    results: Vec<usize>,
    selected: usize,
    pub open: bool,
    pub consumed: bool,
    pub(super) focus: Option<Focus>,
    pub pending: bool,
    category: Option<Service>,
    // Keep a stable order while the player walks or a trader moves.
    locations: Vec<usize>,
    location: usize,
}

impl Search {
    pub(super) fn symbol(&self, default: Option<Service>, level: u8) -> Option<&Handle<Image>> {
        if level < 4 && self.category.is_none() {
            return None;
        }
        let service = self.category.or(default)?;
        self.icons
            .iter()
            .find(|(s, _)| *s == service)
            .map(|(_, image)| image)
    }

    pub(super) fn clear_key(&mut self) {
        self.category = None;
        self.locations.clear();
        self.location = 0;
    }

    pub(super) fn includes(&self, object: usize) -> bool {
        if let Some(selected) = self.focused().and_then(|p| p.object) {
            if object == selected {
                return true;
            }
            if self.counters[selected] == Some(object) {
                return false;
            }
        }
        if self.counters[object].is_some() {
            return false;
        }
        self.category.is_none()
            || self
                .locations
                .iter()
                .any(|&i| self.places[i].object == Some(object))
    }

    pub(super) fn caption(&self, db: &ContentDatabase, network: &NetworkClient) -> Option<String> {
        let category = self.category?;
        let (place, point) = self.target(db, network)?;
        if category == GROVES
            && let Some(grove) = &place.grove
        {
            return Some(format!(
                "{}/{}   {} ×{}   /   {}   /   Woodcutting {}   /   {}",
                self.location + 1,
                self.locations.len(),
                place.name,
                grove.trees,
                place.area,
                grove.level,
                grove.tool.as_deref().unwrap_or("By hand")
            ));
        }
        let area = db
            .world
            .districts
            .iter()
            .filter(|d| {
                let [l, t, r, b] = d.bounds;
                Rect::new(l, t, r, b).contains(point)
            })
            .min_by_key(|d| d.city)
            .map_or_else(
                || place.area.trim_start_matches("Quest · "),
                |d| d.name.as_str(),
            );
        Some(format!(
            "{} of {}    |    {}    /    {}    |    Click again for next",
            self.location + 1,
            self.locations.len(),
            place.name,
            area
        ))
    }

    fn browse(&mut self, service: Service, here: Vec2, back: bool) {
        if self.category != Some(service) {
            self.locations = nearby(&self.places, service, here);
            self.locations.retain(|&i| {
                self.places[i]
                    .object
                    .is_none_or(|o| self.counters[o].is_none())
            });
            self.category = Some(service);
            self.location = 0;
        } else if !self.locations.is_empty() {
            let n = self.locations.len();
            self.location = (self.location + if back { n - 1 } else { 1 }) % n;
        }
        self.focus = self.locations.get(self.location).copied().map(Focus::Index);
        self.pending = self.focus.is_some();
    }

    pub(crate) fn best(&self, id: &str, buy: bool) -> Option<u32> {
        self.places
            .iter()
            .filter_map(|p| p.price.as_ref())
            .filter(|q| q.item == id && q.buy == buy)
            .map(|q| q.unit)
            .reduce(|a, b| if buy { a.min(b) } else { a.max(b) })
    }

    pub(crate) fn compare(&mut self, id: &str, buy: bool, here: Vec2) {
        let Some(quote) = self
            .places
            .iter()
            .filter_map(|p| p.price.as_ref())
            .find(|q| q.item == id && q.buy == buy)
        else {
            return;
        };
        let verb = if buy { "Buy" } else { "Sell" };
        self.saved = None;
        self.query = format!("{verb} {}", quote.name);
        self.open = true;
        self.refresh(here);
        self.results
            .retain(|&i| self.places[i].price.as_ref().is_some_and(|q| q.item == id));
    }

    pub(crate) fn nearest_bank(&self, here: Vec2) -> Option<(usize, &str)> {
        let index = *nearby(&self.places, Service::Bank, here).first()?;
        let place = &self.places[index];
        Some((place.object?, &place.area))
    }

    pub(super) fn focused(&self) -> Option<&Place> {
        match self.focus.as_ref()? {
            Focus::Index(i) => self.places.get(*i),
            Focus::Meeting { place, .. } | Focus::Saved(_, place) => Some(place),
        }
    }

    pub(crate) fn focus_destination(
        &mut self,
        destination: crate::chat::Destination,
        revision: u64,
        name: String,
        chat: &crate::chat::Chat,
    ) -> bool {
        use crate::chat::Destination;
        let (point, live) = match destination {
            Destination::Object(index) => return self.focus_object(index),
            Destination::Spot { point, .. } => (Vec2::from_array(point), None),
            Destination::Live(id) => {
                let Some(&point) = chat.live.get(&id) else {
                    return false;
                };
                (point, Some(id))
            }
        };
        self.clear_key();
        self.focus = Some(Focus::Meeting {
            revision,
            place: Place::meeting(name, point),
            live,
        });
        self.pending = true;
        self.open = false;
        true
    }

    fn focus_object(&mut self, object: usize) -> bool {
        let Some(index) = self.places.iter().position(|p| p.object == Some(object)) else {
            return false;
        };
        self.clear_key();
        self.focus = Some(Focus::Index(index));
        self.pending = true;
        self.open = false;
        true
    }
    fn refresh(&mut self, here: Vec2) {
        self.results = matches(&self.places, &self.query, here);
        self.selected = 0;
    }
    fn begin_saved(&mut self) {
        self.saved = Some(default());
        self.open = true;
        self.consumed = true;
    }
    fn begin(&mut self, here: Vec2) {
        self.saved = None;
        self.open = true;
        self.query.clear();
        self.refresh(here);
    }
    fn choose(&mut self, row: usize) {
        if let Some(&index) = self.results.get(row) {
            self.clear_key();
            self.focus = Some(Focus::Index(index));
            self.pending = true;
            self.open = false;
        }
    }
    pub(super) fn target(
        &self,
        db: &ContentDatabase,
        network: &NetworkClient,
    ) -> Option<(&Place, Vec2)> {
        let place = self.focused()?;
        let point = place
            .object
            .and_then(|i| network.npcs.get(&db.world.objects[i].id))
            .copied()
            .map(Vec2::from_array)
            .unwrap_or(place.point);
        Some((place, point))
    }
}

pub(super) fn setup(
    commands: &mut Commands,
    db: &ContentDatabase,
    assets: &AssetServer,
) -> Vec<Option<Service>> {
    let places = index(&db.world, &db.game);
    let symbols = crate::chart::search::symbols(&places, db.world.objects.len());
    commands.insert_resource(Search {
        counters: crate::chart::search::shared_counters(&db.world, &db.game),
        places,
        icons: KEY
            .into_iter()
            .map(|(s, _, path)| (s, assets.load(path)))
            .collect(),
        ..default()
    });
    symbols
}

#[derive(Component)]
pub(crate) struct KeyButton(Option<Service>);

pub(super) fn legend(root: &mut ChildSpawnerCommands, assets: &AssetServer) {
    root.spawn(Node {
        width: px(600),
        height: px(32),
        column_gap: px(2),
        ..default()
    })
    .with_children(|row| {
        for (service, title, icon) in
            std::iter::once((None, "All", None)).chain(KEY.map(|(s, t, i)| (Some(s), t, Some(i))))
        {
            row.spawn((
                KeyButton(service),
                RelativeCursorPosition::default(),
                Node {
                    flex_grow: 1.,
                    height: px(32),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(2),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(INK),
                BorderColor::all(Color::srgb(0.47, 0.32, 0.16)),
            ))
            .with_children(|button| {
                if let Some(path) = icon {
                    button.spawn((
                        ImageNode::new(assets.load(path)),
                        Node {
                            width: px(18),
                            height: px(18),
                            ..default()
                        },
                    ));
                }
                button.spawn(lettering(assets, title, 14., CREAM, true));
            });
        }
    });
}

pub(crate) fn key_input(
    mut search: ResMut<Search>,
    chat: Res<crate::chat::Chat>,
    atlas: Single<&Node, With<Atlas>>,
    buttons: Res<ButtonInput<MouseButton>>,
    player: Single<&Transform, With<Player>>,
    mut keys: Query<(&KeyButton, &RelativeCursorPosition, &mut BackgroundColor)>,
) {
    if atlas.display == Display::None {
        return;
    }
    if let Some(Focus::Meeting {
        revision,
        place,
        live,
    }) = &mut search.focus
    {
        let point = live.and_then(|id| chat.live.get(&id));
        if *revision != chat.revision
            || chat.members.is_empty()
            || (live.is_some() && point.is_none())
        {
            search.focus = None;
            search.pending = false;
        } else if let Some(&next) = point {
            place.point = next;
        }
    }
    let right = buttons.just_pressed(MouseButton::Right);
    if !search.consumed
        && !search.open
        && (right || buttons.just_pressed(MouseButton::Left))
        && let Some((key, _, _)) = keys.iter().find(|(_, c, _)| c.cursor_over())
    {
        search.consumed = true;
        if let Some(service) = key.0 {
            search.browse(service, player.translation.xz(), right);
        } else {
            search.clear_key();
            search.focus = None;
            search.pending = false;
        }
    }
    for (key, c, mut bg) in &mut keys {
        bg.set_if_neq(BackgroundColor(if c.cursor_over() {
            Color::srgb(0.46, 0.22, 0.09)
        } else if key.0 == search.category {
            Color::srgb(0.04, 0.32, 0.28)
        } else {
            Color::srgb(0.19, 0.12, 0.075)
        }));
    }
}

pub(super) fn panel(root: &mut ChildSpawnerCommands, assets: &AssetServer) {
    root.spawn((
        SearchPanel,
        ZIndex(12),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(59),
            left: px(62),
            width: px(510),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(2)),
            row_gap: px(5),
            ..default()
        },
        BorderColor::all(GOLD),
        BackgroundColor(Color::srgb(0.13, 0.076, 0.055)),
    ))
    .with_children(|p| {
        p.spawn((
            Part::Input,
            lettering(assets, "", 20., GOLD, true),
            Node {
                padding: UiRect::all(px(7)),
                ..default()
            },
            BackgroundColor(INK),
        ));
        for i in 0..ROWS {
            p.spawn((
                Part::Result(i),
                RelativeCursorPosition::default(),
                Node {
                    padding: UiRect::axes(px(10), px(6)),
                    ..default()
                },
                BackgroundColor(INK),
                lettering(assets, "", 17., CREAM, true),
            ));
        }
        p.spawn((Part::Footer, lettering(assets, "", 15., GOLD, false)));
    });
}

pub(crate) fn keyboard(
    session: Res<GameSession>,
    mut search: ResMut<Search>,
    atlas: Single<&Node, With<Atlas>>,
    player: Single<&Transform, With<Player>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut input: MessageReader<KeyboardInput>,
) {
    search.consumed = false;
    if atlas.display == Display::None {
        input.clear();
        search.open = false;
        search.clear_key();
        search.focus = None;
        search.pending = false;
        return;
    }
    let here = player.translation.xz();
    search.consumed = search.open;
    for event in input.read().filter(|e| e.state.is_pressed()) {
        if !search.open {
            if event.key_code == KeyCode::KeyB && !event.repeat {
                search.begin_saved();
            } else if event.key_code == KeyCode::Slash && !event.repeat {
                search.begin(here);
                search.consumed = true;
            }
            continue;
        }
        if let Some(saved) = &mut search.saved {
            if saved.key(event, &session.state) {
                search.open = false;
            }
            continue;
        }
        let n = search.results.len().max(1);
        match event.key_code {
            KeyCode::Escape => search.open = false,
            KeyCode::Enter | KeyCode::NumpadEnter => {
                let index = search.selected;
                search.choose(index);
            }
            KeyCode::ArrowUp => search.selected = (search.selected + n - 1) % n,
            KeyCode::ArrowDown => search.selected = (search.selected + 1) % n,
            KeyCode::Backspace => {
                search.query.pop();
                search.refresh(here);
            }
            _ => {
                if let Some(text) = &event.text {
                    let room = 32usize.saturating_sub(search.query.chars().count());
                    search
                        .query
                        .extend(text.chars().filter(|c| !c.is_control()).take(room));
                    search.refresh(here);
                }
            }
        }
    }
    if search.consumed {
        keys.reset_all();
    }
}

pub(crate) fn display(
    db: Res<ContentDatabase>,
    network: Res<NetworkClient>,
    mut session: ResMut<GameSession>,
    mut search: ResMut<Search>,
    atlas: Single<&Node, With<Atlas>>,
    mut panel: Single<&mut Node, (With<SearchPanel>, Without<Atlas>, Without<Part>)>,
    buttons: Res<ButtonInput<MouseButton>>,
    player: Single<&Transform, With<Player>>,
    mut rows: Query<
        (
            &Part,
            Option<&RelativeCursorPosition>,
            &mut Text,
            &mut Node,
            Option<&mut BackgroundColor>,
        ),
        Without<Atlas>,
    >,
) {
    if atlas.display == Display::None {
        return;
    }
    if let Some(Focus::Saved(slot, place)) = &search.focus
        && !session
            .state
            .bookmark(*slot)
            .is_some_and(|b| b.name == place.name && b.point == place.point.to_array())
    {
        search.focus = None;
        search.pending = false;
    }
    let here = player.translation.xz();
    let left = buttons.just_pressed(MouseButton::Left);
    let right = buttons.just_pressed(MouseButton::Right);
    let over = (left || right)
        .then(|| {
            rows.iter()
                .find(|(_, c, ..)| c.is_some_and(|c| c.cursor_over()))
                .map(|(p, ..)| p)
        })
        .flatten();
    if matches!(over, Some(Part::Saved)) && left {
        search.begin_saved();
    } else if matches!(over, Some(Part::Open)) && left {
        search.begin(here);
        search.consumed = true;
    } else if search.open {
        search.consumed = true;
        let click = match over {
            Some(Part::Result(i)) => Some(*i),
            _ => None,
        };
        if (left || right) && click.is_none() {
            search.open = false;
        } else if let Some(saved) = &mut search.saved {
            if let Some((slot, place)) =
                saved.activate(click, right, &mut session, &network, &db, here)
            {
                search.clear_key();
                search.focus = Some(Focus::Saved(slot, place));
                search.pending = true;
                search.open = false;
            }
        } else if let Some(i) = click {
            if left {
                let row = search.selected / ROWS * ROWS + i;
                search.choose(row);
            } else {
                search.open = false;
            }
        }
    }
    let show = if search.open {
        Display::Flex
    } else {
        Display::None
    };
    if panel.display != show {
        panel.display = show;
    }
    if !search.open {
        return;
    }
    for (part, cursor, mut text, mut node, bg) in &mut rows {
        let value = match part {
            Part::Open | Part::Saved => continue,
            _ if search.saved.is_some() => {
                let saved = search.saved.as_ref().unwrap();
                if let Part::Result(i) = part {
                    if *i > session.state.bookmarks.len() {
                        if node.display != Display::None {
                            node.display = Display::None;
                        }
                        continue;
                    }
                    if node.display != Display::Flex {
                        node.display = Display::Flex;
                    }
                    if let Some(mut bg) = bg {
                        bg.set_if_neq(BackgroundColor(
                            saved.tint(*i, cursor.is_some_and(|c| c.cursor_over())),
                        ));
                    }
                }
                saved.row(part, &session.state, &db, here)
            }
            Part::Input if search.query.is_empty() => {
                "Find a place or quest, or type “buy tea” or “sell basket”…".into()
            }
            Part::Input => format!("Find   /   {}|", search.query),
            Part::Footer if search.results.is_empty() => {
                "No matches. Try a shorter name or press Esc.".into()
            }
            Part::Footer => format!(
                "{} of {}     Up / Down to browse     Enter to centre     Esc to cancel",
                search.selected + 1,
                search.results.len()
            ),
            Part::Result(i) => {
                let row = search.selected / ROWS * ROWS + i;
                let Some(&index) = search.results.get(row) else {
                    if node.display != Display::None {
                        node.display = Display::None;
                    }
                    continue;
                };
                if node.display != Display::Flex {
                    node.display = Display::Flex;
                }
                if let Some(mut bg) = bg {
                    bg.set_if_neq(BackgroundColor(
                        if cursor.is_some_and(|c| c.cursor_over()) {
                            Color::srgb(0.46, 0.22, 0.09)
                        } else if row == search.selected {
                            Color::srgb(0.04, 0.32, 0.28)
                        } else {
                            INK
                        },
                    ));
                }
                let place = &search.places[index];
                if let Some(quote) = &place.price {
                    use crate::chart::search::TradeMode;
                    let mode = match quote.mode {
                        TradeMode::Bulk => "Bulk",
                        TradeMode::RightClick => "Right-click",
                        TradeMode::Dialogue => "Talk",
                    };
                    format!(
                        "{} baht   /   {}   /   {}   /   {mode}   /   {:.0} units",
                        quote.unit,
                        quote.name,
                        place.name,
                        here.distance(place.point)
                    )
                } else {
                    format!(
                        "{}    /    {}    /    {:.0} units",
                        place.name,
                        place.area,
                        here.distance(place.point)
                    )
                }
            }
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

pub(crate) fn highlight(
    search: Res<Search>,
    chart: Res<ChartState>,
    db: Res<ContentDatabase>,
    network: Res<NetworkClient>,
    mut ring: Single<&mut Node, With<SearchRing>>,
) {
    let area = chart.view.rect(map_rect(&db.world));
    let point = search
        .target(&db, &network)
        .map(|(_, p)| p)
        .filter(|p| area.contains(*p));
    let Some(p) = point else {
        if ring.display != Display::None {
            ring.display = Display::None;
        }
        return;
    };
    let pos = chart_node((p - area.min) / area.size());
    if ring.display != Display::Flex || ring.left != pos.left || ring.top != pos.top {
        ring.display = Display::Flex;
        ring.left = pos.left;
        ring.top = pos.top;
    }
}
