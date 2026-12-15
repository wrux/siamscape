pub(crate) mod batch;
mod combat;
mod compare;
pub(crate) mod dialogue;
pub(crate) mod gains;
pub(crate) mod guide;
mod journal;
mod orbs;
mod portrait;
mod prayer;
pub(crate) mod quest_marks;
pub(crate) mod spellbook;
mod swap;
mod tabs;
mod xp_panel;
pub(crate) use journal::Tracking;
pub(crate) mod market;
pub(crate) mod pack;
pub(crate) mod wayfinding;
use crate::actions::level_progress;
use crate::{
    content::ContentDatabase,
    game::{GameSession, Player},
    network::NetworkClient,
};
use bevy::{prelude::*, ui::RelativeCursorPosition};

pub struct UiPlugin;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        portrait::install(app);
        app.add_systems(Update, swap::update.after(crate::pointer::point));
        app.init_resource::<quest_marks::OpenJournal>().add_systems(
            PostUpdate,
            quest_marks::update.after(TransformSystems::Propagate),
        );
        app.add_systems(Startup, batch::setup)
            .add_systems(Update, batch::update.after(crate::game::work_feedback));
        app.add_systems(Update, tabs::layout.after(switch_page));
        app.add_systems(Update, show_unlocks.after(guide::update));
        app.add_systems(Update, xp_panel::refresh_rate.after(guide::update));
        app.add_systems(Update, combat::update.after(switch_page))
            .init_resource::<wayfinding::ChartState>()
            .add_systems(
                PostUpdate,
                wayfinding::show_rally.after(TransformSystems::Propagate),
            )
            .add_systems(
                PreUpdate,
                (wayfinding::search::keyboard, market::storage::keyboard)
                    .after(bevy::input::InputSystems),
            )
            .add_systems(
                Update,
                (
                    wayfinding::search::display,
                    wayfinding::search::key_input,
                    wayfinding::navigate,
                    wayfinding::search::highlight,
                    wayfinding::preview::draw,
                )
                    .chain()
                    .before(crate::pointer::point),
            )
            .init_resource::<dialogue::Conversation>()
            .init_resource::<market::Market>()
            .init_resource::<Page>()
            .init_resource::<gains::Tracking>()
            .init_resource::<journal::Tracking>()
            .init_resource::<pack::Selection>()
            .init_resource::<pack::View>()
            .init_resource::<guide::Guide>()
            .add_systems(Update, mark_players.after(crate::game::move_player))
            .add_systems(Startup, setup_ui.after(crate::content::load_definitions))
            .add_systems(
                Update,
                (
                    switch_page,
                    pack::update,
                    pack::render_drag,
                    refresh_hud,
                    decorate_skills,
                    reconnect_notice,
                    trial_clock,
                    (orbs::update, prayer::update, spellbook::update).chain(),
                    gains::update,
                    xp_panel::render,
                    guide::update,
                    compare::render,
                    guide::render_goal,
                    journal::update,
                    journal::sync_pin,
                    wayfinding::update,
                    market::update,
                    market::storage::feedback,
                    dialogue::update,
                )
                    .chain()
                    .after(crate::game::work_feedback),
            );
    }
}
#[derive(Component)]
pub struct WardMap;
#[derive(Component)]
struct ResidentMarker(String);
#[derive(Component)]
struct PromptPanel;
#[derive(Component)]
struct Pane(Page);
#[derive(Component)]
struct Tab(Page);
#[derive(Component)]
struct Slot(usize);
#[derive(Component)]
pub(crate) struct SkillTile(usize);
#[derive(Resource, Clone, Copy, PartialEq, Default)]
pub(crate) enum Page {
    #[default]
    Skills,
    Pack,
    Quests,
    Combat,
    Gear,
    Prayer,
    Spells,
}
#[derive(Component)]
enum Field {
    District,
    Connection,
    Prompt,
    Skill(usize, bool),
    Worn(usize),
    Count(usize),
    Details,
    Total,
    TotalXp,
}

