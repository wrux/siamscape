use bevy::{prelude::*, ui::RelativeCursorPosition};

use crate::ui::wayfinding::{self, Atlas, MapControl};
use crate::{
    content::ContentDatabase,
    cursor::{Feedback, Intent},
    game::{FollowCamera, GameSession, MoveTarget, PendingInteraction},
    protocol::GroupAction,
    ui::{WardMap, label, pack},
    world::WorldInteractable,
};

#[derive(Resource, Default)]
pub struct Menu {
    pub(crate) root: Option<Entity>,
    pub(crate) origin: Vec2,
    pub consumed: bool,
}

#[derive(Component)]
pub enum Choice {
    Use(Vec3, WorldInteractable),
    MapRecipe(crate::navigation::Stop),
    SetWorn(String, bool),
    RestoreEnergy(String),
    Cast(String, bool),
    Examine(String),
    Walk(Vec3),
    Rally(Vec2),
    Follow(Option<u64>),
    Compare(u64),
    Message(u64, String),
    PrivateChat(bool),
    Group(GroupAction),
    Ignore(u64),
    Unignore(u8),
    Greet(u64),
    Tabs(crate::protocol::TabHud),
    Xp(crate::protocol::XpHud),
    ResetSessionXp,
    Face(f32),
    Cancel,
}

const WIDTH: f32 = 292.;
const ROW: f32 = 27.;
const GOLD: Color = Color::srgb(1., 0.81, 0.43);
const HOVER: Color = Color::srgb(0.47, 0.19, 0.09);

impl Menu {
    pub(crate) fn close(&mut self, commands: &mut Commands) {
        if let Some(root) = self.root.take() {
            commands.entity(root).despawn();
        }
    }

    pub(crate) fn open(
        &mut self,
        commands: &mut Commands,
        bounds: Vec2,
        cursor: Vec2,
        title: &str,
        choices: Vec<(String, Choice)>,
    ) {
        let height = ROW * (choices.len() + 1) as f32 + 10.;
        let left = (cursor.x - WIDTH * 0.5).clamp(0., (bounds.x - WIDTH).max(0.));
        let top = (cursor.y - 10.).clamp(0., (bounds.y - height).max(0.));
        let root = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(left),
                    top: px(top),
                    width: px(WIDTH),
                    height: px(height),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(2)),
                    padding: UiRect::all(px(3)),
                    ..default()
                },
                GlobalZIndex(100),
                BackgroundColor(Color::srgb(0.16, 0.106, 0.075)),
                BorderColor::all(Color::srgb(0.71, 0.49, 0.25)),
            ))
            .id();
        let row = Node {
            height: px(ROW),
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(8)),
            ..default()
        };
        commands.entity(root).with_children(|parent| {
            parent.spawn((
                row.clone(),
                BackgroundColor(Color::srgb(0.09, 0.05, 0.04)),
                children![label(title, 14., GOLD)],
            ));
            for (text, choice) in choices {
                parent.spawn((
                    choice,
                    row.clone(),
                    RelativeCursorPosition::default(),
                    BackgroundColor(Color::NONE),
                    children![label(&text, 14., Color::srgb(1., 0.95, 0.81))],
                ));
            }
        });
        self.root = Some(root);
    }
}

