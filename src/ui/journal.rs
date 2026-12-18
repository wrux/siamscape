mod book;
mod supplies;
use super::*;
use crate::navigation::Stop;
pub(super) use book::book_x;
use book::{Book, Filter, View};
pub(super) use supplies::Withdrawal;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Source {
    Quest(usize),
    Training(usize, usize),
    Recipe(usize, usize),
}

impl Source {
    pub(super) fn supply<'a>(
        self,
        db: &'a ContentDatabase,
        session: &GameSession,
    ) -> Option<&'a crate::content::QuestSupply> {
        let Self::Quest(i) = self else { return None };
        let q = db.game.quests.get(i)?;
        let state = &session.state;
        if state.quests.get(&q.id)?.as_str() != "started" {
            return None;
        }
        q.missing_supply(
            state.quest_steps.get(&q.id).copied().unwrap_or_default(),
            &state.inventory,
        )
    }

    pub(super) fn recipe(self, db: &ContentDatabase) -> Option<Self> {
        let Self::Training(object, action) = self else {
            return None;
        };
        db.game.recipe_chain(
            &db.world.objects[object].id,
            &db.game.interactions[action].id,
        )?;
        Some(Self::Recipe(object, action))
    }

    pub(super) fn stop(
        self,
        db: &ContentDatabase,
        session: &GameSession,
        previous: Option<Stop>,
    ) -> Option<Stop> {
        let (primary, action) = match self {
            Self::Training(i, action) => {
                db.game.training_step(&db.world, &session.work, i, action)?
            }
            Self::Recipe(i, action) => db.game.ingredient(&db.world, &session.state, i, action)?,
            Self::Quest(_) => {
                let primary = self.object(db, &session.state)?;
                let object = &db.world.objects[primary];
                let action = self
                    .supply(db, session)
                    .and_then(|s| db.game.producer(object, s))
                    .or_else(|| {
                        let id = object.interaction.as_ref()?;
                        db.game.interactions.iter().position(|a| &a.id == id)
                    })?;
                (primary, action)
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

    // A supplies pin remembers the recipe, even while its next stop is a chest.
    // Keep direct training visits exact so a player can always inspect a station.
    fn route(
        self,
        db: &ContentDatabase,
        session: &GameSession,
        previous: Option<Stop>,
        nearest_bank: impl FnOnce() -> Option<usize>,
    ) -> Option<(Stop, Option<Withdrawal>)> {
        let stop = self.stop(db, session, previous)?;
        if let Some(withdrawal) = self.withdrawal(db, session, stop.action)
            && let Some(bank) = nearest_bank()
            && let Some(obj) = db.world.objects.get(bank)
            && let Some(action) = db.game.interactions.iter().position(|a| {
                a.storage
                    && (obj.interaction.as_ref() == Some(&a.id) || obj.alternatives.contains(&a.id))
            })
        {
            return Some((
                Stop {
                    primary: bank,
                    chosen: bank,
                    action,
                },
                Some(withdrawal),
            ));
        }
        Some((stop, None))
    }

    pub(super) fn object(
        self,
        db: &ContentDatabase,
        state: &crate::protocol::PlayerGameState,
    ) -> Option<usize> {
        match self {
            Self::Training(i, _) => Some(i),
            Self::Recipe(i, a) => db
                .game
                .ingredient(&db.world, state, i, a)
                .map(|(object, _)| object),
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
    pub(super) withdrawal: Option<Withdrawal>,
    pub(super) source: Option<Source>,
    pub radius: f32,
    pub point: Option<Vec2>,
    pub name: String,
}

impl Tracking {
    pub(crate) fn tracks_quest(&self, index: usize) -> bool {
        self.source == Some(Source::Quest(index))
    }
    pub(crate) fn toggle_quest(&mut self, index: usize) {
        let source = Source::Quest(index);
        if self.source == Some(source) {
            *self = Self::default();
        } else {
            *self = Self {
                source: Some(source),
                ..default()
            };
        }
    }

    pub(crate) fn pin_supplies(&mut self, station: usize, action: usize) {
        *self = Self {
            source: Some(Source::Recipe(station, action)),
            ..default()
        };
    }

    pub(crate) fn pin_training(&mut self, stop: Stop) {
        self.source = Some(Source::Training(stop.primary, stop.action));
        self.station = Some(stop);
        self.withdrawal = None;
    }

    pub(crate) fn resident<'a>(
        &self,
        db: &'a ContentDatabase,
        state: &crate::protocol::PlayerGameState,
    ) -> Option<&'a str> {
        if self.withdrawal.is_some() {
            return None;
        }
        let obj = db.world.objects.get(self.source?.object(db, state)?)?;
        obj.patrol.as_ref().map(|_| obj.id.as_str())
    }
}

const COMPLETE: Color = Color::srgb(0.72, 0.9, 0.47);
const SIZE: usize = 3;
const SELECTED: Color = Color::srgb(0.39, 0.19, 0.09);

#[derive(Component, Clone, Copy)]
pub(super) enum Entry {
    Show(View),
    Browse(Filter),
    Collection,
    Heading,
    Name,
    Combat,
    Level,
    Experience,
    Session,
    Stamps,
    Progress,
    Previous,
    Next,
    Title(usize),
    Detail,
    Track,
    Walk,
}

fn button(p: &mut ChildSpawnerCommands, entry: Entry, title: &str, assets: &AssetServer) {
    let mut control = p.spawn((
        entry,
        if matches!(entry, Entry::Show(_)) {
            TextLayout::justify(Justify::Center)
        } else {
            TextLayout::default()
        },
        RelativeCursorPosition::default(),
        Node {
            // A text node with an icon child loses its intrinsic text height.
            min_height: if matches!(entry, Entry::Title(_)) {
                px(29)
            } else {
                Val::Auto
            },
            flex_grow: if matches!(entry, Entry::Show(_)) {
                1.
            } else {
                0.
            },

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
    if let Entry::Title(row) = entry {
        control.with_child((
            Section::ItemIcon(row),
            ImageNode::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: px(4),
                top: px(1),
                width: px(22),
                height: px(22),
                ..default()
            },
        ));
    }
}
#[derive(Component)]
pub(super) enum Section {
    ItemIcon(usize),
    Journal,
    Profile,
    Progress,
}
#[derive(Component)]
pub(super) struct SummaryRow(Entry, &'static str);

const ROW: Color = Color::srgba(0.08, 0.045, 0.025, 0.55);

fn profile(p: &mut ChildSpawnerCommands, assets: &AssetServer) {
    p.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        },
        children![
            (
                ImageNode::new(assets.load("ui/dance-fan.png")),
                Node {
                    width: px(32),
                    height: px(32),
                    ..default()
                }
            ),
            (
                Entry::Name,
                lettering(assets, "", 21., GOLD, true),
                TextLayout::no_wrap()
            )
        ],
    ));
    for (icon, title, entry, hint) in [
        (
            "hud-fist",
            "Combat level",
            Entry::Combat,
            "Open combat options",
        ),
        ("skills", "Total level", Entry::Level, "Show skill levels"),
        (
            "inscription",
            "Total XP",
            Entry::Experience,
            "Show skill levels and XP",
        ),
        (
            "boat-lantern",
            "Session XP",
            Entry::Session,
            "Show session gains by skill",
        ),
        (
            "quests",
            "Quests completed",
            Entry::Progress,
            "Show all quests",
        ),
        ("hud-globe", "City diary", Entry::Stamps, "Show city diary"),
    ] {
        p.spawn((
            SummaryRow(entry, hint),
            RelativeCursorPosition::default(),
            Node {
                align_items: AlignItems::Center,
                column_gap: px(5),
                height: px(22),
                padding: UiRect::horizontal(px(6)),
                ..default()
            },
            BackgroundColor(ROW),
            children![
                (
                    ImageNode::new(assets.load(format!("ui/{icon}.png"))),
                    Node {
                        width: px(22),
                        height: px(22),
                        ..default()
                    }
                ),
                lettering(assets, title, 16., CREAM, true),
                (
                    entry,
                    lettering(assets, "", 17., GOLD, true),
                    Node {
                        margin: UiRect::left(Val::Auto),
                        ..default()
                    }
                ),
                lettering(assets, ">", 15., CREAM, true)
            ],
        ));
    }
    p.spawn((
        Node {
            height: px(8),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.55, 0.4, 0.2)),
        BackgroundColor(INK),
        children![(
            Section::Progress,
            Node {
                width: px(0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(COMPLETE)
        )],
    ));
    button(p, Entry::Collection, "", assets);
    for filter in [Filter::Active, Filter::New, Filter::Completed] {
        button(p, Entry::Browse(filter), "", assets);
    }
}

pub(super) fn setup(commands: &mut Commands, pane: Entity, count: usize, assets: &AssetServer) {
    commands.entity(pane).with_children(|p| {
        p.spawn(Node {
            column_gap: px(5),
            ..default()
        })
        .with_children(|row| {
            button(row, Entry::Show(View::Quests), "Quests", assets);
            button(row, Entry::Show(View::Character), "Character", assets);
            button(row, Entry::Show(View::Diary), "Diary", assets);
        });
        let column = |display, gap| Node {
            display,
            flex_direction: FlexDirection::Column,
            row_gap: px(gap),
            ..default()
        };
        p.spawn((Section::Profile, column(Display::None, 2.)))
            .with_children(|p| profile(p, assets));
        p.spawn((Section::Journal, column(Display::Flex, 5.)))
            .with_children(|p| {
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|p| {
                    p.spawn((Entry::Heading, lettering(assets, "", 17., GOLD, true)));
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
    });
}
impl Book {
    fn open(&mut self, request: quest_marks::OpenJournal) {
        use quest_marks::OpenJournal;
        match request {
            OpenJournal::None => (),
            OpenJournal::Quest(index) => self.focus(index),
            OpenJournal::Collection(index) => {
                self.view = View::Collection;
                self.item = index;
            }
            OpenJournal::Diary(index) => {
                self.view = View::Diary;
                self.stamp = index;
            }
        }
    }

    fn selected_source(&mut self, db: &ContentDatabase) -> Option<Source> {
        if self.view == View::Collection {
            if self.item_route.is_none_or(|(i, _)| i != self.item) {
                self.item_route =
                    Some((self.item, Self::item_source(&db.game, &db.world, self.item)));
            }
            let (o, a) = self.item_route?.1?;
            let source = Source::Training(o, a);
            return Some(source.recipe(db).unwrap_or(source));
        }
        if self.view != View::Diary {
            return Some(Source::Quest(self.selected));
        }
        let task = db.game.diary.get(self.stamp)?;
        let object = db.world.objects.iter().position(|o| o.id == task.at)?;
        let action = db
            .game
            .interactions
            .iter()
            .position(|d| d.id == task.action)?;
        // A stamp earned by advancing a quest requires its preceding stops.
        // Share the quest pin so navigation, trial resets and login agree.
        for effect in &db.game.interactions[action].actions {
            if let crate::content::GameAction::AdvanceQuest { quest_id, .. } = effect
                && let Some(index) = db.game.quests.iter().position(|q| q.id == *quest_id)
            {
                return Some(Source::Quest(index));
            }
        }
        let training = Source::Training(object, action);
        Some(training.recipe(db).unwrap_or(training))
    }

    // The caller supplies a visible row, or the start of a nonempty page.
    fn select_row(&mut self, row: usize) {
        match self.view {
            View::Collection => self.item = row,
            View::Diary => self.stamp = row,
            View::Quests => {
                if let Some(&index) = self.visible.get(row) {
                    self.selected = index;
                }
            }
            View::Character => (),
        }
    }

    fn pagination(&self, count: usize, items: usize) -> (usize, usize) {
        if self.view == View::Collection {
            (self.item / SIZE, items.div_ceil(SIZE).max(1))
        } else if self.view == View::Diary {
            (self.stamp / SIZE, count.div_ceil(SIZE).max(1))
        } else {
            (self.page(SIZE), self.visible.len().div_ceil(SIZE).max(1))
        }
    }
}

pub(super) fn update(
    (mut page, mut grid, wheel): (
        ResMut<Page>,
        ResMut<training_grid::SessionView>,
        Res<wheel::Wheel>,
    ),
    content: Res<ContentDatabase>,
    session: Res<GameSession>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<crate::pointer::Menu>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    (network, gains, search): (
        Res<NetworkClient>,
        Res<gains::Tracking>,
        Res<wayfinding::search::Search>,
    ),
    (mut book, mut request): (Local<Book>, ResMut<quest_marks::OpenJournal>),
    assets: Res<AssetServer>,
    mut sections: Query<(&Section, &mut Node, Option<&mut ImageNode>), Without<Entry>>,
    mut tracking: ResMut<Tracking>,
    mut target: ResMut<crate::game::MoveTarget>,
    mut pending: ResMut<crate::game::PendingInteraction>,
    player: Single<&Transform, With<Player>>,
    residents: Query<
        (&crate::world::WorldInteractable, &Transform),
        With<crate::navigation::Patrol>,
    >,
    (mut rows, mut entries): (
        Query<(&SummaryRow, &RelativeCursorPosition, &mut BackgroundColor), Without<Entry>>,
        Query<(
            &Entry,
            &mut Text,
            &mut TextColor,
            &mut Node,
            Option<(&RelativeCursorPosition, &mut BackgroundColor)>,
        )>,
    ),
) {
    let quests = &content.game.quests;
    let tracking_choice = tracking.station;
    let destination = |source: Source| {
        let (station, withdrawal) = source.route(&content, &session, tracking_choice, || {
            search
                .nearest_bank(player.translation.xz())
                .map(|(index, _)| index)
        })?;
        let obj = &content.world.objects[station.chosen];
        let point = residents
            .iter()
            .find(|(npc, _)| npc.object_id == obj.id)
            .map_or(Vec3::from_array(obj.position), |(_, t)| t.translation);
        Some((obj, point, station, withdrawal))
    };
    if let Some(source) = tracking.source {
        if let Some((obj, point, station, withdrawal)) = destination(source) {
            tracking.station = Some(station);
            tracking.withdrawal = withdrawal;
            tracking.point = Some(point.xz());
            tracking.radius = obj.collision_radius;
            if tracking.name != obj.name {
                tracking.name.clone_from(&obj.name);
            }
        } else {
            *tracking = default();
        }
    }
    if *page != Page::Quests {
        return;
    }
    if !matches!(*request, quest_marks::OpenJournal::None) {
        book.open(std::mem::take(&mut *request));
    }
    let state = &session.state;
    book.refresh(state, quests);
    let diary = &content.game.diary;
    let items = &content.game.items;
    let stamps = || {
        diary
            .iter()
            .filter(|task| state.diary_stamps.contains(&task.action))
            .count()
    };
    let collected = || {
        items
            .iter()
            .filter(|item| state.collected.contains(&item.id))
            .count()
    };
    let (current, pages) = book.pagination(diary.len(), items.len());
    let available = !menu.consumed && menu.root.is_none();
    let mut navigated = false;
    if available && wheel.journal != 0 {
        let next = current.saturating_add_signed(wheel.journal).min(pages - 1);
        if next != current {
            book.select_row(next * SIZE);
            navigated = true;
        }
    }
    if book.view == View::Character {
        for (row, cursor, mut bg) in &mut rows {
            let hovered = available && cursor.cursor_over();
            bg.set_if_neq(BackgroundColor(if hovered { SELECTED } else { ROW }));
            if !hovered {
                continue;
            }
            feedback.interactive = true;
            feedback.hint = Some(row.1.into());
            if mouse.just_pressed(MouseButton::Left) {
                match row.0 {
                    Entry::Combat => *page = Page::Combat,
                    Entry::Level | Entry::Experience | Entry::Session => {
                        grid.0 = matches!(row.0, Entry::Session);
                        *page = Page::Skills;
                    }
                    Entry::Progress => {
                        book.filter = Filter::All;
                        book.view = View::Quests;
                        book.refresh(state, quests);
                    }
                    Entry::Stamps => book.view = View::Diary,
                    _ => continue,
                }
                navigated = true;
            }
        }
    }
    if available && !navigated {
        for (entry, _, _, _, button) in &entries {
            if !button.is_some_and(|(cursor, _)| cursor.cursor_over()) {
                continue;
            }
            if let Entry::Browse(filter) = entry {
                if filter.count(state, quests) == 0 {
                    continue;
                }
                feedback.hint = Some(format!("Show quests   /   {}", filter.label()));
            }
            if matches!(entry, Entry::Show(View::Quests)) {
                feedback.hint = Some("Show all quests".into());
            }
            feedback.interactive = true;
            if mouse.just_pressed(MouseButton::Left) {
                match entry {
                    Entry::Collection => book.view = View::Collection,
                    Entry::Show(view) => {
                        book.view = *view;
                        if *view == View::Quests {
                            book.filter = Filter::All;
                        }
                        book.refresh(state, quests);
                    }
                    Entry::Browse(filter) => {
                        book.view = View::Quests;
                        book.filter = *filter;
                        book.refresh(state, quests);
                    }
                    Entry::Previous | Entry::Next | Entry::Title(_) => {
                        let row = match entry {
                            Entry::Previous => (current + pages - 1) % pages * SIZE,
                            Entry::Next => (current + 1) % pages * SIZE,
                            Entry::Title(i) => current * SIZE + i,
                            _ => unreachable!(),
                        };
                        if (book.view != View::Collection || row < items.len())
                            && (book.view != View::Diary || row < diary.len())
                        {
                            book.select_row(row);
                        }
                    }
                    Entry::Track | Entry::Walk => {
                        let Some(source) = book.selected_source(&content) else {
                            continue;
                        };
                        if matches!(entry, Entry::Track) && tracking.source == Some(source) {
                            *tracking = default();
                        } else if let Some((obj, point, station, withdrawal)) = destination(source)
                        {
                            *tracking = Tracking {
                                source: Some(source),
                                station: Some(station),
                                withdrawal,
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
                    _ => continue,
                };
                break;
            }
        }
    }
    let completed = Filter::Completed.count(state, quests);
    let (current, pages) = book.pagination(diary.len(), items.len());
    for (section, mut node, image) in &mut sections {
        let visible = match section {
            Section::ItemIcon(row) => {
                if book.view == View::Collection
                    && let Some(item) = items.get(current * SIZE + row)
                    && let Some(mut image) = image
                {
                    let path = item.icon.as_deref().unwrap_or("ui/pack.png");
                    if image
                        .image
                        .path()
                        .is_none_or(|p| p.path() != std::path::Path::new(path))
                    {
                        image.image = assets.load(path.to_owned());
                    }
                    let tint = if state.collected.contains(&item.id) {
                        Color::WHITE
                    } else {
                        Color::srgb(0.48, 0.42, 0.35)
                    };
                    if image.color != tint {
                        image.color = tint;
                    }
                    true
                } else {
                    false
                }
            }
            Section::Journal => book.view != View::Character,
            Section::Profile => book.view == View::Character,
            Section::Progress => {
                let width = percent(100. * completed as f32 / quests.len().max(1) as f32);
                if node.width != width {
                    node.width = width;
                }
                continue;
            }
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    let source = book.selected_source(&content);
    let selected_target = source.and_then(destination);
    let next_action = |stop: Stop, withdrawal: Option<Withdrawal>| match withdrawal {
        Some(order) => order.label(&content, "Withdraw"),
        None => content.game.interactions[stop.action].prompt.clone(),
    };
    for (entry, mut text, mut color, mut node, button) in &mut entries {
        if matches!(entry, Entry::Title(_)) {
            let left = px(if book.view == View::Collection { 31 } else { 6 });
            if node.padding.left != left {
                node.padding.left = left;
            }
        }
        if let Entry::Show(summary) = entry {
            if let Some((cursor, mut bg)) = button {
                bg.set_if_neq(BackgroundColor(if *summary == book.view {
                    SELECTED
                } else if cursor.cursor_over() {
                    Color::srgb(0.32, 0.17, 0.09)
                } else {
                    INK
                }));
                color.set_if_neq(TextColor(if *summary == book.view { GOLD } else { CREAM }));
            }
            continue;
        }
        if book.view == View::Character {
            let value = match entry {
                Entry::Collection => {
                    if let Some((cursor, mut bg)) = button {
                        bg.set_if_neq(BackgroundColor(if cursor.cursor_over() {
                            SELECTED
                        } else {
                            INK
                        }));
                    }
                    color.set_if_neq(TextColor(GOLD));
                    format!("Collection log    {}/{}   >", collected(), items.len())
                }
                Entry::Name => {
                    if network.connected && !network.character_name.is_empty() {
                        network.character_name.clone()
                    } else {
                        "Wayfarer".into()
                    }
                }
                Entry::Level => total_level(&session, &content).to_string(),
                Entry::Combat => state.combat_level().to_string(),
                Entry::Experience => guide::number(total_xp(&session, &content)),
                Entry::Session => format!("+{}", guide::number(gains.0.earned)),
                Entry::Stamps => format!("{} / {}", stamps(), diary.len()),
                Entry::Progress => format!("{completed} / {}", quests.len()),
                Entry::Browse(filter) => {
                    let count = filter.count(state, quests);
                    if let Some((cursor, mut bg)) = button {
                        bg.set_if_neq(BackgroundColor(if count > 0 && cursor.cursor_over() {
                            SELECTED
                        } else {
                            INK
                        }));
                    }
                    color.set_if_neq(TextColor(if count == 0 {
                        Color::srgb(0.68, 0.59, 0.47)
                    } else {
                        match filter {
                            Filter::Active => GOLD,
                            Filter::Completed => COMPLETE,
                            _ => CREAM,
                        }
                    }));
                    format!(
                        "{}    {count}{}",
                        filter.label(),
                        if count > 0 { "     >" } else { "" }
                    )
                }
                _ => continue,
            };
            if text.0 != value {
                text.0 = value;
            }
            continue;
        }
        if matches!(entry, Entry::Heading) {
            let value = if book.view == View::Collection {
                format!(
                    "Found {}/{}    {}/{}",
                    collected(),
                    items.len(),
                    current + 1,
                    pages
                )
            } else if book.view == View::Diary {
                let earned = stamps();
                format!(
                    "Stamps {earned}/{}    {}/{}",
                    diary.len(),
                    current + 1,
                    pages
                )
            } else if quests.is_empty() {
                "No quests".into()
            } else {
                format!("{}    {}/{}", book.filter.label(), current + 1, pages)
            };
            if text.0 != value {
                text.0 = value;
            }
            continue;
        }
        if matches!(entry, Entry::Previous | Entry::Next) {
            let display = if pages > 1 {
                Display::Flex
            } else {
                Display::None
            };
            if node.display != display {
                node.display = display;
            }
            continue;
        }
        if matches!(entry, Entry::Track | Entry::Walk) {
            let Some((obj, _, _, _)) = selected_target else {
                if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            };
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let pinned = matches!(entry, Entry::Track) && tracking.source == source;
            let value = if matches!(entry, Entry::Walk) && book.view != View::Quests {
                "Walk there".into()
            } else if matches!(entry, Entry::Walk) {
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
        if book.view == View::Collection {
            let index = match entry {
                Entry::Title(i) => current * SIZE + i,
                Entry::Detail => book.item,
                _ => continue,
            };
            let Some(item) = items.get(index) else {
                if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            };
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let found = state.collected.contains(&item.id);
            let value = if let Some((cursor, mut bg)) = button {
                bg.set_if_neq(BackgroundColor(
                    if index == book.item || cursor.cursor_over() {
                        SELECTED
                    } else {
                        INK
                    },
                ));
                color.set_if_neq(TextColor(if found { COMPLETE } else { CREAM }));
                item.name.clone()
            } else {
                let pack = state.inventory.get(&item.id).copied().unwrap_or_default();
                let chest = state.storage.get(&item.id).copied().unwrap_or_default();
                let mut detail = format!(
                    "{}   /   Pack {pack}   Chest {chest}\n{}",
                    if found { "Found" } else { "Missing" },
                    item.description
                );
                if let Some((obj, _, stop, withdrawal)) = selected_target {
                    detail.push_str(&format!(
                        "\nNext  /  {}\n{}",
                        obj.name,
                        next_action(stop, withdrawal)
                    ));
                }
                detail
            };
            if text.0 != value {
                text.0 = value;
            }
            continue;
        }
        if book.view == View::Diary {
            let index = match entry {
                Entry::Title(i) => current * SIZE + i,
                Entry::Detail => book.stamp,
                _ => continue,
            };
            let Some(task) = diary.get(index) else {
                if node.display != Display::None {
                    node.display = Display::None;
                }
                continue;
            };
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let earned = state.diary_stamps.contains(&task.action);
            let value = if let Some((cursor, mut bg)) = button {
                let name = content
                    .world
                    .districts
                    .iter()
                    .find(|d| d.id == task.city)
                    .map_or(task.city.as_str(), |d| d.name.as_str());
                bg.set_if_neq(BackgroundColor(
                    if index == book.stamp || cursor.cursor_over() {
                        SELECTED
                    } else {
                        INK
                    },
                ));
                color.set_if_neq(TextColor(if earned { COMPLETE } else { CREAM }));
                if earned {
                    format!("{name}   /   Done")
                } else {
                    name.into()
                }
            } else {
                let place =
                    selected_target.map_or(task.at.as_str(), |(obj, _, _, _)| obj.name.as_str());
                let mut detail = format!(
                    "{}   /   {place}\n{}",
                    if earned { "Stamped" } else { "Open" },
                    task.hint
                );
                if let Some(Source::Recipe(workshop, _)) = source
                    && let Some((_, _, stop, withdrawal)) = selected_target
                    && stop.primary != workshop
                {
                    detail.push_str("\nNext  /  ");
                    detail.push_str(&next_action(stop, withdrawal));
                }
                for song in &content.game.music {
                    if song.stamp.as_ref() == Some(&task.action) {
                        detail.push_str(if earned {
                            "\nUnlocked  /  "
                        } else {
                            "\nMusic  /  "
                        });
                        detail.push_str(&song.title);
                    }
                }
                detail
            };
            if text.0 != value {
                text.0 = value;
            }
            continue;
        }
        let index = match entry {
            Entry::Title(i) => book
                .visible
                .get(current * SIZE + i)
                .copied()
                .unwrap_or(usize::MAX),
            Entry::Detail => book.selected,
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
                if index == book.selected || cursor.cursor_over() {
                    SELECTED
                } else {
                    INK
                },
            ));
            color.set_if_neq(TextColor(match status {
                Some("completed") => COMPLETE,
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
                            if s.needs.len() > 1 {
                                let held = s
                                    .needs
                                    .iter()
                                    .filter(|id| {
                                        session
                                            .state
                                            .inventory
                                            .get(*id)
                                            .copied()
                                            .unwrap_or_default()
                                            > 0
                                    })
                                    .count();
                                return format!(
                                    "{held} / {} held   {}\n{}",
                                    s.needs.len(),
                                    s.name,
                                    s.description
                                );
                            }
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
        let source = session.state.map_pin.as_ref().and_then(|pin| match pin {
            MapPin::Quest(id) => content
                .game
                .quests
                .iter()
                .position(|q| q.id == *id)
                .map(Source::Quest),
            MapPin::Training {
                object,
                action,
                supplies,
            } => {
                let training = Source::Training(
                    content.world.objects.iter().position(|o| {
                        o.id == *object && content.game.offers(o, action, |_| true)
                    })?,
                    content
                        .game
                        .interactions
                        .iter()
                        .position(|a| a.id == *action)?,
                );
                if *supplies {
                    training.recipe(&content)
                } else {
                    Some(training)
                }
            }
        });
        *tracking = Tracking {
            source,
            ..default()
        };
    } else if tracking.source != previous.1 {
        network.set_pin(tracking.source.map(|source| match source {
            Source::Quest(i) => MapPin::Quest(content.game.quests[i].id.clone()),
            Source::Training(o, a) | Source::Recipe(o, a) => MapPin::Training {
                supplies: matches!(source, Source::Recipe(..)),
                object: content.world.objects[o].id.clone(),
                action: content.game.interactions[a].id.clone(),
            },
        }));
    }
    *previous = (session.actor, tracking.source);
}

#[cfg(test)]
mod diary_tests {
    use super::*;
    use crate::{actions::apply_interaction, music::Control, ui::quest_marks::OpenJournal};

    fn definitions() -> ContentDatabase {
        ContentDatabase {
            game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap(),
            ..default()
        }
    }

    #[test]
    fn guided_pair_prefers_stored_bells_then_ingots_and_only_takes_the_shortfall() {
        use crate::protocol::StorageOrder;
        let db = definitions();
        let index = |id: &str| db.world.objects.iter().position(|o| o.id == id).unwrap();
        let action = db
            .game
            .interactions
            .iter()
            .position(|a| a.id == "engrave_pair")
            .unwrap();
        let desk = index("scriptorium");
        let bank = index("chest_bangkok");
        let route = Source::Recipe(desk, action);
        let mut session = GameSession::default();
        let next = |s: &GameSession| route.route(&db, s, None, || Some(bank)).unwrap();
        for (id, n) in [("bell", 1), ("ingot", 8), ("copper", 5), ("pickaxe", 1)] {
            session.state.storage.insert(id.into(), n);
        }
        for id in ["bell", "ingot"] {
            let (stop, order) = next(&session);
            assert_eq!(stop.chosen, bank);
            let order = order.unwrap();
            assert_eq!(db.game.items[order.item].id, id);
            assert_eq!(order.quantity, 1);
            session.state = session
                .state
                .transfer(
                    &db.game,
                    &StorageOrder::Withdraw {
                        item: id.into(),
                        quantity: order.quantity,
                    },
                )
                .unwrap()
                .0;
        }
        assert_eq!(session.state.storage["ingot"], 7);
        let (kiln, order) = next(&session);
        assert!(order.is_none());
        let cast = &db.game.interactions[kiln.action];
        assert_eq!(cast.id, "cast_bell");
        assert!(apply_interaction(&mut session.state, &db.game, cast));
        let (stop, order) = next(&session);
        assert!(order.is_none());
        assert_eq!((stop.chosen, stop.action), (desk, action));
        session.state.inventory.clear();
        session.state.storage.insert("bell".into(), 10);
        assert_eq!(
            next(&session).1.unwrap().label(&db, "Take"),
            "Take 2 x Copper Bell"
        );
        assert_eq!(route.route(&db, &session, None, || None).unwrap().1, None);
    }

    #[test]
    fn quest_counts_shared_silk_once_and_skips_inputs_for_a_banked_sash() {
        let db = definitions();
        let quest = db
            .game
            .quests
            .iter()
            .position(|q| q.id == "river_weft")
            .unwrap();
        let bank = db
            .world
            .objects
            .iter()
            .position(|o| o.id == "chest_ayutthaya")
            .unwrap();
        let mut session = GameSession::default();
        let take = |s: &GameSession| {
            Source::Quest(quest)
                .route(&db, s, None, || Some(bank))
                .unwrap()
                .1
                .map(|w| (db.game.items[w.item].id.as_str(), w.quantity))
        };
        session.state.storage.insert("raw_silk".into(), 8);
        assert_eq!(take(&session), None);
        session
            .state
            .quests
            .insert("river_weft".into(), "started".into());
        assert_eq!(take(&session), Some(("raw_silk", 2)));
        session.state.inventory.insert("raw_silk".into(), 1);
        assert_eq!(take(&session), Some(("raw_silk", 1)));
        session.state.storage.insert("river_silk".into(), 2);
        assert_eq!(take(&session), Some(("river_silk", 1)));
        session.state.storage.insert("river_sash".into(), 1);
        assert_eq!(take(&session), Some(("river_sash", 1)));
        session.state.inventory.insert("river_sash".into(), 1);
        assert_eq!(take(&session), None);
    }

    #[test]
    fn stored_hammer_redirects_supplies_until_withdrawn_and_keeps_direct_travel() {
        use crate::protocol::StorageOrder;
        let db = definitions();
        let index = |id: &str| db.world.objects.iter().position(|o| o.id == id).unwrap();
        let workshop = index("kite_table");
        let action = db
            .game
            .interactions
            .iter()
            .position(|a| a.id == "make_bamboo_pins")
            .unwrap();
        let direct = Source::Training(workshop, action);
        let supply = direct.recipe(&db).unwrap();
        let mut session = GameSession::default();
        session.state.inventory.insert("bamboo".into(), 1);
        let (loan, _) = supply.route(&db, &session, None, || None).unwrap();
        assert_eq!(db.game.interactions[loan.action].id, "borrow_work_hammer");
        assert!(apply_interaction(
            &mut session.state,
            &db.game,
            &db.game.interactions[loan.action]
        ));
        let item = "work_hammer".to_owned();
        session.state = session
            .state
            .transfer(
                &db.game,
                &StorageOrder::Deposit {
                    item: item.clone(),
                    quantity: 1,
                },
            )
            .unwrap()
            .0;
        let bank = index("chest_bangkok");
        let (chest, needed) = supply
            .route(&db, &session, Some(loan), || Some(bank))
            .unwrap();
        assert_eq!(chest.chosen, bank);
        assert!(db.game.interactions[chest.action].storage);
        assert_eq!(db.game.items[needed.unwrap().item].id, item);
        assert_eq!(
            direct
                .route(&db, &session, None, || Some(bank))
                .unwrap()
                .0
                .chosen,
            workshop
        );
        session.state = session
            .state
            .transfer(&db.game, &StorageOrder::Withdraw { item, quantity: 1 })
            .unwrap()
            .0;
        let (resumed, needed) = supply
            .route(&db, &session, Some(chest), || Some(bank))
            .unwrap();
        assert_eq!(
            (resumed.chosen, resumed.action, needed),
            (workshop, action, None)
        );
    }

    #[test]
    fn quest_pin_selects_secondary_stall_actions_and_returns_to_kwan() {
        let db = definitions();
        let mut session = GameSession::default();
        let i = db
            .game
            .quests
            .iter()
            .position(|q| q.id == "seven_feathers")
            .unwrap();
        let route = Source::Quest(i);
        session
            .state
            .quests
            .insert("seven_feathers".into(), "started".into());
        session.state.inventory.insert("silk_token".into(), 2);
        let mut stop = None;
        for key in ["spice", "jade", "gold", "palace", "mask", "moon"] {
            stop = route.stop(&db, &session, stop);
            assert_eq!(
                db.game.interactions[stop.unwrap().action].id,
                format!("lift_{key}_token")
            );
            session.state.inventory.insert(format!("{key}_token"), 1);
        }
        let end = route.stop(&db, &session, stop).unwrap();
        assert_eq!(db.world.objects[end.chosen].id, "kwan");
    }

    #[test]
    fn diary_recipe_tracks_local_materials_and_free_alternate_screens() {
        let db = definitions();
        for (id, paper, bamboo, bench) in [
            ("paint_parasol", "paper_lane", "lane_culms", "shade_bench"),
            ("fold_lantern", "saa_east", "river_culms", "lantern_table"),
        ] {
            let mut session = GameSession::default();
            let mut book = Book::default();
            book.open(OpenJournal::Diary(
                db.game.diary.iter().position(|t| t.action == id).unwrap(),
            ));
            let route = book.selected_source(&db).unwrap();
            let mut stop = route.stop(&db, &session, None).unwrap();
            assert_eq!(db.world.objects[stop.chosen].id, paper);
            if paper == "saa_east" {
                session.work.push(crate::protocol::Work {
                    work_ms: None,
                    object_id: paper.into(),
                    interaction_id: "lift_paper".into(),
                    owner: Some(2),
                    remaining: 1.,
                    gathering: None,
                    bout: None,
                });
                stop = route.stop(&db, &session, Some(stop)).unwrap();
                assert_eq!(db.world.objects[stop.chosen].id, "saa_south");
            }
            for next in [bamboo, bench] {
                assert!(apply_interaction(
                    &mut session.state,
                    &db.game,
                    &db.game.interactions[stop.action]
                ));
                stop = route.stop(&db, &session, Some(stop)).unwrap();
                assert_eq!(db.world.objects[stop.chosen].id, next);
            }
            assert!(apply_interaction(
                &mut session.state,
                &db.game,
                &db.game.interactions[stop.action]
            ));
            assert!(session.state.diary_stamps.contains(id));
            assert!(session.state.quests.is_empty());
        }
    }

    #[test]
    fn every_workshop_recipe_can_be_made_from_an_empty_pack() {
        let db = definitions();
        let mut verified = 0;
        for (object, station) in db.world.objects.iter().enumerate() {
            for id in station.interaction.iter().chain(&station.alternatives) {
                let action = db
                    .game
                    .interactions
                    .iter()
                    .position(|a| a.id == *id)
                    .unwrap();
                let method = &db.game.interactions[action];
                if !method.batch_recipe() {
                    continue;
                }
                let recipe = Source::Training(object, action)
                    .recipe(&db)
                    .unwrap_or_else(|| panic!("Missing supply route for {} at {}", id, station.id));
                let mut session = GameSession::default();
                for skill in &db.game.skills {
                    session.state.skill_xp.insert(skill.id.clone(), 13034431);
                }
                let mut previous = None;
                let mut actions = Vec::new();
                loop {
                    let stop = recipe
                        .stop(&db, &session, previous)
                        .unwrap_or_else(|| panic!("Broken route to {id} after {actions:?}"));
                    let next = &db.game.interactions[stop.action];
                    actions.push(next.id.as_str());
                    assert!(actions.len() <= 16, "Loop for {id}: {actions:?}");
                    assert!(
                        db.game
                            .offers(&db.world.objects[stop.chosen], &next.id, |_| true)
                    );
                    assert!(
                        apply_interaction(&mut session.state, &db.game, next),
                        "{id}: {actions:?} {:?}",
                        session.state.journal
                    );
                    if stop.action == action {
                        assert_eq!(stop.primary, object);
                        verified += 1;
                        break;
                    }
                    previous = Some(stop);
                }
            }
        }
        assert!(verified >= 27, "verified {verified} station recipes");
    }

    #[test]
    fn nested_recipes_preserve_the_final_action_and_require_the_full_quantity() {
        let db = definitions();
        let direct = |obj: &str, method: &str| {
            Source::Training(
                db.world.objects.iter().position(|o| o.id == obj).unwrap(),
                db.game
                    .interactions
                    .iter()
                    .position(|d| d.id == method)
                    .unwrap(),
            )
        };
        assert!(direct("wok_station", "check_wok").recipe(&db).is_none());
        let desk = direct("scriptorium", "engrave_pair");
        let route = desk.recipe(&db).unwrap();
        let mut session = GameSession::default();
        assert_eq!(
            db.world.objects[desk.stop(&db, &session, None).unwrap().chosen].id,
            "scriptorium"
        );
        for (item, next) in [
            ("bell", "borrow_pickaxe"),
            ("pickaxe", "mine"),
            ("copper", "smelt"),
            ("ingot", "cast_bell"),
            ("bell", "engrave_pair"),
        ] {
            *session.state.inventory.entry(item.into()).or_default() += 1;
            let stop = route.stop(&db, &session, None).unwrap();
            assert_eq!(db.game.interactions[stop.action].id, next);
        }
    }

    #[test]
    fn locked_songs_open_the_correct_diary_page_until_earned() {
        let db = definitions();
        let mut session = GameSession::default();
        let mut book = Book::default();
        book.open(OpenJournal::Quest(2));
        for (i, song) in db.game.music.iter().enumerate() {
            let control = Control::Song(i);
            let Some(id) = &song.stamp else {
                assert!(control.locked_task(&db.game, &session.state).is_none());
                continue;
            };
            let index = control.locked_task(&db.game, &session.state).unwrap();
            book.open(OpenJournal::Diary(index));
            assert_eq!(book.view, View::Diary);
            assert_eq!(book.selected, 2);
            assert_eq!(
                book.pagination(db.game.diary.len(), db.game.items.len()).0,
                index / SIZE
            );
            let task = &db.game.diary[book.stamp];
            assert_eq!(&task.action, id);
            let source = book.selected_source(&db).unwrap();
            let stop = source.stop(&db, &session, None).unwrap();
            let expected = if id == "ring_jade" {
                "ring_rack"
            } else {
                &task.at
            };
            assert_eq!(db.world.objects[stop.chosen].id, expected);
            session.state.diary_stamps.insert(id.clone());
            assert!(control.locked_task(&db.game, &session.state).is_none());
        }
        book.open(OpenJournal::Quest(1));
        assert_eq!(book.view, View::Quests);
        assert_eq!(book.selected, 1);
    }

    #[test]
    fn diary_pins_advance_with_the_live_quest_and_reset_with_a_cancelled_lap() {
        let db = definitions();
        for (stamp, steps) in [
            (
                "ring_jade",
                vec![
                    ("ring_rack", "start_rings"),
                    ("lotus_rose", "ring_rose"),
                    ("lotus_amber", "ring_amber"),
                    ("lotus_jade", "ring_jade"),
                ],
            ),
            (
                "wake_dawn",
                vec![
                    ("lin_warden", "take_watch"),
                    ("dusk_owl", "wake_dusk"),
                    ("dawn_owl", "wake_dawn"),
                ],
            ),
            (
                "tag_indigo",
                vec![
                    ("run_drum", "start_circuit"),
                    ("post_ruby", "tag_ruby"),
                    ("post_sun", "tag_sun"),
                    ("post_jade", "tag_jade"),
                    ("post_indigo", "tag_indigo"),
                ],
            ),
        ] {
            let mut book = Book::default();
            book.open(OpenJournal::Diary(
                db.game
                    .diary
                    .iter()
                    .position(|d| d.action == stamp)
                    .unwrap(),
            ));
            let source = book.selected_source(&db).unwrap();
            let mut session = GameSession::default();
            let mut previous = None;
            for (object, action) in steps {
                let stop = source.stop(&db, &session, previous).unwrap();
                assert_eq!(db.world.objects[stop.chosen].id, object);
                previous = Some(stop);
                let def = db
                    .game
                    .interactions
                    .iter()
                    .find(|d| d.id == action)
                    .unwrap();
                assert!(apply_interaction(&mut session.state, &db.game, def));
                if def.id == "start_rings" {
                    assert!(session.state.cancel_trial("Cancelled"));
                    assert_eq!(
                        source.stop(&db, &session, previous).unwrap().chosen,
                        stop.chosen
                    );
                    assert!(apply_interaction(&mut session.state, &db.game, def));
                }
            }
            assert!(session.state.diary_stamps.contains(stamp));
        }
    }
}
