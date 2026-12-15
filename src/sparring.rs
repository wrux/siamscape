mod overhead;
use crate::{content::ContentDatabase, game::GameSession, network::NetworkClient, ui::label};
use bevy::{prelude::*, ui::RelativeCursorPosition};

#[derive(Component)]
struct Scoreboard;
#[derive(Component)]
struct Health(bool);
#[derive(Component)]
struct Prayer;
#[derive(Component)]
enum Caption {
    Score,
    Turn,
    Food,
    Prayer,
}

pub fn install(app: &mut App) {
    overhead::install(app);
    app.add_systems(Startup, setup)
        .add_systems(Update, update.after(crate::game::work_feedback));
}

fn setup(mut commands: Commands) {
    let gold = Color::srgb(1., 0.83, 0.48);
    let cream = Color::srgb(1., 0.95, 0.8);
    let meter = |opponent: bool, color| {
        (
            Node {
                width: percent(49),
                height: px(9),
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.04, 0.03)),
            children![(
                Health(opponent),
                Node {
                    height: percent(100),
                    width: percent(100),
                    ..default()
                },
                BackgroundColor(color)
            )],
        )
    };
    commands.spawn((
        Scoreboard,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            RelativeCursorPosition::default(),
            Node {
                width: px(374),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(10)),
                border: UiRect::all(px(2)),
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.085, 0.055, 0.97)),
            BorderColor::all(Color::srgb(0.78, 0.53, 0.27)),
            children![
                (Caption::Score, label("", 15., gold)),
                (
                    Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    children![
                        meter(false, Color::srgb(0.31, 0.75, 0.47)),
                        meter(true, Color::srgb(0.87, 0.29, 0.18))
                    ]
                ),
                (Caption::Turn, label("", 13., cream)),
                (Caption::Food, label("", 13., gold)),
                (
                    Prayer,
                    RelativeCursorPosition::default(),
                    BackgroundColor(Color::NONE),
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        width: percent(100),
                        height: px(30),
                        ..default()
                    },
                    children![(Caption::Prayer, label("", 14., cream))]
                )
            ]
        )],
    ));
}

fn update(
    mut session: ResMut<GameSession>,
    content: Res<ContentDatabase>,
    client: Res<NetworkClient>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu: Res<crate::pointer::Menu>,
    mut board: Single<&mut Visibility, With<Scoreboard>>,
    mut meters: Query<(&Health, &mut Node)>,
    mut captions: Query<(&Caption, &mut Text)>,
    mut button: Single<(&RelativeCursorPosition, &mut BackgroundColor), With<Prayer>>,
) {
    let Some(job) = session
        .work
        .iter()
        .find(|j| j.owner == Some(session.actor) && j.bout.is_some())
    else {
        board.set_if_neq(Visibility::Hidden);
        return;
    };
    let bout = job.bout.as_ref().unwrap();
    let Some(rules) = content
        .game
        .interactions
        .iter()
        .find(|a| a.id == job.interaction_id)
        .and_then(|d| d.bout.as_ref())
    else {
        return;
    };
    let name = content
        .world
        .objects
        .iter()
        .find(|o| o.id == job.object_id)
        .map_or("Trainer", |o| o.name.as_str());
    board.set_if_neq(Visibility::Inherited);
    for (health, mut node) in &mut meters {
        let (current, max) = if health.0 {
            (bout.opponent, rules.health)
        } else {
            (bout.health, bout.maximum)
        };
        let width = percent(100. * current as f32 / max as f32);
        if node.width != width {
            node.width = width;
        }
    }
    for (caption, mut text) in &mut captions {
        let value = match caption {
            Caption::Score => format!(
                "You {}/{}    {} {}/{}",
                bout.health, bout.maximum, name, bout.opponent, rules.health
            ),
            Caption::Food => {
                if bout.food_wait > 0 {
                    format!("Food ready in {} turns", bout.food_wait)
                } else if content
                    .game
                    .items
                    .iter()
                    .any(|i| i.healing.is_some() && session.state.inventory.contains_key(&i.id))
                {
                    format!(
                        "[{}] Pack   |   Click food to heal",
                        crate::ui::Page::Pack.digit(&session.state.tab_hud)
                    )
                } else {
                    "Bring a meal from the wok to heal".into()
                }
            }
            Caption::Turn => {
                let last = if bout.turn == 0 {
                    "Opening".into()
                } else if bout.turn % 2 == 1 && bout.last_hit == 0 {
                    "Turn skipped".into()
                } else if bout.turn % 2 == 1 {
                    format!("You dealt {}", bout.last_hit)
                } else if bout.last_hit == 0 {
                    "Blocked".into()
                } else {
                    format!("You took {}", bout.last_hit)
                };
                format!(
                    "{last}   |   Incoming {} in {:.1}s",
                    bout.incoming(rules, &content.game),
                    job.remaining
                        + if bout.turn % 2 == 0 {
                            rules.turn_ms as f32 / 1000.
                        } else {
                            0.
                        }
                )
            }
            Caption::Prayer => format!(
                "[P] {} {}   |   {} charges",
                bout.prayer_def(&content.game)
                    .map_or("Prayer", |p| p.name.as_str()),
                if bout.protected { "ON" } else { "OFF" },
                bout.prayer
            ),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    let over = button.0.cursor_over();
    button.1.set_if_neq(BackgroundColor(if bout.protected {
        Color::srgb(0.15, 0.45, 0.44)
    } else if over {
        Color::srgb(0.52, 0.24, 0.12)
    } else {
        Color::srgb(0.34, 0.18, 0.12)
    }));
    if keys.just_pressed(KeyCode::KeyP)
        || (mouse.just_pressed(MouseButton::Left) && over && !menu.consumed)
    {
        if client.connected {
            client.toggle_prayer();
        } else {
            let actor = session.actor;
            crate::actions::toggle_prayer(&mut session.work, actor, &content.game);
        }
    }
}
