use super::*;
use crate::chart::search::{Place, index, matches};
use bevy::input::keyboard::KeyboardInput;

const ROWS: usize = 6;
#[derive(Component)]
pub(crate) struct SearchPanel;
#[derive(Component)]
pub(crate) struct SearchRing;
#[derive(Component)]
pub(crate) enum Part {
    Open,
    Input,
    Result(usize),
    Footer,
}

#[derive(Default, Resource)]
pub(crate) struct Search {
    pub(super) places: Vec<Place>,
    query: String,
    results: Vec<usize>,
    selected: usize,
    pub open: bool,
    pub consumed: bool,
    pub focus: Option<usize>,
    pub pending: bool,
}

impl Search {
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
        self.query = format!("{verb} {}", quote.name);
        self.open = true;
        self.refresh(here);
        self.results
            .retain(|&i| self.places[i].price.as_ref().is_some_and(|q| q.item == id));
    }

    pub(crate) fn focus_object(&mut self, object: usize) -> bool {
        let Some(index) = self.places.iter().position(|p| p.object == Some(object)) else {
            return false;
        };
        self.focus = Some(index);
        self.pending = true;
        self.open = false;
        true
    }
    fn refresh(&mut self, here: Vec2) {
        self.results = matches(&self.places, &self.query, here);
        self.selected = 0;
    }
    fn begin(&mut self, here: Vec2) {
        self.open = true;
        self.query.clear();
        self.refresh(here);
    }
    fn choose(&mut self, row: usize) {
        if let Some(&index) = self.results.get(row) {
            self.focus = Some(index);
            self.pending = true;
            self.open = false;
        }
    }
    pub(super) fn target(
        &self,
        db: &ContentDatabase,
        network: &NetworkClient,
    ) -> Option<(&Place, Vec2)> {
        let place = &self.places[self.focus?];
        let point = place
            .object
            .and_then(|i| network.npcs.get(&db.world.objects[i].id))
            .copied()
            .map(Vec2::from_array)
            .unwrap_or(place.point);
        Some((place, point))
    }
}

pub(super) fn setup(commands: &mut Commands, db: &ContentDatabase) {
    commands.insert_resource(Search {
        places: index(&db.world, &db.game),
        ..default()
    });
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
        search.focus = None;
        search.pending = false;
        return;
    }
    let here = player.translation.xz();
    search.consumed = search.open;
    for event in input.read().filter(|e| e.state.is_pressed()) {
        if !search.open {
            if event.key_code == KeyCode::Slash && !event.repeat {
                search.begin(here);
                search.consumed = true;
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
    let here = player.translation.xz();
    let left = buttons.just_pressed(MouseButton::Left);
    if left || buttons.just_pressed(MouseButton::Right) {
        let over = rows
            .iter()
            .find(|(_, c, ..)| c.is_some_and(|c| c.cursor_over()))
            .map(|(part, ..)| part);
        if search.open {
            search.consumed = true;
            if let Some(Part::Result(i)) = over
                && left
            {
                let row = search.selected / ROWS * ROWS + i;
                search.choose(row);
            } else {
                search.open = false;
            }
        } else if matches!(over, Some(Part::Open)) {
            search.begin(here);
            search.consumed = true;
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
            Part::Open => continue,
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
