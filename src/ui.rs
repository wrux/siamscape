mod compare;
pub(crate) mod dialogue;
mod gains;
pub(crate) mod guide;
mod journal;
pub(crate) use journal::Tracking;
pub(crate) mod market;
pub(crate) mod pack;
pub(crate) mod wayfinding;
use crate::actions::level_progress;
use crate::{
    content::{ContentDatabase, parse_color},
    game::{GameSession, Player},
    network::NetworkClient,
};
use bevy::{prelude::*, ui::RelativeCursorPosition};

pub struct UiPlugin;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<wayfinding::ChartState>()
            .add_systems(
                PostUpdate,
                wayfinding::show_rally.after(TransformSystems::Propagate),
            )
            .add_systems(Update, wayfinding::navigate.before(crate::pointer::point))
            .init_resource::<dialogue::Conversation>()
            .init_resource::<market::Market>()
            .init_resource::<Page>()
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
                    reconnect_notice,
                    trial_clock,
                    update_run,
                    gains::update,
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
}
#[derive(Component)]
enum Field {
    District,
    Connection,
    Prompt,
    Skill(usize),
    Worn(usize),
    Count(usize),
    Details,
    Total,
}

const GOLD: Color = Color::srgb(1., 0.81, 0.43);
const CREAM: Color = Color::srgb(0.99, 0.93, 0.8);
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
struct EnergyFill;
#[derive(Component)]
struct RunLabel;
fn update_run(
    network: Res<NetworkClient>,
    mut caption: Single<&mut Text, With<RunLabel>>,
    mut bar: Single<&mut Node, With<EnergyFill>>,
    mut controls: Query<(
        &wayfinding::MapControl,
        &RelativeCursorPosition,
        &mut BackgroundColor,
    )>,
) {
    let run = network.run;
    let mode = if run.enabled {
        "Run"
    } else if run.energy < crate::protocol::Run::MIN_START {
        "Rest"
    } else {
        "Walk"
    };
    let label = format!("[R] {mode} {}%", run.energy.floor() as u8);
    if caption.0 != label {
        caption.0 = label;
    }
    let width = percent(run.energy);
    if bar.width != width {
        bar.width = width;
    }
    for (control, cursor, mut bg) in &mut controls {
        if matches!(control, wayfinding::MapControl::Run) {
            let color = match (run.enabled, cursor.cursor_over()) {
                (true, true) => Color::srgb(0.13, 0.43, 0.32),
                (true, false) => Color::srgb(0.075, 0.31, 0.23),
                (false, true) => Color::srgb(0.35, 0.19, 0.09),
                _ => INK,
            };
            bg.set_if_neq(BackgroundColor(color));
        }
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

fn setup_ui(mut commands: Commands, content: Res<ContentDatabase>, assets: Res<AssetServer>) {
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
        children![(ClockText, label("", 16., GOLD))],
    ));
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
            frame("crest"),
            (Field::District, label("", 17., GOLD)),
            (Field::Connection, label("", 12., CREAM))
        ],
    ));
    commands.spawn((
        wayfinding::MapControl::Run,
        RelativeCursorPosition::default(),
        Node {
            position_type: PositionType::Absolute,
            right: px(241),
            top: px(13),
            width: px(124),
            height: px(47),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(8)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(5),
            ..default()
        },
        BackgroundColor(INK),
        BorderColor::all(GOLD),
        children![
            (RunLabel, label("", 13., CREAM)),
            (
                Node {
                    width: px(104),
                    height: px(6),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.1, 0.05, 0.03)),
                children![(
                    EnergyFill,
                    Node {
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(GOLD)
                )]
            )
        ],
    ));
    let minimap = commands
        .spawn((
            RelativeCursorPosition::default(),
            Node {
                right: px(12),
                top: px(12),
                align_items: AlignItems::Center,
                ..floating(224., 224.)
            },
            children![
                frame("map"),
                (
                    Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        (
                            wayfinding::MapControl::Toggle,
                            RelativeCursorPosition::default(),
                            label("[M] REGION MAP", 15., GOLD)
                        ),
                        (
                            wayfinding::North,
                            RelativeCursorPosition::default(),
                            Node {
                                padding: UiRect::horizontal(px(9)),
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BorderColor::all(GOLD),
                            BackgroundColor(INK),
                            children![label("N", 14., GOLD)]
                        )
                    ]
                )
            ],
        ))
        .id();
    let map_area = commands
        .spawn((
            WardMap,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(38),
                width: px(196),
                height: px(170),
                border: UiRect::all(px(1)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.29, 0.39, 0.28)),
            BorderColor::all(Color::srgb(0.72, 0.62, 0.42)),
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
    wayfinding::setup(&mut commands, map_area, &assets, &content);
    for o in content.world.objects.iter().filter(|o| o.patrol.is_some()) {
        let id = commands
            .spawn((
                ResidentMarker(o.id.clone()),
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
            children![frame("teak")],
            Node {
                right: px(12),
                bottom: px(12),
                row_gap: px(9),
                ..floating(282., 340.)
            },
        ))
        .id();
    let tabs = commands
        .spawn(Node {
            column_gap: px(4),
            ..default()
        })
        .id();
    commands.entity(panel).add_child(tabs);
    for (page, title, icon) in [
        (Page::Skills, "Skills", "skills"),
        (Page::Pack, "Pack", "pack"),
        (Page::Quests, "Quests", "quests"),
    ] {
        let button = commands
            .spawn((
                RelativeCursorPosition::default(),
                Tab(page),
                BackgroundColor(INK),
                Node {
                    width: px(82),
                    height: px(46),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(3),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.61, 0.43, 0.24)),
                children![
                    (
                        art(icon),
                        Node {
                            width: px(26),
                            height: px(26),
                            ..default()
                        }
                    ),
                    label(title, 12., CREAM)
                ],
            ))
            .id();
        commands.entity(tabs).add_child(button);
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
    let skill_grid = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(3),
            row_gap: px(3),
            ..default()
        })
        .id();
    commands.entity(skills).add_child(skill_grid);
    for (i, skill) in content.game.skills.iter().enumerate() {
        let tile = commands
            .spawn((
                SkillTile(i),
                RelativeCursorPosition::default(),
                Node {
                    width: px(82),
                    height: px(27),
                    padding: UiRect::horizontal(px(3)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BorderColor::all(parse_color(&skill.color).with_alpha(0.57)),
                BackgroundColor(INK),
                children![
                    (
                        ImageNode::new(
                            assets
                                .load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into()))
                        ),
                        Node {
                            width: px(23),
                            height: px(23),
                            ..default()
                        }
                    ),
                    label(skill.short.as_deref().unwrap_or(&skill.name), 11., CREAM),
                    (Field::Skill(i), label("", 13., GOLD))
                ],
            ))
            .id();
        commands.entity(skill_grid).add_child(tile);
    }
    commands
        .entity(skills)
        .with_child((Field::Total, label("", 12., GOLD)));
    pack::controls(&mut commands, pack);
    let grid = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(4),
            row_gap: px(4),
            ..default()
        })
        .id();
    commands
        .entity(pack)
        .add_child(grid)
        .with_child((Field::Details, label("", 13., CREAM)));
    for i in 0..crate::inventory::PAGE_SIZE {
        let slot = commands
            .spawn((
                RelativeCursorPosition::default(),
                Slot(i),
                BackgroundColor(Color::srgba(0.11, 0.06, 0.04, 0.6)),
                Node {
                    width: px(47),
                    height: px(36),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor::all(Color::srgb(0.42, 0.30, 0.19)),
                children![
                    (
                        SlotIcon(i),
                        ImageNode::default(),
                        Node {
                            width: px(32),
                            height: px(32),
                            ..default()
                        }
                    ),
                    (
                        Field::Worn(i),
                        label("", 12., Color::srgb(0.52, 1., 0.92)),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(1),
                            top: px(0),
                            ..default()
                        }
                    ),
                    (
                        Field::Count(i),
                        label("", 13., GOLD),
                        BackgroundColor(Color::srgba(0.08, 0.04, 0.02, 0.91)),
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(0),
                            bottom: px(0),
                            padding: UiRect::horizontal(px(2)),
                            ..default()
                        }
                    )
                ],
            ))
            .id();
        commands.entity(grid).add_child(slot);
    }
    journal::setup(&mut commands, quests, content.game.quests.len());
    commands.spawn((
        RelativeCursorPosition::default(),
        Node {
            left: px(12),
            bottom: px(12),
            row_gap: px(4),
            ..floating(520., 176.)
        },
        children![frame("journal"), crate::chat::panel()],
    ));
    commands.spawn((
        PromptPanel,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(198),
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
            children![(Field::Prompt, label("", 15., GOLD))]
        )],
    ));
}
#[derive(Component)]
struct SlotIcon(usize);

