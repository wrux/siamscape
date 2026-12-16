//! A second face for the skill tiles. Reuse the ordinary tile hit areas and guides.
use super::*;

#[derive(Component)]
struct Footer;
#[derive(Component)]
struct Cell(usize);
#[derive(Component)]
enum Caption {
    Left,
    Toggle,
    Right,
    Gain(usize),
    Level(usize),
}

pub(super) fn footer(assets: &AssetServer) -> impl Bundle + use<> {
    (
        Footer,
        RelativeCursorPosition::default(),
        Node {
            height: px(23),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::all(px(1)),
            padding: UiRect::horizontal(px(6)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.47, 0.36, 0.23)),
        BackgroundColor(Color::srgb(0.07, 0.055, 0.04)),
        children![
            (Caption::Left, lettering(assets, "", 16., GOLD, true)),
            (Caption::Toggle, lettering(assets, "", 15., MINT, true)),
            (Caption::Right, lettering(assets, "", 15., CREAM, true))
        ],
    )
}
const MINT: Color = Color::srgb(0.51, 0.94, 0.79);

pub(super) fn cell(assets: &AssetServer, i: usize) -> impl Bundle + use<> {
    (
        Cell(i),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            right: px(3),
            top: px(3),
            width: px(51),
            height: px(35),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor::default(),
        children![
            (
                Caption::Gain(i),
                lettering(assets, "", 16., MINT, true),
                bevy::text::LineHeight::Px(17.)
            ),
            (
                Caption::Level(i),
                lettering(assets, "", 14., GOLD, true),
                bevy::text::LineHeight::Px(15.)
            )
        ],
    )
}

#[derive(Resource, Default)]
pub(super) struct SessionView(pub bool);

pub(super) fn install(app: &mut App) {
    app.init_resource::<SessionView>()
        .add_systems(Update, update.after(journal::update));
}

fn update(
    mut previous: Local<Option<(bool, u64, u64, u64)>>,
    mut view: ResMut<SessionView>,
    page: Res<Page>,
    guide: Res<guide::Guide>,
    menu: Res<crate::pointer::Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    gains: Res<gains::Tracking>,
    mut footer: Single<(&RelativeCursorPosition, &mut BackgroundColor), With<Footer>>,
    mut cells: Query<(&Cell, &mut Node, &mut BackgroundColor), Without<Footer>>,
    mut captions: Query<(&Caption, &mut Text, &mut TextColor)>,
) {
    if *page != Page::Skills {
        return;
    }
    let hovered = footer.0.cursor_over() && !guide.open() && menu.root.is_none() && !menu.consumed;
    if hovered {
        feedback.interactive = true;
        if mouse.just_pressed(MouseButton::Left) {
            view.0 = !view.0;
        }
    }
    footer.1.set_if_neq(BackgroundColor(if hovered {
        INK
    } else {
        Color::srgb(0.07, 0.055, 0.04)
    }));
    let tracker = &gains.0;
    // Refresh the timer once a second and the tiles immediately on rewards or reset.
    let key = (
        view.0,
        total_xp(&session, &db),
        tracker.earned,
        if view.0 { tracker.session(None).1 } else { 0 },
    );
    if previous.replace(key) == Some(key) {
        return;
    }
    for (cell, mut node, mut bg) in &mut cells {
        let display = if view.0 { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if view.0 {
            bg.set_if_neq(BackgroundColor(if tracker.session(Some(cell.0)).0 > 0 {
                Color::srgb(0.075, 0.19, 0.15)
            } else {
                Color::srgb(0.17, 0.14, 0.12)
            }));
        }
    }
    for (caption, mut text, mut colour) in &mut captions {
        let value = match caption {
            Caption::Toggle => if view.0 { "< Levels" } else { "Session >" }.into(),
            Caption::Left if view.0 => {
                let seconds = tracker.session(None).1;
                format!("Session  {}:{:02}", seconds / 60, seconds % 60)
            }
            Caption::Right if view.0 => format!("+{} XP", guide::number(tracker.earned)),
            Caption::Left => format!("Total level  {}", total_level(&session, &db)),
            Caption::Right => format!("{} XP", guide::number(key.1)),
            Caption::Gain(i) if view.0 => {
                let amount = tracker.session(Some(*i)).0;
                colour.set_if_neq(TextColor(if amount == 0 {
                    Color::srgb(0.68, 0.61, 0.51)
                } else {
                    MINT
                }));
                crate::xp::short_gain(amount)
            }
            Caption::Level(i) if view.0 => {
                let xp = session
                    .state
                    .skill_xp
                    .get(&db.game.skills[*i].id)
                    .copied()
                    .unwrap_or_default();
                let raised = tracker.levels_gained(*i, xp);
                if raised > 0 {
                    format!("+{raised} Lv")
                } else {
                    format!("Lv {}", level_from_xp(xp))
                }
            }
            _ => continue,
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
