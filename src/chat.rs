use crate::{
    game::{FollowCamera, GameSession, Player},
    network::{NetworkClient, RemotePlayer},
    protocol::{CHAT_DELAY_MS, CHAT_LIMIT, Emote},
    ui::label,
};
use bevy::{
    input::{InputSystems, keyboard::KeyboardInput},
    prelude::*,
    ui::RelativeCursorPosition,
};
use std::collections::{HashMap, VecDeque};

pub fn install(app: &mut App) {
    app.init_resource::<Chat>()
        .add_systems(PreUpdate, compose.after(InputSystems))
        .add_systems(Update, update_panel.after(crate::game::work_feedback))
        .add_systems(PostUpdate, place_speech.after(TransformSystems::Propagate));
}

#[derive(Default, Resource)]
pub struct Chat {
    history: VecDeque<String>,
    bubbles: HashMap<u64, Entity>,
    nearby: bool,
    unread: u32,
    draft: Option<String>,
    next_send: f64,
    offset: usize,
}

#[derive(Component)]
struct Speech {
    owner: u64,
    remaining: f32,
}

impl Chat {
    pub fn receive(&mut self, commands: &mut Commands, owner: u64, name: &str, text: &str) {
        if self.history.len() >= 32 {
            self.history.pop_front();
        }
        self.history.push_back(format!("{name}  >  {text}"));
        if self.nearby && self.offset > 0 {
            self.offset += 1;
        }
        if !self.nearby {
            self.unread = self.unread.saturating_add(1);
        }
        let bubble = commands
            .spawn((
                Speech {
                    owner,
                    remaining: 5.,
                },
                Node {
                    position_type: PositionType::Absolute,
                    max_width: px(304),
                    padding: UiRect::axes(px(9), px(4)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50., -100.)),
                BackgroundColor(Color::srgba(0.1, 0.055, 0.03, 0.84)),
                TextLayout::justify(Justify::Center),
                label(text, 17., Color::srgb(1., 0.89, 0.36)),
            ))
            .id();
        self.bubbles.insert(owner, bubble);
    }
}

fn compose(
    mut events: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut chat: ResMut<Chat>,
    network: Res<NetworkClient>,
    guide: Res<crate::ui::guide::Guide>,
    market: Res<crate::ui::market::Market>,
    talk: Res<crate::ui::dialogue::Conversation>,
    menu: Res<crate::pointer::Menu>,
    time: Res<Time<Real>>,
) {
    if !network.connected
        || network.paused()
        || guide.open()
        || market.open()
        || talk.open()
        || menu.root.is_some()
    {
        chat.draft = None;
        events.clear();
        return;
    }
    let mut consumed = chat.draft.is_some();
    for event in events.read().filter(|ev| ev.state.is_pressed()) {
        match event.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter if !event.repeat => {
                consumed = true;
                if let Some(text) = chat.draft.take() {
                    if !text.trim().is_empty() {
                        if time.elapsed_secs_f64() < chat.next_send {
                            chat.draft = Some(text);
                        } else {
                            network.say(text);
                            chat.next_send = time.elapsed_secs_f64() + CHAT_DELAY_MS as f64 / 1000.;
                        }
                    }
                } else {
                    chat.offset = 0;
                    chat.nearby = true;
                    chat.unread = 0;
                    chat.draft = Some(String::new());
                }
            }
            KeyCode::Escape if chat.draft.is_some() => {
                chat.draft = None;
            }
            KeyCode::Backspace => {
                if let Some(draft) = &mut chat.draft {
                    draft.pop();
                }
            }
            _ => {
                if let Some(draft) = &mut chat.draft
                    && let Some(text) = &event.text
                {
                    let room = CHAT_LIMIT.saturating_sub(draft.chars().count());
                    draft.extend(text.chars().filter(|c| !c.is_control()).take(room));
                }
            }
        }
    }
    // Process text before gameplay reads shortcuts, including the frame Enter sends it.
    if consumed {
        keys.reset_all();
    }
}