const GOLD: Color = Color::srgb(1., 0.81, 0.43);
pub(crate) const CREAM: Color = Color::srgb(0.99, 0.93, 0.8);
const INK: Color = Color::srgb(0.18, 0.10, 0.065);

pub(crate) fn label(value: &str, size: f32, tint: Color) -> impl Bundle {
    (
        Text::new(value.to_owned()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(tint),
    )
}
pub(crate) fn lettering(
    assets: &AssetServer,
    value: &str,
    size: f32,
    tint: Color,
    bold: bool,
) -> impl Bundle + use<> {
    (
        Text::new(value),
        TextFont {
            font: bevy::text::FontSource::Handle(assets.load(if bold {
                "fonts/AlegreyaSans-Bold.ttf"
            } else {
                "fonts/AlegreyaSans-Medium.ttf"
            })),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(tint),
    )
}

#[derive(Resource)]
pub(crate) struct Trim {
    pub tab: Handle<Image>,
    pub hover: Handle<Image>,
    pub active: Handle<Image>,
    tile: Handle<Image>,
    lit: Handle<Image>,
}
impl Trim {
    pub fn paint(&self, node: &mut ImageNode, active: bool, over: bool) {
        let texture = if active {
            &self.active
        } else if over {
            &self.hover
        } else {
            &self.tab
        };
        if node.image != *texture {
            node.image = texture.clone();
        }
    }
}
#[derive(Component)]
struct UnlockMark(Option<usize>);

fn unlock_mark(skill: Option<usize>) -> impl Bundle {
    (
        UnlockMark(skill),
        Visibility::Hidden,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            right: px(4),
            top: px(4),
            width: px(11),
            height: px(11),
            border: UiRect::all(px(1)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        UiTransform::from_rotation(Rot2::degrees(45.)),
        BorderColor::all(Color::srgb(0.19, 0.08, 0.02)),
        BackgroundColor(Color::srgb(1., 0.68, 0.09)),
        children![(
            Pickable::IGNORE,
            Node {
                width: px(6),
                height: px(6),
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(45.)),
            BackgroundColor(Color::srgb(1., 0.98, 0.65)),
        )],
    )
}

fn show_unlocks(tracker: Res<gains::Tracking>, mut marks: Query<(&UnlockMark, &mut Visibility)>) {
    for (mark, mut visibility) in &mut marks {
        let shown = match mark.0 {
            Some(skill) => tracker.0.first_unread(skill).is_some(),
            None => tracker.0.has_unread(),
        };
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn decorate_skills(
    trim: Res<Trim>,
    mut tiles: Query<(&RelativeCursorPosition, &mut ImageNode), With<SkillTile>>,
) {
    for (cursor, mut tile) in &mut tiles {
        let art = if cursor.cursor_over() {
            &trim.lit
        } else {
            &trim.tile
        };
        if tile.image != *art {
            tile.image = art.clone();
        }
    }
}

fn floating(width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(width),
        height: px(height),
        padding: UiRect::all(px(14)),
        flex_direction: FlexDirection::Column,
        overflow: Overflow::clip(),
        ..default()
    }
}
#[derive(Component)]
struct ReconnectNotice;

fn reconnect_notice(
    client: Res<NetworkClient>,
    mut panel: Single<&mut Visibility, With<ReconnectNotice>>,
) {
    panel.set_if_neq(if client.reconnecting {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[derive(Component)]
struct ClockText;
#[derive(Component)]
struct ClockPanel;
fn trial_clock(
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    mut panel: Single<(&mut Node, &RelativeCursorPosition, &mut BackgroundColor), With<ClockPanel>>,
    mut caption: Single<(&mut Text, &mut TextColor), With<ClockText>>,
) {
    let (node, cursor, bg) = &mut *panel;
    let Some((q, index, _)) = session.checkpoint(&db) else {
        if node.display != Display::None {
            node.display = Display::None
        }
        return;
    };
    let Some(t) = session.state.trial.as_ref() else {
        return;
    };
    if node.display != Display::Flex {
        node.display = Display::Flex;
    }
    bg.set_if_neq(BackgroundColor(if cursor.cursor_over() {
        Color::srgb(0.38, 0.22, 0.1)
    } else {
        INK
    }));
    let remaining = t.limit_ms.saturating_sub(t.elapsed_ms);
    let (text, tint) = &mut *caption;
    let best = session
        .state
        .best_ms
        .get(&q.id)
        .map(|ms| format!("Best {:.2}s", *ms as f32 / 1000.))
        .unwrap_or_else(|| q.name.clone());
    let line = format!(
        "{best}  /  {:.1}s left\n{} of {}  >  Go to {}",
        remaining as f32 / 1000.,
        index + 1,
        q.steps.len(),
        q.steps[index].name
    );
    if text.0 != line {
        text.0 = line;
    }
    tint.set_if_neq(TextColor(if remaining <= 10000 {
        Color::srgb(1., 0.57, 0.36)
    } else {
        GOLD
    }));
}

fn setup_ui(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    content: Res<ContentDatabase>,
    assets: Res<AssetServer>,
) {
    commands.spawn((
        ReconnectNotice,
        Visibility::Hidden,
        GlobalZIndex(260),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.03, 0.02, 0.42)),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                border: UiRect::all(px(2)),
                padding: UiRect::axes(px(32), px(22)),
                row_gap: px(9),
                ..default()
            },
            BorderColor::all(GOLD),
            BackgroundColor(INK),
            children![
                label("Reconnecting to the world", 21., GOLD),
                label(
                    "Actions are paused while we restore your character.",
                    15.,
                    CREAM
                )
            ]
        )],
    ));
    commands.spawn((
        ClockPanel,
        wayfinding::MapControl::Checkpoint,
        RelativeCursorPosition::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(148),
            left: px(14),
            padding: UiRect::axes(px(13), px(9)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(GOLD),
        BackgroundColor(INK),
        GlobalZIndex(7),
        children![(ClockText, lettering(&assets, "", 17., GOLD, true))],
    ));
    commands.insert_resource(Trim {
        tab: assets.load("ui/hud-tab.png"),
        hover: assets.load("ui/hud-hover.png"),
        active: assets.load("ui/hud-active.png"),
        tile: assets.load("ui/hud-tile.png"),
        lit: assets.load("ui/hud-lit.png"),
    });
    let art = |path: &str| ImageNode::new(assets.load(format!("ui/{path}.png")));
    let frame = |name: &str| {
        (
            art(name).with_mode(bevy::ui::widget::NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
        )
    };
    commands.spawn((
        RelativeCursorPosition::default(),
        Node {
            top: px(12),
            left: px(12),
            align_items: AlignItems::Center,
            ..floating(232., 62.)
        },
        children![
            frame("hud-seal"),
            (Field::District, lettering(&assets, "", 19., GOLD, true)),
            (Field::Connection, lettering(&assets, "", 14., CREAM, false))
        ],
    ));
    orbs::spawn(&mut commands, &assets);
    let minimap = commands
        .spawn((
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                right: px(12),
                top: px(12),
                width: px(224),
                height: px(224),
                ..default()
            },
            children![frame("hud-map")],
        ))
        .id();
    let map_area = commands
        .spawn((
            WardMap,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(12),
                width: px(crate::chart::local::DIAMETER),
                height: px(crate::chart::local::DIAMETER),
                border_radius: BorderRadius::all(percent(50)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.29, 0.39, 0.28)),
            children![(
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50.),
                    top: percent(50.),
                    width: px(9),
                    height: px(9),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 1.0, 1.0)),
                UiTransform::from_translation(Val2::percent(-50., -50.)),
                ZIndex(2)
            ),],
        ))
        .id();
    commands.entity(minimap).add_child(map_area);
    // The dial and atlas sit above the map so their clicks take priority.
    let dial = |offset: f32| Node {
        position_type: PositionType::Absolute,
        left: px(offset),
        top: px(offset),
        width: px(46),
        height: px(46),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    commands.entity(minimap).with_children(|p| {
        p.spawn((
            wayfinding::MapControl::Compass,
            RelativeCursorPosition::default(),
            dial(0.),
            ZIndex(8),
            art("hud-dial"),
            children![(
                wayfinding::Needle,
                art("hud-needle"),
                Node {
                    width: px(38),
                    height: px(38),
                    ..default()
                }
            )],
        ));
        p.spawn((
            wayfinding::MapControl::Toggle,
            RelativeCursorPosition::default(),
            dial(178.),
            ZIndex(8),
            art("hud-dial"),
            children![(
                art("hud-globe"),
                Node {
                    width: px(30),
                    height: px(30),
                    ..default()
                }
            )],
        ));
    });
    wayfinding::setup(&mut commands, map_area, &assets, &content);
    quest_marks::setup(&mut commands, map_area, &assets, &content);
    for o in content.world.objects.iter().filter(|o| o.patrol.is_some()) {
        let id = commands
            .spawn((
                ResidentMarker(o.id.clone()),
                UiTransform::from_translation(Val2::percent(-50., -50.)),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(5),
                    height: px(5),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(Color::srgb(1., 0.83, 0.25)),
                ZIndex(1),
            ))
            .id();
        commands.entity(map_area).add_child(id);
    }

    let panel = commands
        .spawn((
            RelativeCursorPosition::default(),
            tabs::Cabinet,
            children![frame("hud-cabinet")],
            Node {
                right: px(12),
                bottom: px(12),
                row_gap: px(6),
                ..floating(306., 402.)
            },
        ))
        .id();
    let tabs = commands
        .spawn((
            tabs::Strip,
            Node {
                column_gap: px(1),
                position_type: PositionType::Absolute,
                left: px(14),
                ..default()
            },
        ))
        .id();
    commands.entity(panel).add_child(tabs);
    for (page, icon) in [
        (Page::Combat, "hud-fist"),
        (Page::Skills, "skills"),
        (Page::Quests, "quests"),
        (Page::Pack, "pack"),
        (Page::Gear, "defence"),
        (Page::Prayer, "prayer"),
        (Page::Spells, "magic"),
    ] {
        let mut tab = commands.spawn((
            RelativeCursorPosition::default(),
            Tab(page),
            art("hud-tab").with_mode(bevy::ui::widget::NodeImageMode::Stretch),
            Node {
                width: px(38.8),
                height: px(40),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![(
                art(icon),
                Node {
                    width: px(33),
                    height: px(33),
                    ..default()
                }
            )],
        ));
        if page == Page::Skills {
            tab.with_child(unlock_mark(None));
        }
        let id = tab.id();
        commands.entity(tabs).add_child(id);
    }
    let mut pane = |page| {
        let id = commands
            .spawn((
                Pane(page),
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    ..default()
                },
            ))
            .id();
        commands.entity(panel).add_child(id);
        id
    };
    let skills = pane(Page::Skills);
    let pack = pane(Page::Pack);
    let quests = pane(Page::Quests);
    let fight = pane(Page::Combat);
    let gear = pane(Page::Gear);
    let prayers = pane(Page::Prayer);
    let spells = pane(Page::Spells);
    spellbook::setup(&mut commands, spells, &content, &assets);
    prayer::setup(&mut commands, prayers, &content, &assets);
    let portrait = portrait::camera(&mut commands, &mut images);
    combat::setup(&mut commands, &assets, fight, gear, portrait, &content.game);
    let skill_grid = commands
        .spawn(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::px(3, 92.),
            grid_auto_rows: vec![GridTrack::px(41.)],
            column_gap: px(1),
            row_gap: px(2),
            ..default()
        })
        .id();
    commands.entity(skills).add_child(skill_grid);
    for (i, skill) in content.game.skills.iter().enumerate() {
        let number = |upper: bool| {
            (
                Field::Skill(i, upper),
                lettering(&assets, "", 19., Color::srgb(1., 0.96, 0.33), true),
                bevy::text::LineHeight::Px(18.),
                bevy::ui::widget::TextShadow {
                    offset: Vec2::new(1.3, 1.6),
                    color: Color::BLACK,
                },
                Node {
                    position_type: PositionType::Absolute,
                    right: px(if upper { 27 } else { 6 }),
                    top: px(if upper { 2 } else { 20 }),
                    ..default()
                },
            )
        };
        commands.entity(skill_grid).with_child((
            SkillTile(i),
            RelativeCursorPosition::default(),
            art("hud-tile").with_mode(bevy::ui::widget::NodeImageMode::Stretch),
            Node {
                width: px(92),
                height: px(41),
                align_items: AlignItems::Center,
                padding: UiRect::left(px(6)),
                ..default()
            },
            children![
                (
                    ImageNode::new(
                        assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into()))
                    ),
                    Node {
                        width: px(34),
                        height: px(34),
                        ..default()
                    }
                ),
                number(true),
                number(false),
                unlock_mark(Some(i))
            ],
        ));
    }
    commands.entity(skills).with_child((
        Node {
            height: px(23),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::all(px(1)),
            padding: UiRect::horizontal(px(9)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.47, 0.36, 0.23)),
        BackgroundColor(Color::srgb(0.07, 0.055, 0.04)),
        children![
            (Field::Total, lettering(&assets, "", 17., GOLD, true)),
            (Field::TotalXp, lettering(&assets, "", 16., CREAM, true))
        ],
    ));
    pack::controls(&mut commands, pack);
    let grid = commands
        .spawn(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::px(4, 66.),
            grid_auto_rows: vec![GridTrack::px(37.)],
            column_gap: px(4),
            row_gap: px(0),
            ..default()
        })
        .id();
    commands
        .entity(pack)
        .add_child(grid)
        .with_child((Field::Details, lettering(&assets, "", 15., CREAM, true)));
    for i in 0..crate::inventory::PAGE_SIZE {
        let slot = commands
            .spawn((
                RelativeCursorPosition::default(),
                Slot(i),
                BackgroundColor(Color::NONE),
                Node {
                    width: px(66),
                    height: px(37),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor::all(Color::NONE),
                children![
                    (
                        SlotIcon(i),
                        ImageNode::default(),
                        Node {
                            width: px(35),
                            height: px(35),
                            ..default()
                        }
                    ),
                    (
                        Field::Worn(i),
                        lettering(&assets, "", 13., Color::srgb(0.52, 1., 0.92), true),
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(1),
                            top: px(0),
                            ..default()
                        }
                    ),
                    (
                        Field::Count(i),
                        lettering(&assets, "", 17., Color::srgb(1., 0.94, 0.33), true),
                        bevy::ui::widget::TextShadow {
                            offset: Vec2::new(1., 1.5),
                            color: Color::BLACK
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(3),
                            top: px(0),
                            padding: UiRect::horizontal(px(2)),
                            ..default()
                        }
                    )
                ],
            ))
            .id();
        commands.entity(grid).add_child(slot);
    }
    journal::setup(
        &mut commands,
        quests,
        content
            .game
            .quests
            .len()
            .max(content.game.diary.len())
            .max(content.game.items.len()),
        &assets,
    );
    commands.spawn((
        RelativeCursorPosition::default(),
        Node {
            left: px(12),
            bottom: px(12),
            row_gap: px(4),
            ..floating(544., 190.)
        },
        children![frame("hud-ledger"), crate::chat::panel(&assets)],
    ));
    commands.spawn((
        PromptPanel,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(211),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                padding: UiRect::axes(px(14), px(7)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.067, 0.04, 0.90)),
            BorderColor::all(GOLD),
            children![(Field::Prompt, lettering(&assets, "", 17., GOLD, true))]
        )],
    ));
}
#[derive(Component)]
struct SlotIcon(usize);

