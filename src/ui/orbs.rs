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
}

pub(super) fn update(
    mut session: ResMut<GameSession>,
    mut page: ResMut<Page>,
    mut network: ResMut<NetworkClient>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut menu: ResMut<Menu>,
    atlas: Single<&Node, (With<wayfinding::Atlas>, Without<Glass>)>,
    mut feedback: ResMut<Feedback>,
    mut faces: Query<(&Orb, &RelativeCursorPosition, &mut ImageNode), Without<Glass>>,
    mut fills: Query<(&Glass, &mut ImageNode, &mut Node)>,
    mut numbers: Query<(&Number, &mut Text, &mut TextColor)>,
) {
    use Orb::*;
    let bout = pack::active_bout(&session);
    let (hp, prayer) = crate::actions::bout_capacity(&session.state);
    let quick = bout
        .and_then(|b| b.prayer_def(&db.game))
        .or_else(|| session.state.quick_prayer(&db.game));
    let prayer_name = quick.map_or("Prayer", |p| p.name.as_str());
    let cost = quick.map_or(1, |p| p.cost);
    let magic = session.state.autocast(&db.game).is_some();
    let special = bout.map_or_else(
        || session.state.special_bonus(&db.game) > 0,
        |b| b.special > 0,
    );
    let settings = &session.state.xp_hud;
    let run = network.run;
    let value = |kind| match kind {
        Health => bout.map_or((hp, hp, false), |b| (b.health, b.maximum, false)),
        Prayer => bout.map_or((prayer, prayer, false), |b| (b.prayer, prayer, b.protected)),
        Run => (run.energy.floor() as u16, 100, run.enabled),
        Special => (
            if special { 100 } else { 0 },
            100,
            bout.map_or(session.state.opening_special, |b| b.charged),
        ),
        Experience => (1, 1, settings.visible),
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
            Prayer if bout.is_none() => format!(
                "{prayer_name}  /  Open Prayer [{}]",
                Page::Prayer.digit(&session.state.tab_hud)
            ),
            Prayer if current == 0 => "No charges left this bout".into(),
            Prayer if current < cost => format!(
                "Choose a cheaper prayer [{}]",
                Page::Prayer.digit(&session.state.tab_hud)
            ),
            Prayer => {
                format!("{verb} {prayer_name} [P]  {current} / {max}   /   Right-click to choose")
            }
            Run if !active && run.energy < crate::protocol::Run::MIN_START => {
                "Rest to recover run energy".into()
            }
            Run => format!("{verb} running [R]  {current}%"),
            Special if magic => "Special unavailable while autocasting".into(),
            Special if !special && bout.is_none() => "Equip hand wraps for a special".into(),
            Special if !special => "No special available this bout".into(),
            Special if bout.is_none() => format!("{verb} special for the opening turn"),
            Special => format!("{verb} special for the next turn"),
            Experience => format!("{verb} XP tracker  /  Right-click to set up"),
        });
        feedback.interactive = match kind {
            Health => false,
            Prayer => true,
            Special => special,
            _ => true,
        };
        if matches!(kind, Prayer)
            && (mouse.just_pressed(MouseButton::Right)
                || mouse.just_pressed(MouseButton::Left) && (bout.is_none() || current < cost))
        {
            *page = Page::Prayer;
            continue;
        }
        if matches!(kind, Experience) && mouse.just_pressed(MouseButton::Right) {
            menu.root = Some(xp_panel::setup(&mut commands, &assets, &db, settings));
            menu.consumed = true;
        }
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
            let mut next = settings.clone();
            next.visible = !next.visible;
            network.set_xp_hud(&mut session.state, next);
        }
        Some(Run) if !keys.just_pressed(KeyCode::KeyR) => network.toggle_run(),
        Some(Prayer) if !keys.just_pressed(KeyCode::KeyP) => {
            if network.connected {
                network.toggle_prayer()
            } else {
                let actor = session.actor;
                crate::actions::toggle_prayer(&mut session.work, actor, &db.game);
            }
        }
        Some(Special) => {
            let input = if bout.is_some() {
                CombatInput::Special
            } else {
                CombatInput::OpeningSpecial {
                    enabled: !session.state.opening_special,
                }
            };
            if network.connected {
                network.combat(input)
            } else {
                let GameSession {
                    state, actor, work, ..
                } = &mut *session;
                crate::actions::combat_input(&db.game, state, work, *actor, input);
            }
        }
        _ => {}
    }
}