#[derive(Component, Clone, Copy)]
enum Part {
    Gesture(Emote),
    Log,
    Nearby,
    Body,
    Input,
}
const INK: Color = Color::srgb(0.18, 0.1, 0.065);
const RUST: Color = Color::srgb(0.5, 0.16, 0.07);
const TEAL: Color = Color::srgb(0.035, 0.26, 0.26);

fn tab(part: Part) -> impl Bundle {
    (
        part,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(9), px(3)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        label("", 14., RUST),
    )
}

#[derive(Component)]
pub struct LogPanel;

pub fn panel() -> impl Bundle {
    (
        LogPanel,
        RelativeCursorPosition::default(),
        Node {
            flex_direction: FlexDirection::Column,
            height: px(148),
            row_gap: px(4),
            ..default()
        },
        children![
            (
                Node {
                    column_gap: px(6),
                    ..default()
                },
                children![
                    tab(Part::Log),
                    tab(Part::Nearby),
                    Node {
                        flex_grow: 1.,
                        ..default()
                    },
                    tab(Part::Gesture(Emote::Wai)),
                    tab(Part::Gesture(Emote::Wave)),
                    tab(Part::Gesture(Emote::Cheer))
                ]
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    // Exactly five complete rows, including wrapped journal messages.
                    height: px(85),
                    bottom: px(29),
                    width: percent(100),
                    overflow: Overflow::clip(),
                    ..default()
                },
                children![(
                    Part::Body,
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: px(0),
                        width: percent(100),
                        ..default()
                    },
                    bevy::text::LineHeight::Px(17.),
                    label("", 14., INK)
                )]
            ),
            (
                Part::Input,
                RelativeCursorPosition::default(),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(0),
                    width: percent(100),
                    padding: UiRect::axes(px(8), px(4)),
                    ..default()
                },
                label("", 14., TEAL),
                BackgroundColor(Color::NONE)
            )
        ],
    )
}