pub(crate) fn hit_distance(ray: &Ray3d, transform: &GlobalTransform, size: Vec3) -> Option<f32> {
    // Intersect a local box anchored at the feet, including rays parallel to a face.
    let inverse = transform.affine().inverse();
    let origin = inverse.transform_point3(ray.origin) - Vec3::Y * size.y * 0.5;
    let dir = inverse.transform_vector3(*ray.direction);
    let mut near = 0_f32;
    let mut far = f32::INFINITY;
    for i in 0..3 {
        let half = size[i] * 0.5;
        if dir[i].abs() < 1e-6 {
            if origin[i].abs() > half {
                return None;
            }
            continue;
        }
        let a = (-half - origin[i]) / dir[i];
        let b = (half - origin[i]) / dir[i];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

pub fn point(
    (
        guide,
        market,
        talk,
        mut selection,
        mut tracking,
        chart,
        mut gains,
        mut chat,
        private_tab,
        group_tab,
        chat_lines,
    ): (
        Res<crate::ui::guide::Guide>,
        Res<crate::ui::market::Market>,
        Res<crate::ui::dialogue::Conversation>,
        ResMut<pack::Selection>,
        ResMut<crate::ui::Tracking>,
        Res<wayfinding::ChartState>,
        ResMut<crate::ui::gains::Tracking>,
        ResMut<crate::chat::Chat>,
        Single<&RelativeCursorPosition, With<crate::chat::PrivateTab>>,
        Single<&RelativeCursorPosition, With<crate::chat::GroupTab>>,
        Query<(&crate::chat::Line, &RelativeCursorPosition)>,
    ),
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    (panels, mut orbit, mut here, mut atlas, controls, mut network, others): (
        Query<(&RelativeCursorPosition, Has<WardMap>), Without<Choice>>,
        ResMut<crate::game::OrbitCamera>,
        Single<&mut Transform, With<crate::game::Player>>,
        Single<&mut Node, With<Atlas>>,
        Query<(&MapControl, &RelativeCursorPosition)>,
        ResMut<crate::network::NetworkClient>,
        Query<(&crate::network::RemotePlayer, &GlobalTransform, &Name)>,
    ),
    cameras: Query<(&Camera, &GlobalTransform), With<FollowCamera>>,
    targets: Query<(
        Entity,
        &GlobalTransform,
        &WorldInteractable,
        Option<&crate::world::SightObstacle>,
        Option<&Visibility>,
    )>,
    mut rows: Query<(&Choice, &RelativeCursorPosition, &mut BackgroundColor)>,
    mut menu: ResMut<Menu>,
    content: Res<ContentDatabase>,
    mut target: ResMut<MoveTarget>,
    mut pending: ResMut<PendingInteraction>,
    mut session: ResMut<GameSession>,
    mut feedback: ResMut<Feedback>,
) {
    let left = buttons.just_pressed(MouseButton::Left);
    let right = buttons.just_pressed(MouseButton::Right);
    feedback.interactive = false;
    feedback.hovered = None;
    feedback.hint = None;
    if keys.any_just_pressed([
        KeyCode::Escape,
        KeyCode::KeyE,
        KeyCode::KeyW,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
    ]) || selection
        .0
        .as_ref()
        .is_some_and(|id| !session.state.inventory.contains_key(id))
    {
        selection.0 = None;
    }
    menu.consumed = network.paused() || guide.open() || market.open() || talk.open();
    if network.comparison.is_some() {
        if menu.consumed
            || left
            || right
            || keys.just_pressed(KeyCode::Escape)
            || atlas.display != Display::None
        {
            network.comparison = None;
        }
        menu.consumed = true;
        return;
    }
    if menu.consumed {
        return;
    }
    let open = atlas.display != Display::None;
    let hover =
        controls
            .iter()
            .filter(|(_, c)| c.cursor_over())
            .min_by_key(|(kind, _)| match kind {
                MapControl::Objective | MapControl::ClearPin => 0,
                MapControl::Chart | MapControl::Teammate(_) => 2,
                _ => 1,
            });
    if hover.is_some() {
        feedback.interactive = true;
    }
    let toggle = keys.just_pressed(KeyCode::KeyM)
        || (left && menu.root.is_none() && matches!(hover, Some((MapControl::Toggle, _))));
    if open || toggle {
        menu.close(&mut commands);
        menu.consumed = true;
        if toggle || keys.just_pressed(KeyCode::Escape) {
            atlas.display = if open { Display::None } else { Display::Flex };
        } else if left || right {
            let bounds = wayfinding::map_rect(&content.world);
            let world = &content.world;
            let mut visit = None;
            let (city, arrival) = match hover {
                Some((MapControl::ClearPin, _)) => {
                    *tracking = default();
                    return;
                }
                Some((MapControl::Objective, _)) => {
                    let Some(goal) = tracking.point else { return };
                    visit = tracking
                        .resident(&content, &session.state)
                        .map(|id| (id, goal));
                    (
                        None,
                        world.beside(here.translation.xz(), goal, tracking.radius),
                    )
                }
                Some((MapControl::City(id), _)) => (Some(id.as_str()), world.city_arrival(id)),
                Some((MapControl::Chart, cursor)) => {
                    let Some(uv) = cursor.normalized else { return };
                    if let Some((i, goal)) = chart.site {
                        let obj = &world.objects[i];
                        visit = obj.patrol.as_ref().map(|_| (obj.id.as_str(), goal));
                        (
                            None,
                            world.beside(here.translation.xz(), goal, obj.collision_radius),
                        )
                    } else {
                        let p = world.clamp_point(chart.view.point(bounds, uv));
                        (None, world.chart_landing(p))
                    }
                }
                _ if right => return,
                _ => {
                    atlas.display = Display::None;
                    return;
                }
            };
            let Some(arrival) = arrival else { return };
            selection.0 = None;
            pending.0 = None;
            if left {
                target.set(None);
                session.nearby = None;
                if network.connected {
                    if let Some((id, _)) = visit {
                        network.teleport_to_resident(id);
                    } else {
                        network.teleport(city, arrival.xz());
                    }
                } else {
                    crate::actions::cancel(&mut session.work, 0);
                    network.gestures.clear();
                    session.state.cancel_trial("Teleporting stops the clock.");
                    here.translation = arrival;
                }
            } else if let Some((id, goal)) = visit {
                target.visit(world, here.translation.xz(), goal, Some(id));
            } else {
                target.set(Some(arrival));
                if matches!(hover, Some((MapControl::Objective, _))) {
                    target.station = tracking.station;
                }
            }
            atlas.display = Display::None;
        }
        return;
    }
    if keys.just_pressed(KeyCode::Escape)
        && menu.root.is_none()
        && session
            .work
            .iter()
            .any(|w| w.gathering_for(session.actor) || w.casting_for(session.actor))
    {
        if network.connected {
            network.stop_gathering();
        } else {
            crate::actions::cancel(&mut session.work, 0);
        }
    }
    if network.following.is_some()
        && menu.root.is_none()
        && keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyE])
    {
        network.follow(None);
    }
    if menu.root.is_some() {
        if keys.just_pressed(KeyCode::Escape) || buttons.pressed(MouseButton::Middle) {
            menu.close(&mut commands);
            return;
        }
        for (choice, cursor, mut color) in &mut rows {
            color.set_if_neq(BackgroundColor(if cursor.cursor_over() {
                HOVER
            } else {
                Color::NONE
            }));
            if cursor.cursor_over() {
                feedback.interactive = true;
            }
            if !left || !cursor.cursor_over() {
                continue;
            }
            match choice {
                Choice::Message(id, name) => chat.message(*id, name.clone()),
                Choice::Ignore(id) => network.ignore(*id),
                Choice::Unignore(slot) => network.unignore(*slot),
                Choice::Group(action) => network.group(action.clone()),
                Choice::PrivateChat(enabled) => network.private_chat(*enabled),
                Choice::Compare(id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    network.compare(*id);
                }
                Choice::Greet(id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    network.emote(crate::protocol::Emote::Wai, Some(*id), orbit.yaw);
                }
                Choice::Follow(id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    target.set(None);
                    pending.0 = None;
                    selection.0 = None;
                    network.follow(*id);
                }
                Choice::Rally(point) => {
                    network.mark_ground(*point);
                    feedback.mark(menu.origin, Intent::Use);
                }
                Choice::Walk(pos) => {
                    feedback.mark(menu.origin, Intent::Walk);
                    target.set(Some(*pos));
                    pending.0 = None;
                }
                Choice::MapRecipe(stop) => {
                    tracking.pin_training(*stop);
                    atlas.display = Display::Flex;
                }
                Choice::Use(pos, action) => {
                    feedback.mark(menu.origin, Intent::Use);
                    target.set(Some(*pos));
                    pending.0 = Some(action.clone());
                }
                Choice::SetWorn(id, worn) => {
                    feedback.mark(menu.origin, Intent::Use);
                    selection.0 = None;
                    if network.connected {
                        network.set_worn(id.clone(), *worn);
                    } else {
                        session.state.set_worn(&content.game, id, *worn);
                    }
                }
                Choice::Cast(id, repeat) => {
                    crate::ui::spellbook::cast(
                        &mut session,
                        &content,
                        &network,
                        &mut target,
                        &mut pending,
                        id,
                        *repeat,
                    );
                }
                Choice::RestoreEnergy(item_id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    if network.run.energy >= 100. {
                        session
                            .state
                            .journal
                            .push("Your run energy is already full.".into());
                    } else if network.connected {
                        network.restore_energy(item_id.clone());
                    } else {
                        crate::actions::restore_energy(
                            &mut network.run,
                            &mut session.state,
                            &content.game,
                            item_id,
                        );
                    }
                }
                Choice::Examine(text) => {
                    feedback.mark(menu.origin, Intent::Use);
                    session.state.journal.push(text.clone());
                }
                Choice::Tabs(settings) => network.set_tab_hud(&mut session.state, *settings),
                Choice::Xp(settings) => network.set_xp_hud(&mut session.state, settings.clone()),
                Choice::ResetSessionXp => gains.0.earned = 0,
                Choice::Face(yaw) => orbit.yaw = *yaw,
                Choice::Cancel => {}
            }
            break;
        }
        if left || right {
            menu.close(&mut commands);
        }
        if left {
            menu.consumed = true;
            return;
        }
    }
    if menu.root.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        network.toggle_run();
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(pointer) = window.cursor_position() else {
        return;
    };
    if let Some((MapControl::Rally(point), _)) = hover {
        // Only accept clicks on the point drawn last frame, even if a new mark just arrived.
        if network.rally.as_ref().is_none_or(|r| r.point != *point) {
            return;
        }
        feedback.hint = Some("Walk to marker  /  Right-click to hide".into());
        if right {
            network.rally = None;
            menu.consumed = true;
        } else if left {
            selection.0 = None;
            pending.0 = None;
            target.set(Some(Vec3::new(point.x, 0., point.y)));
            feedback.mark(pointer, Intent::Walk);
            menu.consumed = true;
        }
        return;
    }
    if matches!(hover, Some((MapControl::Checkpoint, _))) {
        if left
            && let Some((_, _, id)) = session.checkpoint(&content)
            && let Some((_, pose, action, _, _)) =
                targets.iter().find(|(_, _, a, _, _)| a.object_id == id)
        {
            feedback.mark(pointer, Intent::Use);
            selection.0 = None;
            target.set(Some(pose.translation()));
            pending.0 = Some(action.clone());
            menu.consumed = true;
        }
        return;
    }
    if network.connected
        && let Some((id, name)) = chat_lines
            .iter()
            .find_map(|(line, pos)| if pos.cursor_over() { line.peer() } else { None })
    {
        feedback.interactive = true;
        feedback.hint = Some(format!("{name}  /  Right-click for options"));
        if right {
            let mut options = vec![];
            if !session.state.private_chat_off {
                options.push((format!("Message {name}"), Choice::Message(id, name.into())));
            }
            options.push((format!("Ignore {name}"), Choice::Ignore(id)));
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                name,
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if group_tab.cursor_over() && network.connected {
        feedback.interactive = true;
        feedback.hint = Some("Right-click for invitations and group members".into());
        if right {
            let mut options = vec![];
            let title = if let Some((token, name)) = &chat.invitation {
                for (label, accept) in [("Accept invitation", true), ("Decline", false)] {
                    options.push((
                        label.into(),
                        Choice::Group(GroupAction::Respond {
                            token: *token,
                            accept,
                        }),
                    ));
                }
                format!("Invitation from {name}")
            } else if !chat.members.is_empty() {
                for (idx, (id, name)) in chat.members.iter().enumerate() {
                    let role = if idx == 0 { "Leader" } else { "Member" };
                    if *id == session.actor {
                        options.push((format!("{role}  {name} (you)"), Choice::Cancel));
                    } else {
                        options.push((
                            format!("{role}  {name}"),
                            Choice::Message(*id, name.clone()),
                        ));
                    }
                }
                options.push((
                    "Leave group".into(),
                    Choice::Group(GroupAction::Leave {
                        revision: chat.revision,
                    }),
                ));
                format!(
                    "Group   {}/{}",
                    chat.members.len(),
                    crate::protocol::GROUP_LIMIT
                )
            } else {
                "Invite a nearby player".into()
            };
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                &title,
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if private_tab.cursor_over() && network.connected {
        feedback.interactive = true;
        feedback.hint = Some("Right-click for privacy and ignore list".into());
        if right {
            let off = session.state.private_chat_off;
            let ignored = &session.state.ignored;
            let mut options = vec![(
                (if off {
                    "Turn private chat on"
                } else {
                    "Turn private chat off"
                })
                .into(),
                Choice::PrivateChat(off),
            )];
            for entry in ignored {
                options.push((
                    format!("Unignore #{}  {}", entry.slot, entry.name),
                    Choice::Unignore(entry.slot),
                ));
            }
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                &format!(
                    "Chat   /   Ignored {} of {}",
                    ignored.len(),
                    crate::protocol::IGNORE_LIMIT
                ),
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if let Some((MapControl::Compass, _)) = hover {
        feedback.hint = Some("Face north  /  Right-click for directions".into());
        if left {
            orbit.yaw = 0.;
        } else if right {
            use std::f32::consts::{FRAC_PI_2, PI};
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                "Face direction",
                vec![
                    ("North".into(), Choice::Face(0.)),
                    ("East".into(), Choice::Face(-FRAC_PI_2)),
                    ("South".into(), Choice::Face(PI)),
                    ("West".into(), Choice::Face(FRAC_PI_2)),
                    ("Cancel".into(), Choice::Cancel),
                ],
            );
        }
        menu.consumed = left || right;
        return;
    }
    if matches!(hover, Some((MapControl::Toggle, _))) {
        feedback.hint = Some("Open region map [M]".into());
        return;
    }
    if let Some((MapControl::Teammate(id), _)) = hover
        && let Some(leader) = chat.group_role(*id)
        && let Some((_, transform, name)) = others.iter().find(|(other, ..)| other.id == *id)
    {
        let position = transform.translation();
        let distance = position.xz().distance(here.translation.xz());
        let role = if leader { "Leader" } else { "Group" };
        let name = name.as_str();
        feedback.hint = Some(format!(
            "{role}  /  {name}  /  {distance:.0} units  /  Right-click for options"
        ));
        if right {
            let mut options = vec![(format!("Walk to {name}"), Choice::Walk(position))];
            if network
                .following
                .as_ref()
                .is_some_and(|(other, _)| other == id)
            {
                options.push(("Stop following".into(), Choice::Follow(None)));
            } else if distance <= crate::protocol::FOLLOW_RANGE {
                options.push((format!("Follow {name}"), Choice::Follow(Some(*id))));
            }
            options.push((format!("Message {name}"), Choice::Message(*id, name.into())));
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                name,
                options,
            );
            menu.consumed = true;
            return;
        }
    }
    let mut over_panel = false;
    for (cursor, map) in &panels {
        if !cursor.cursor_over() {
            continue;
        }
        over_panel = true;
        if left
            && map
            && let Some(uv) = cursor.normalized
            && let Some(point) =
                crate::chart::local::unproject(uv, here.translation.xz(), orbit.yaw)
        {
            selection.0 = None;
            feedback.mark(pointer, Intent::Walk);
            pending.0 = None;
            let p = content.world.clamp_point(point);
            target.set(Some(Vec3::new(p.x, 0., p.y)));
            return;
        }
    }
    if over_panel {
        return;
    }
    let Ok((camera, view)) = cameras.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(view, pointer) else {
        return;
    };
    // Find the first surface on a sloped hillside, even above the horizon.
    let ground = if content
        .world
        .hills
        .iter()
        .any(|h| (here.translation.xz() - Vec2::from_array(h.center)).length() < 100.)
    {
        (1..=360)
            .map(|i| ray.get_point(i as f32 * 0.25))
            .find(|p| p.y <= content.world.height(p.xz()))
    } else {
        ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
            .map(|t| ray.get_point(t.min(90.)))
    }
    .map(|p| {
        let p = content.world.clamp_point(p.xz());
        Vec3::new(p.x, 0., p.y)
    });
    let hit = targets
        .iter()
        .filter_map(|(entity, transform, action, sight, visibility)| {
            if visibility == Some(&Visibility::Hidden) {
                return None;
            }
            let hit = if let Some([x, y, z, w, h, d]) = sight.and_then(|s| s.active_pick_box()) {
                let counter = transform.mul_transform(Transform::from_xyz(x, y, z));
                hit_distance(&ray, &counter, Vec3::new(w, h, d))
            } else {
                hit_distance(&ray, transform, action.pick_size)
            };
            hit.map(|d| (d, transform.translation(), action, entity))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    feedback.interactive = hit.is_some();
    feedback.hovered = hit.map(|h| h.3);
    if let Some((_, _, action, _)) = hit
        && let Some(job) = session.busy(&content, &action.object_id, &action.interaction_id)
    {
        feedback.hint = Some(format!(
            "{}  /  {}\nRight-click for options",
            action.name,
            job.availability()
        ));
    } else if let Some((_, _, action, _)) = hit
        && action.stock_resource.is_some()
        && let Some(job) = crate::world::recovering(&session, &content, action)
    {
        feedback.hint = Some(format!(
            "{}  /  Restocking in {:.0}s\nRight-click for options",
            action.name,
            job.remaining.ceil()
        ));
    }
    if let Some(id) = selection.0.as_deref() {
        if right {
            selection.0 = None;
            return;
        }
        if let Some((_, pos, action, _)) = hit
            && let Some(item) = content.game.items.iter().find(|i| i.id == id)
        {
            let matches = pack::uses(&content, &session.state, &action.object_id, id);
            let mut usable = matches.iter().filter(|u| u.missing.is_none()).peekable();
            let first = usable.next();
            let reason = matches
                .first()
                .and_then(|u| u.missing.as_deref())
                .unwrap_or("Cannot use that here");
            feedback.interactive = first.is_some();
            let hint = first.map_or(reason, |u| {
                if usable.peek().is_some() {
                    "Choose an action"
                } else {
                    &u.def.prompt
                }
            });
            feedback.hint = Some(format!("Use {} on {}\n{}", item.name, action.name, hint));
            if !left {
                return;
            }
            let Some(first) = first else { return };
            let chosen = |id: &str| WorldInteractable {
                interaction_id: id.to_owned(),
                ..action.clone()
            };
            if usable.peek().is_some() || item.confirm_use {
                let mut options = matches
                    .iter()
                    .filter(|u| u.missing.is_none())
                    .map(|u| {
                        (
                            format!("{}  ({} {})", u.def.prompt, u.quantity, item.name),
                            Choice::Use(pos, chosen(&u.def.id)),
                        )
                    })
                    .collect::<Vec<_>>();
                options.push(("Cancel".into(), Choice::Cancel));
                menu.origin = pointer;
                menu.open(
                    &mut commands,
                    window.size() / scale.0,
                    pointer / scale.0,
                    &format!("Use {}", item.name),
                    options,
                );
            } else {
                feedback.mark(pointer, Intent::Use);
                target.set(Some(pos));
                pending.0 = Some(chosen(&first.def.id));
            }
            selection.0 = None;
            return;
        }
        if left {
            selection.0 = None;
        }
    }
    let other = others
        .iter()
        .filter_map(|(p, pose, name)| {
            if pose.translation().distance_squared(here.translation)
                > crate::protocol::FOLLOW_RANGE.powi(2)
            {
                return None;
            }
            hit_distance(&ray, pose, Vec3::new(1., 2.4, 1.))
                .map(|distance| (distance, p.id, name.as_str()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((dist, _, name)) = other
        && hit.is_none_or(|h| dist < h.0)
        && selection.0.is_none()
    {
        feedback.interactive = true;
        feedback.hint = Some(format!("{}  /  Right-click for options", name));
    }
    if !left && !right {
        return;
    }
    if left {
        if let Some((_, pos, action, _)) = hit {
            feedback.mark(pointer, Intent::Use);
            target.set(Some(pos));
            pending.0 = Some(action.clone());
        } else if let Some(pos) = ground {
            feedback.mark(pointer, Intent::Walk);
            target.set(Some(pos));
            pending.0 = None;
        }
        return;
    }
    let mut choices = Vec::new();
    let mut title = "Choose an action";
    if let Some((_, pos, action, _)) = hit
        && let Some(object) = content
            .world
            .objects
            .iter()
            .find(|o| o.id == action.object_id)
    {
        title = &object.name;
        for def in content.game.menu_actions(object, &action.interaction_id) {
            let mut selected = action.clone();
            selected.interaction_id.clone_from(&def.id);
            let mut title = def.prompt.clone();
            if let Some(work) = session.busy(&content, &object.id, &def.id) {
                title.push_str(&format!("  [{}]", work.availability()));
            } else if let Some((id, level)) = &def.requirement
                && let Some(skill) = content.game.skills.iter().find(|s| s.id == *id)
            {
                title.push_str(&format!(
                    "  [{} {}]",
                    skill.short.as_ref().unwrap_or(&skill.name),
                    level
                ));
            }
            choices.push((title.clone(), Choice::Use(pos, selected.clone())));
            let count = def.repeat_count(&session.state.inventory);
            if count > 1 {
                selected.repeat = true;
                choices.push((format!("{title} x{count}"), Choice::Use(pos, selected)));
            }
        }
        if let Some(text) = &object.examine {
            choices.push(("Examine".into(), Choice::Examine(text.clone())));
        }
    }
    if let Some((_, id, name)) = other {
        if hit.is_none() {
            title = name;
        }
        if !session.state.private_chat_off {
            choices.push((format!("Message {name}"), Choice::Message(id, name.into())));
            if chat.members.first().is_none_or(|m| m.0 == session.actor)
                && chat.members.len() < crate::protocol::GROUP_LIMIT
                && !chat.members.iter().any(|m| m.0 == id)
            {
                choices.push((
                    "Invite to group".into(),
                    Choice::Group(GroupAction::Invite { player_id: id }),
                ));
            }
        }
        choices.push((format!("Wai to {name}"), Choice::Greet(id)));
        let short_name: String = name.chars().take(11).collect();
        let suffix = if short_name.len() < name.len() {
            "..."
        } else {
            ""
        };
        choices.push((
            format!("Compare skills - {short_name}{suffix}"),
            Choice::Compare(id),
        ));
        if network
            .following
            .as_ref()
            .is_some_and(|(leader, _)| *leader == id)
        {
            choices.push(("Stop following".into(), Choice::Follow(None)));
        } else {
            choices.push((format!("Follow {name}"), Choice::Follow(Some(id))));
        }
        choices.push((format!("Ignore {name}"), Choice::Ignore(id)));
    }
    if let Some(pos) = ground {
        choices.push(("Walk here".into(), Choice::Walk(pos)));
        if network.can_mark()
            && here.translation.xz().distance(pos.xz()) <= crate::protocol::CHAT_RANGE
            && crate::navigation::walkable(&content.world, pos.xz().to_array())
        {
            choices.push(("Mark for nearby players".into(), Choice::Rally(pos.xz())));
        }
    }
    choices.push(("Cancel".into(), Choice::Cancel));
    menu.origin = pointer;
    menu.open(
        &mut commands,
        window.size() / scale.0,
        pointer / scale.0,
        title,
        choices,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_respects_rotation_and_rejects_misses_and_objects_behind_camera() {
        let size = Vec3::new(4., 2., 1.);
        let ray = Ray3d::new(Vec3::new(1.5, 1., 5.), Dir3::NEG_Z);
        assert_eq!(
            hit_distance(&ray, &GlobalTransform::IDENTITY, size),
            Some(4.5)
        );
        let rotated = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(
            std::f32::consts::FRAC_PI_2,
        )));
        assert_eq!(hit_distance(&ray, &rotated, size), None);
        let away = Ray3d::new(ray.origin, Dir3::Z);
        assert_eq!(hit_distance(&away, &GlobalTransform::IDENTITY, size), None);
    }
}