fn switch_page(
    talk: Res<dialogue::Conversation>,
    guide: Res<guide::Guide>,
    menu: Res<crate::pointer::Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut preview: Local<Option<bool>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut page: ResMut<Page>,
    mut tabs: Query<(&RelativeCursorPosition, &Tab, &mut BackgroundColor)>,
    mut panes: Query<(&Pane, &mut Node)>,
) {
    if guide.open() || talk.open() {
        return;
    }
    if *preview.get_or_insert_with(|| std::env::var_os("SIAMSCAPE_PREVIEW_TABS").is_some()) {
        let index = (time.elapsed_secs() / 4.0 + 0.5) as usize;
        page.set_if_neq([Page::Skills, Page::Pack, Page::Quests][index.saturating_sub(1) % 3]);
    }
    for (key, choice) in [
        (KeyCode::Digit1, Page::Skills),
        (KeyCode::Digit2, Page::Pack),
        (KeyCode::Digit3, Page::Quests),
    ] {
        if keys.just_pressed(key) {
            *page = choice;
        }
    }
    for (interaction, tab, _) in &tabs {
        if !menu.consumed && interaction.cursor_over() && mouse.just_pressed(MouseButton::Left) {
            page.set_if_neq(tab.0);
        }
    }
    for (interaction, tab, mut color) in &mut tabs {
        let fill = if tab.0 == *page {
            Color::srgb(0.52, 0.18, 0.10)
        } else if interaction.cursor_over() {
            Color::srgb(0.4, 0.29, 0.18)
        } else {
            INK
        };
        color.set_if_neq(BackgroundColor(fill));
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
    mut tiles: Query<(&SkillTile, &RelativeCursorPosition, &mut BackgroundColor)>,
    mut icons: Query<(&SlotIcon, &mut ImageNode, &mut Visibility), Without<PromptPanel>>,
) {
    let game = &content.game;
    let stack = |index| {
        let id = session.state.pack_id(view.index(index))?;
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
    for (_, cursor, mut background) in &mut tiles {
        background.set_if_neq(BackgroundColor(if cursor.cursor_over() {
            Color::srgb(0.42, 0.21, 0.10)
        } else {
            INK
        }));
    }
    for (field, mut text) in &mut fields {
        let value = match field {
            Field::Skill(i) => {
                let points = xp(&game.skills[*i].id);
                level_from_xp(points).to_string()
            }
            Field::Total => format!(
                "Total level {}  |  Click a skill for its guide",
                game.skills
                    .iter()
                    .map(|s| u32::from(level_from_xp(xp(&s.id))))
                    .sum::<u32>()
            ),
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
                    "Move to an empty slot or\nswap with another item.".into()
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
                    } else {
                        format!("{} x{}\n{}", item.name, count, item.description)
                    }
                } else {
                    format!(
                        "Pack   {} item types\nClick to use. Drag to move.",
                        session.state.inventory.len()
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
struct PlayerDot(Entity);

fn mark_players(
    mut commands: Commands,
    map: Single<Entity, With<WardMap>>,
    here: Single<&Transform, With<Player>>,
    orbit: Res<crate::game::OrbitCamera>,
    players: Query<(Entity, Ref<crate::network::RemotePlayer>, &Transform)>,
    mut markers: Query<(Entity, &PlayerDot, &mut Node)>,
) {
    let place = |node: &mut Node, position: Vec3| {
        wayfinding::place(node, position.xz(), here.translation.xz(), orbit.yaw);
    };
    for (entity, player, transform) in &players {
        if !player.is_added() {
            continue;
        }
        let mut node = Node {
            position_type: PositionType::Absolute,
            width: px(8),
            height: px(8),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        };
        place(&mut node, transform.translation);
        commands.entity(*map).with_child((
            PlayerDot(entity),
            node,
            UiTransform::from_translation(Val2::percent(-50., -50.)),
            BorderColor::all(INK),
            BackgroundColor(Color::srgb(0.26, 0.9, 1.)),
            ZIndex(1),
        ));
    }
    for (marker, dot, mut node) in &mut markers {
        if let Ok((_, _, transform)) = players.get(dot.0) {
            place(&mut node, transform.translation);
        } else {
            commands.entity(marker).despawn();
        }
    }
}
