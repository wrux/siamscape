use super::*;
use crate::scroll::{Focus, Gesture, lines};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};

#[derive(Resource, Default)]
pub(crate) struct Wheel {
    pub zoom: f32,
    pub targets: isize,
    pub chat: isize,
    pub guide: isize,
    pub journal: isize,
    pub pack: isize,
    pub spells: isize,
}

#[derive(Component)]
pub(super) struct GuidePanel;

pub(super) fn route(
    mut events: MessageReader<MouseWheel>,
    mut wheel: ResMut<Wheel>,
    mut gesture: Local<Gesture>,
    time: Res<Time<Real>>,
    page: Res<Page>,
    buttons: Res<ButtonInput<MouseButton>>,
    network: Res<NetworkClient>,
    menu: Res<crate::pointer::Menu>,
    market: Res<market::Market>,
    talk: Res<dialogue::Conversation>,
    guide: Res<guide::Guide>,
    atlas: Single<&Node, With<wayfinding::Atlas>>,
    panels: Query<
        (
            &RelativeCursorPosition,
            Has<tabs::Cabinet>,
            Has<crate::chat::LogPanel>,
            Has<GuidePanel>,
        ),
        (
            Without<crate::chat::SpeakerTarget>,
            Without<crate::chat::SignTarget>,
            Without<quest_marks::BookMark>,
        ),
    >,
) {
    *wheel = default();
    if events.is_empty() {
        return;
    }
    let delta: f32 = events
        .read()
        .map(|e| lines(e.y, e.unit == MouseScrollUnit::Pixel))
        .sum();
    // The atlas has its own cursor-anchored zoom. Modal panels and drag
    // operations shield the controls behind them, even at the end of a list.
    let focus = if atlas.display != Display::None
        || market.open()
        || talk.open()
        || network.trading()
        || network.paused()
        || network.comparison.is_some()
        || buttons.pressed(MouseButton::Left)
        || buttons.pressed(MouseButton::Right)
    {
        Focus::Blocked
    } else if menu.root.is_some() {
        Focus::Targets
    } else if guide.open() {
        if panels
            .iter()
            .any(|(cursor, _, _, panel)| panel && cursor.cursor_over())
        {
            Focus::Guide
        } else {
            Focus::Blocked
        }
    } else {
        let mut focus = Focus::World;
        for (cursor, cabinet, chat, _) in &panels {
            if !cursor.cursor_over() {
                continue;
            }
            if cabinet {
                focus = match *page {
                    Page::Pack => Focus::Pack,
                    Page::Quests => Focus::Journal,
                    Page::Spells => Focus::Spells,
                    _ => Focus::Blocked,
                };
                break;
            }
            if chat {
                focus = Focus::Chat;
                break;
            }
            focus = Focus::Blocked;
        }
        focus
    };
    let step = gesture.turn(focus, time.elapsed_secs_f64(), delta);
    match focus {
        Focus::World => wheel.zoom = delta.clamp(-5., 5.),
        Focus::Targets => wheel.targets = step,
        Focus::Chat => wheel.chat = -step,
        Focus::Journal => wheel.journal = step,
        Focus::Pack => wheel.pack = step,
        Focus::Spells => wheel.spells = step,
        Focus::Guide => wheel.guide = step,
        Focus::Blocked => (),
    }
}