fn update_panel(
    mut chat: ResMut<Chat>,
    session: Res<GameSession>,
    mut network: ResMut<NetworkClient>,
    orbit: Res<crate::game::OrbitCamera>,
    target: Res<crate::game::MoveTarget>,
    menu: Res<crate::pointer::Menu>,
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time<Real>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    panel: Single<&RelativeCursorPosition, With<LogPanel>>,
    mut parts: Query<(
        &Part,
        &mut Text,
        &mut TextColor,
        Option<&RelativeCursorPosition>,
        Option<&mut BackgroundColor>,
    )>,
) {
    if buttons.just_pressed(MouseButton::Left) && !menu.consumed {
        for (part, _, _, cursor, _) in &parts {
            if !cursor.is_some_and(|c| c.cursor_over()) {
                continue;
            }
            if let Part::Gesture(kind) = part {
                if target.point().is_none()
                    && network.following.is_none()
                    && !session.work.iter().any(|job| {
                        job.owner == Some(session.actor) || job.gathering_for(session.actor)
                    })
                {
                    network.emote(*kind, None, orbit.yaw);
                }
                continue;
            }
            chat.offset = 0;
            chat.draft = None;
            chat.nearby = !matches!(part, Part::Log);
            if chat.nearby {
                chat.unread = 0;
            }
            if matches!(part, Part::Input) && network.connected {
                chat.draft = Some(String::new());
            }
        }
    }
    let lines = if chat.nearby {
        chat.history.len()
    } else {
        session.state.journal.len()
    };
    let max_offset = lines.saturating_sub(1);
    chat.offset = chat.offset.min(max_offset);
    for event in wheel.read() {
        if panel.cursor_over() && !menu.consumed {
            if event.y > 0. {
                chat.offset = (chat.offset + 1).min(max_offset);
            }
            if event.y < 0. {
                chat.offset = chat.offset.saturating_sub(1);
            }
        }
    }
    let end = lines - chat.offset;
    let start = end.saturating_sub(5);
    for (part, mut text, mut tint, cursor, bg) in &mut parts {
        let active = match part {
            Part::Gesture(kind) => network
                .gestures
                .get(&session.actor)
                .is_some_and(|g| g.kind == *kind),
            Part::Log => !chat.nearby,
            Part::Nearby => chat.nearby,
            Part::Input => chat.draft.is_some(),
            _ => false,
        };
        if let Some(mut fill) = bg {
            fill.set_if_neq(BackgroundColor(if active {
                Color::srgb(0.33, 0.155, 0.085)
            } else if cursor.is_some_and(|c| c.cursor_over()) {
                Color::srgba(0.54, 0.27, 0.09, 0.24)
            } else {
                Color::srgba(0.35, 0.15, 0.05, 0.09)
            }));
        }
        let color = if active {
            Color::srgb(1., 0.91, 0.66)
        } else {
            match part {
                Part::Body if !chat.nearby => INK,
                Part::Input | Part::Body => TEAL,
                _ => RUST,
            }
        };
        tint.set_if_neq(TextColor(color));
        let value = match part {
            Part::Gesture(Emote::Wai) => "Wai".into(),
            Part::Gesture(Emote::Wave) => "Wave".into(),
            Part::Gesture(Emote::Cheer) => "Cheer".into(),
            Part::Log if !chat.nearby && chat.offset > 0 => format!("Market log  -{}", chat.offset),
            Part::Log => "Market log".into(),
            Part::Nearby if chat.nearby && chat.offset > 0 => format!("Nearby  -{}", chat.offset),
            Part::Nearby if chat.unread > 0 => format!("Nearby ({})", chat.unread),
            Part::Nearby => "Nearby".into(),
            Part::Input if network.reconnecting => "Reconnecting to the world…".into(),
            Part::Input if !network.connected => "Nearby chat is available when connected.".into(),
            Part::Input => match &chat.draft {
                None => "Press Enter to talk nearby".into(),
                Some(draft) => {
                    let tail = draft
                        .chars()
                        .skip(draft.chars().count().saturating_sub(44))
                        .collect::<String>();
                    let prompt = if time.elapsed_secs_f64() < chat.next_send {
                        "Wait"
                    } else {
                        "Say"
                    };
                    format!("{prompt} > {tail}|")
                }
            },
            Part::Body if chat.nearby && chat.history.is_empty() => {
                format!(
                    "Players within {} tiles can hear you.\nEnter sends your message. Escape cancels.",
                    crate::protocol::CHAT_RANGE
                )
            }
            Part::Body if chat.nearby => chat
                .history
                .iter()
                .take(end)
                .skip(start)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
            Part::Body if session.state.journal.is_empty() => {
                "Welcome to Krung Thep.\nClick to walk or interact. Use arrows to turn the camera."
                    .into()
            }
            Part::Body => session.state.journal[start..end].join("\n"),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

fn place_speech(
    mut commands: Commands,
    scale: Res<UiScale>,
    time: Res<Time<Real>>,
    session: Res<GameSession>,
    camera: Single<(&Camera, &GlobalTransform), With<FollowCamera>>,
    players: Query<
        (&GlobalTransform, Option<&RemotePlayer>),
        Or<(With<Player>, With<RemotePlayer>)>,
    >,
    mut bubbles: Query<(Entity, &mut Speech, &mut Node)>,
    mut chat: ResMut<Chat>,
) {
    let (camera, view) = camera.into_inner();
    for (entity, mut speech, mut node) in &mut bubbles {
        let target = players
            .iter()
            .find(|(_, remote)| remote.map_or(session.actor, |remote| remote.id) == speech.owner);
        if chat.bubbles.get(&speech.owner) != Some(&entity)
            || speech.remaining <= time.delta_secs()
            || target.is_none()
        {
            if chat.bubbles.get(&speech.owner) == Some(&entity) {
                chat.bubbles.remove(&speech.owner);
            }
            commands.entity(entity).despawn();
            continue;
        }
        speech.remaining -= time.delta_secs();
        let (pos, remote) = target.unwrap();
        if let Ok(at) = camera.world_to_viewport(view, pos.translation() + Vec3::Y * 2.6) {
            node.display = Display::Flex;
            node.left = px(at.x / scale.0);
            node.top = px(at.y / scale.0 - if remote.is_some() { 26. } else { 2. });
        } else {
            node.display = Display::None;
        }
    }
}