fn switch_page(
    graphics: Res<crate::lighting::Graphics>,
    talk: Res<dialogue::Conversation>,
    guide: Res<guide::Guide>,
    mut menu: ResMut<crate::pointer::Menu>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    session: Res<GameSession>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut preview: Local<Option<bool>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut page: ResMut<Page>,
    trim: Res<Trim>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mut tabs: Query<(&RelativeCursorPosition, &Tab, &mut ImageNode)>,
    mut panes: Query<(&Pane, &mut Node)>,
) {
    if guide.open() || talk.open() {
        return;
    }
    if *preview.get_or_insert_with(|| std::env::var_os("SIAMSCAPE_PREVIEW_TABS").is_some()) {
        let index = (time.elapsed_secs() / 4.0 + 0.5) as usize;
        page.set_if_neq([Page::Skills, Page::Pack, Page::Quests][index.saturating_sub(1) % 3]);
    }
    let hud = session.state.tab_hud;
    if !menu.consumed && menu.root.is_none() {
        for choice in tabs::PAGES {
            if keys.just_pressed(tabs::KEYS[choice.digit(&hud) as usize]) {
                page.set_if_neq(choice);
            }
        }
        for (interaction, tab, _) in &tabs {
            if !interaction.cursor_over() {
                continue;
            }
            feedback.interactive = true;
            feedback.hint = Some(format!(
                "{}  [{}]  /  Right-click for tab settings",
                tab.0.title(),
                tab.0.digit(&hud)
            ));
            if mouse.just_pressed(MouseButton::Left) {
                page.set_if_neq(tab.0);
            } else if mouse.just_pressed(MouseButton::Right) {
                menu.root = Some(tabs::settings(
                    &mut commands,
                    &assets,
                    tab.0,
                    hud,
                    *graphics,
                ));
                menu.consumed = true;
            }
        }
    }
    for (interaction, tab, mut image) in &mut tabs {
        trim.paint(&mut image, tab.0 == *page, interaction.cursor_over());
    }
    for (pane, mut node) in &mut panes {
        let display = if *page == pane.0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}
fn total_level(session: &GameSession, db: &ContentDatabase) -> u32 {
    db.game
        .skills
        .iter()
        .map(|skill| {
            u32::from(level_from_xp(
                session
                    .state
                    .skill_xp
                    .get(&skill.id)
                    .copied()
                    .unwrap_or_default(),
            ))
        })
        .sum()
}

fn total_xp(session: &GameSession, db: &ContentDatabase) -> u64 {
    db.game.skills.iter().fold(0u64, |sum, skill| {
        sum.saturating_add(
            session
                .state
                .skill_xp
                .get(&skill.id)
                .copied()
                .unwrap_or_default(),
        )
    })
}

fn level_from_xp(xp: u64) -> u8 {
    level_progress(xp).0
}
fn refresh_hud(
    sky: Res<crate::lighting::Daylight>,
    (selection, view): (Res<pack::Selection>, Res<pack::View>),
    talk: Res<dialogue::Conversation>,
    content: Res<ContentDatabase>,
    session: Res<GameSession>,
    network: Res<NetworkClient>,
    assets: Res<AssetServer>,
    player: Query<&Transform, With<Player>>,
    orbit: Res<crate::game::OrbitCamera>,
    residents: Query<
        (&crate::world::WorldInteractable, &Transform),
        With<crate::navigation::Patrol>,
    >,
    mut dots: Query<(&ResidentMarker, &mut Node)>,
    mut prompt: Query<&mut Visibility, With<PromptPanel>>,
    mut fields: Query<(&Field, &mut Text)>,
    slots: Query<(&Slot, &RelativeCursorPosition)>,

    mut icons: Query<(&SlotIcon, &mut ImageNode, &mut Visibility), Without<PromptPanel>>,
) {
    let game = &content.game;
    let stack = |index| {
        let id = view.displayed(&session.state, view.index(index))?;
        let item = game.items.iter().find(|i| i.id == id)?;
        Some((item, *session.state.inventory.get(id)?))
    };
    let hovered = slots
        .iter()
        .find(|(_, interaction)| interaction.cursor_over())
        .and_then(|(slot, _)| stack(slot.0));
    for (slot, mut image, mut visible) in &mut icons {
        if let Some((item, _)) = stack(slot.0) {
            let path = item.icon.as_deref().unwrap_or("ui/pack.png");
            if image
                .image
                .path()
                .is_none_or(|p| p.path() != std::path::Path::new(path))
            {
                image.image = assets.load(path.to_owned());
            }
            visible.set_if_neq(Visibility::Inherited);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
    let xp = |id: &str| session.state.skill_xp.get(id).copied().unwrap_or_default();
    for (field, mut text) in &mut fields {
        let value = match field {
            Field::Skill(i, upper) => {
                let id = &game.skills[*i].id;
                let base = level_from_xp(xp(id));
                match (id.as_str(), pack::active_bout(&session)) {
                    ("vitality", Some(b)) => {
                        if *upper {
                            b.health
                        } else {
                            b.maximum
                        }
                    }
                    ("prayer", Some(b)) => {
                        if *upper {
                            b.prayer
                        } else {
                            crate::actions::bout_capacity(&session.state).1
                        }
                    }
                    _ => u16::from(base),
                }
                .to_string()
            }
            Field::Total => format!("Total level   {}", total_level(&session, &content)),
            Field::TotalXp => format!("{} XP", guide::number(total_xp(&session, &content))),
            Field::District => player
                .single()
                .ok()
                .and_then(|p| {
                    content.world.districts.iter().find(|district| {
                        let [x, z, right, bottom] = district.bounds;
                        (x..=right).contains(&p.translation.x)
                            && (z..=bottom).contains(&p.translation.z)
                    })
                })
                .map(|d| d.name.clone())
                .unwrap_or_else(|| content.world.name.clone()),
            Field::Connection => {
                if network.reconnecting {
                    "Reconnecting...".into()
                } else if network.connected {
                    format!("Online   {}  [L]", sky.label())
                } else {
                    format!("Solo / retrying  {}", sky.label())
                }
            }
            Field::Details => {
                if view.dragging() {
                    if view.inserting() {
                        "Insert   /   Shift to swap\nEsc to cancel".into()
                    } else {
                        "Swap   /   Shift to insert\nEsc to cancel".into()
                    }
                } else if let Some(item) = game
                    .items
                    .iter()
                    .find(|i| Some(&i.id) == selection.0.as_ref())
                {
                    if view.has_pair(&session.state) {
                        format!("Use {} on...\nGreen slots show recipes.", item.name)
                    } else {
                        format!("Use {} on...\nEsc to cancel", item.name)
                    }
                } else if let Some((item, count)) = hovered {
                    if let Some(gear) = &item.equipment {
                        let action = if session.state.worn.contains(&item.id) {
                            "remove"
                        } else {
                            "wear"
                        };
                        format!(
                            "{} x{}\nRight-click to {action} / {:?}",
                            item.name, count, gear.slot
                        )
                    } else if let Some(amount) = item.run_energy {
                        format!(
                            "{} x{}\nRight-click for +{amount}% energy",
                            item.name, count
                        )
                    } else if let (Some(heal), Some(bout)) =
                        (item.healing, pack::active_bout(&session))
                    {
                        let status = if bout.health >= bout.maximum {
                            "Already at full health".to_string()
                        } else if bout.food_wait > 0 {
                            format!("Ready in {} turns", bout.food_wait)
                        } else {
                            format!(
                                "Click to eat (+{} HP)",
                                heal.min(bout.maximum - bout.health)
                            )
                        };
                        format!("{} x{}\n{status}", item.name, count)
                    } else if session.state.pack_pages() == 1 {
                        format!("{} x{}\n{}", item.name, count, item.description)
                    } else {
                        format!(
                            "{} x{}\nClick to use. Right-click for options.",
                            item.name, count
                        )
                    }
                } else {
                    format!(
                        "Inventory   {} stacks\nDrag to {}. Shift to switch.",
                        session.state.inventory.len(),
                        if session.state.tab_hud.insert_stacks {
                            "insert"
                        } else {
                            "swap"
                        }
                    )
                }
            }
            Field::Worn(i) => {
                if stack(*i).is_some_and(|(item, _)| session.state.worn.contains(&item.id)) {
                    "W".into()
                } else {
                    String::new()
                }
            }
            Field::Count(i) => stack(*i)
                .filter(|(item, n)| item.stackable || *n > 1)
                .map(|(_, count)| count.to_string())
                .unwrap_or_default(),
            Field::Prompt => match &network.following {
                Some((_, name)) => format!("Following {name}   [Esc] Stop"),
                None => session.nearby.clone().unwrap_or_default(),
            },
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let Ok(mut visible) = prompt.single_mut() {
        visible.set_if_neq(
            if (session.nearby.is_some() || network.following.is_some()) && !talk.open() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
    }
    if let Ok(here) = player.single() {
        for (dot, mut node) in &mut dots {
            if let Some((_, pose)) = residents.iter().find(|(npc, _)| npc.object_id == dot.0) {
                wayfinding::place(
                    &mut node,
                    pose.translation.xz(),
                    here.translation.xz(),
                    orbit.yaw,
                );
            } else {
                node.display = Display::None;
            }
        }
    }
}

#[derive(Component)]
struct PlayerDot(Entity, crate::chart::local::PlayerRole);

fn mark_players(
    mut commands: Commands,
    map: Single<Entity, With<WardMap>>,
    here: Single<&Transform, With<Player>>,
    orbit: Res<crate::game::OrbitCamera>,
    chat: Res<crate::chat::Chat>,
    players: Query<(Entity, Ref<crate::network::RemotePlayer>, &Transform)>,
    mut markers: Query<(Entity, &PlayerDot, &mut Node)>,
) {
    let centre = here.translation.xz();
    use crate::chart::local::PlayerRole::{self, *};
    let place = |node: &mut Node, position: Vec3, role: PlayerRole| {
        wayfinding::place(node, role.point(position.xz(), centre), centre, orbit.yaw);
    };
    let mut spawn = |entity, id, position, role: PlayerRole| {
        let size = if role == Visitor { 8 } else { 14 };
        let mut node = Node {
            position_type: PositionType::Absolute,
            width: px(size),
            height: px(size),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(percent(50)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        place(&mut node, position, role);
        let mut marker = commands.spawn((
            ChildOf(*map),
            PlayerDot(entity, role),
            node,
            UiTransform::from_translation(Val2::percent(-50., -50.)),
            BorderColor::all(INK),
            BackgroundColor(match role {
                Visitor => Color::srgb(0.26, 0.9, 1.),
                Friend => Color::srgb(0.2, 0.055, 0.32),
                _ => Color::srgb(0.025, 0.18, 0.12),
            }),
            ZIndex(if role == Visitor { 1 } else { 2 }),
        ));
        let (tint, radius, angle) = match role {
            Visitor => return,
            Friend => (Color::srgb(0.86, 0.7, 1.), px(1), 0.),
            Member => (Color::srgb(0.27, 1., 0.59), percent(50), 0.),
            Leader => (GOLD, px(1), 45.),
        };
        marker.insert((
            wayfinding::MapControl::SocialPlayer(id),
            RelativeCursorPosition::default(),
            BorderColor::all(tint),
            children![(
                Node {
                    width: px(7),
                    height: px(7),
                    border_radius: BorderRadius::all(radius),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(angle)),
                BackgroundColor(tint)
            )],
        ));
    };
    for (entity, player, transform) in &players {
        if player.is_added() {
            spawn(
                entity,
                player.id,
                transform.translation,
                chat.player_role(player.id),
            );
        }
    }
    let mut remove = Vec::new();
    for (marker, dot, mut node) in &mut markers {
        if let Ok((_, player, transform)) = players.get(dot.0) {
            let role = chat.player_role(player.id);
            if dot.1 == role {
                place(&mut node, transform.translation, role);
                continue;
            }
            spawn(dot.0, player.id, transform.translation, role);
        }
        remove.push(marker);
    }
    for marker in remove {
        commands.entity(marker).despawn();
    }
}
