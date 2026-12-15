use super::*;
use crate::{cursor::Feedback, pointer::Menu, protocol::CombatInput};

#[derive(Component, Clone, Copy)]
pub(super) enum Orb {
    Health,
    Prayer,
    Run,
    Special,
    Experience,
}
#[derive(Component)]
pub(super) struct Number(Orb);
#[derive(Component)]
pub(super) struct Glass(Orb);
#[derive(Component)]
pub(super) struct Counter;

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        ..default()
    }
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer) {
    use Orb::*;
    let image = |name: &str| {
        ImageNode::new(assets.load(format!("ui/{name}.png")))
            .with_mode(bevy::ui::widget::NodeImageMode::Stretch)
    };
    for (i, (kind, icon, color)) in [
        (Health, "vitality", Color::srgb(1., 0.22, 0.17)),
        (Prayer, "prayer", Color::srgb(0.2, 0.91, 1.)),
        (Run, "agility", Color::srgb(1., 0.74, 0.12)),
        (Special, "hud-fist", Color::srgb(0.15, 1., 0.46)),
        (Experience, "skills", Color::srgb(0.6, 0.45, 1.)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut glass = image("hud-glass");
        glass.color = color;
        commands.spawn((
            kind,
            RelativeCursorPosition::default(),
            image("hud-orb"),
            Node {
                position_type: PositionType::Absolute,
                right: px(241),
                top: px(12 + 45 * i as i32),
                width: px(84),
                height: px(42),
                ..default()
            },
            children![
                (
                    Glass(kind),
                    glass,
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(5),
                        bottom: px(5),
                        width: px(32),
                        height: px(32),
                        ..default()
                    }
                ),
                (image(icon), rect(51., 9., 24., 24.)),
                (
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..rect(8., 0., 34., 42.)
                    },
                    children![(Number(kind), lettering(assets, "", 18., GOLD, true))]
                )
            ],
        ));
    }
    commands.spawn((
        Counter,
        RelativeCursorPosition::default(),
        Node {
            position_type: PositionType::Absolute,
            top: px(196),
            right: px(331),
            padding: UiRect::axes(px(10), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(INK),
        BorderColor::all(GOLD),
        lettering(assets, "", 17., GOLD, true),
    ));
}

pub(super) fn update(
    mut session: ResMut<GameSession>,
    mut network: ResMut<NetworkClient>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    menu: Res<Menu>,
    atlas: Single<&Node, (With<wayfinding::Atlas>, Without<Glass>, Without<Counter>)>,
    mut feedback: ResMut<Feedback>,
    mut faces: Query<(&Orb, &RelativeCursorPosition, &mut ImageNode), Without<Glass>>,
    mut fills: Query<(&Glass, &mut ImageNode, &mut Node), Without<Counter>>,
    mut numbers: Query<(&Number, &mut Text, &mut TextColor), Without<Counter>>,
    counter: Single<(&mut Node, &mut Text), With<Counter>>,
) {
    use Orb::*;
    let bout = pack::active_bout(&session);
    let (hp, prayer) = crate::actions::bout_capacity(&session.state);
    let special = bout.map_or_else(
        || {
            session
                .state
                .combat(&db.game)
                .is_some_and(|(kit, _)| kit.special > 0)
        },
        |b| b.special > 0,
    );
    let (mut panel, mut total) = counter.into_inner();
    let run = network.run;
    let value = |kind| match kind {
        Health => bout.map_or((hp, hp, false), |b| (b.health, b.maximum, false)),
        Prayer => bout.map_or((prayer, prayer, false), |b| (b.prayer, prayer, b.protected)),
        Run => (run.energy.floor() as u16, 100, run.enabled),
        Special => (
            if special { 100 } else { 0 },
            100,
            bout.is_some_and(|b| b.charged),
        ),
        Experience => (1, 1, panel.display != Display::None),
    };
    let mut clicked = None;
    for (kind, cursor, mut image) in &mut faces {
        let (current, max, active) = value(*kind);
        let over = cursor.cursor_over()
            && !menu.consumed
            && menu.root.is_none()
            && atlas.display == Display::None;
        let name = if over {
            "ui/hud-orb-over.png"
        } else if active {
            "ui/hud-orb-on.png"
        } else {
            "ui/hud-orb.png"
        };
        if image
            .image
            .path()
            .is_none_or(|p| p.path() != std::path::Path::new(name))
        {
            image.image = assets.load(name);
        }
        if !over {
            continue;
        }
        let verb = if active { "Disable" } else { "Enable" };
        feedback.hint = Some(match kind {
            Health => format!("Bout health  {current} / {max}"),
            Prayer if bout.is_none() => format!("Prayer  {current} / {max} · Lotus Ward in bouts"),
            Prayer if current == 0 => "No Prayer charges left".into(),
            Prayer => format!("{verb} Lotus Ward [P]  {current} / {max}"),
            Run if !active && run.energy < crate::protocol::Run::MIN_START => {
                "Rest to recover run energy".into()
            }
            Run => format!("{verb} running [R]  {current}%"),
            Special if !special && bout.is_none() => "Equip hand wraps for a special".into(),
            Special if !special => "No special available this bout".into(),
            Special if bout.is_none() => "Special ready for your next bout".into(),
            Special => format!("{verb} special for the next turn"),
            Experience => format!("{verb} total XP counter"),
        });
        feedback.interactive = match kind {
            Health => false,
            Prayer => bout.is_some() && current > 0,
            Special => bout.is_some() && special,
            _ => true,
        };
        if feedback.interactive && mouse.just_pressed(MouseButton::Left) {
            clicked = Some(*kind);
        }
    }
    for (Number(kind), mut text, mut color) in &mut numbers {
        let (current, max, _) = value(*kind);
        let label = if matches!(kind, Experience) {
            "XP".into()
        } else {
            current.to_string()
        };
        if text.0 != label {
            text.0 = label;
        }
        color.set_if_neq(TextColor(if matches!(kind, Experience) {
            GOLD
        } else if current * 4 <= max {
            Color::srgb(1., 0.39, 0.29)
        } else if current * 2 <= max {
            GOLD
        } else {
            Color::srgb(0.67, 1., 0.49)
        }));
    }
    for (Glass(kind), mut image, mut node) in &mut fills {
        let (current, max, _) = value(*kind);
        let fraction = (current as f32 / max as f32).min(1.);
        let h = px(32. * fraction);
        if node.height != h {
            node.height = h;
        }
        let crop = Some(Rect::new(0., 64. * (1. - fraction), 64., 64.));
        if image.rect != crop {
            image.rect = crop;
        }
    }
    match clicked {
        Some(Experience) => {
            panel.display = if panel.display == Display::None {
                Display::Flex
            } else {
                Display::None
            }
        }
        Some(Run) if !keys.just_pressed(KeyCode::KeyR) => network.toggle_run(),
        Some(Prayer) if !keys.just_pressed(KeyCode::KeyP) => {
            if network.connected {
                network.toggle_prayer()
            } else {
                let actor = session.actor;
                crate::actions::toggle_prayer(&mut session.work, actor);
            }
        }
        Some(Special) => {
            if network.connected {
                network.combat(CombatInput::Special)
            } else {
                let GameSession {
                    state, actor, work, ..
                } = &mut *session;
                crate::actions::combat_input(&db.game, state, work, *actor, CombatInput::Special);
            }
        }
        _ => {}
    }
    if panel.display != Display::None {
        let xp = total_xp(&session, &db);
        let label = format!("Total XP   {xp}");
        if total.0 != label {
            total.0 = label;
        }
    }
}
