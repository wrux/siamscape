use crate::protocol::PlayerGameState;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;

use crate::{
    content::ContentDatabase,
    network::NetworkClient,
    world::{WorldInteractable, spawn_prefab_visual},
};

use crate::navigation::Route;
const INTERACT_RANGE: f32 = 4.5;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbitCamera>()
            .init_resource::<MoveTarget>()
            .init_resource::<Route>()
            .init_resource::<crate::pointer::Menu>()
            .init_resource::<PendingInteraction>()
            .init_resource::<InteractionCommand>()
            .init_resource::<GameSession>()
            .add_systems(Startup, setup_player.after(crate::world::setup_world))
            .add_systems(
                Update,
                (
                    handle_camera,
                    move_residents.run_if(gameplay_active),
                    checkpoint_action,
                    crate::pointer::point,
                    refresh_visit,
                    advance_solo.run_if(gameplay_active),
                    move_player.run_if(gameplay_active),
                    interact.run_if(gameplay_active),
                    work_feedback,
                    crate::pointer::refresh_actions,
                )
                    .chain(),
            );
    }
}

// Override only the local click target. The server still checks the action,
// station, skill requirements and quest order against its own definitions.
fn checkpoint_action(
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    mut targets: Query<(Entity, &mut WorldInteractable)>,
    mut previous: Local<Option<(Entity, String)>>,
) {
    let next = session
        .checkpoint(&db)
        .and_then(|(q, index, id)| Some((id, q.steps[index].action.as_deref()?)));
    if let Some((entity, original)) = previous.as_ref()
        && let Ok((_, mut target)) = targets.get_mut(*entity)
    {
        if next == Some((target.object_id.as_str(), target.interaction_id.as_str())) {
            return;
        }
        target.interaction_id.clone_from(original);
    }
    *previous = None;
    if let Some((id, action)) = next
        && let Some((entity, mut target)) = targets.iter_mut().find(|(_, t)| t.object_id == id)
    {
        *previous = Some((
            entity,
            std::mem::replace(&mut target.interaction_id, action.to_owned()),
        ));
    }
}

fn gameplay_active(client: Res<NetworkClient>) -> bool {
    !client.paused() && !client.trading()
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct FollowCamera;

#[derive(Resource)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.34,
            pitch: 0.46,
            distance: 18.0,
        }
    }
}

pub use crate::navigation::MoveTarget;

#[derive(Resource, Default)]
pub struct PendingInteraction(pub Option<WorldInteractable>);

#[derive(Resource, Default)]
pub struct InteractionCommand(pub Option<WorldInteractable>);

#[derive(Resource, Default)]
pub struct GameSession {
    pub state: PlayerGameState,
    pub nearby: Option<String>,
    pub actor: u64,
    pub work: Vec<crate::protocol::Work>,
    pub hits: Vec<crate::protocol::Hit>,
}

impl GameSession {
    pub fn checkpoint<'a>(
        &self,
        db: &'a ContentDatabase,
    ) -> Option<(&'a crate::content::QuestDefinition, usize, &'a str)> {
        let trial = self.state.trial.as_ref()?;
        let q = db.game.quests.iter().find(|q| q.id == trial.quest)?;
        let index = *self.state.quest_steps.get(&q.id)?;
        Some((q, index, q.steps.get(index)?.at.as_deref()?))
    }

    pub fn busy(
        &self,
        db: &ContentDatabase,
        object: &str,
        interaction: &str,
    ) -> Option<&crate::protocol::Work> {
        if self.work.is_empty() {
            return None;
        }
        let def = db.game.interactions.iter().find(|d| d.id == interaction)?;
        crate::actions::blocking_job(&db.game, &self.work, self.actor, object, def)
    }
}

impl crate::protocol::Work {
    pub fn availability(&self) -> String {
        if self.owner.is_some() {
            "In use".to_string()
        } else {
            "Unavailable".into()
        }
    }
}

pub fn setup_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    content: Res<ContentDatabase>,
) {
    let player = commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, 12.0),
            Player,
            Name::new("Player"),
        ))
        .id();
    if let Some(prefab) = content.prefabs.get("player") {
        spawn_prefab_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &asset_server,
            player,
            prefab,
        );
    } else {
        warn!("Missing 'player' prefab; spawning a simple placeholder avatar");
        let skin = materials.add(StandardMaterial::from(Color::srgb(0.62, 0.39, 0.26)));
        let wrap = materials.add(StandardMaterial::from(Color::srgb(0.14, 0.23, 0.48)));
        let body = commands
            .spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.42, 0.8))),
                MeshMaterial3d(wrap),
                Transform::from_xyz(0.0, 0.88, 0.0),
            ))
            .id();
        let head = commands
            .spawn((
                Mesh3d(meshes.add(Sphere::new(0.29).mesh().ico(2).unwrap())),
                MeshMaterial3d(skin),
                Transform::from_xyz(0.0, 1.82, 0.0),
            ))
            .id();
        commands.entity(player).add_children(&[body, head]);
    }

    commands.spawn((
        Camera3d::default(),
        Transform::default(),
        FollowCamera,
        // Cull beyond the opaque end of the fog, including a small margin.
        Projection::Perspective(PerspectiveProjection {
            far: 90.,
            ..default()
        }),
        DistanceFog {
            color: Color::srgb(0.71, 0.81, 0.84),
            falloff: FogFalloff::Linear {
                start: 24.,
                end: 83.,
            },
            ..default()
        },
    ));
}

fn axis(positive: bool, negative: bool) -> f32 {
    f32::from(positive as u8) - f32::from(negative as u8)
}

pub fn handle_camera(
    atlas: Single<&Node, With<crate::ui::wayfinding::Atlas>>,
    wheel: Res<crate::ui::wheel::Wheel>,
    mut motion: MessageReader<MouseMotion>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut orbit: ResMut<OrbitCamera>,
) {
    if atlas.display != Display::None {
        motion.clear();
        return;
    }
    let horizontal = axis(
        keys.pressed(KeyCode::ArrowRight),
        keys.pressed(KeyCode::ArrowLeft),
    );
    let vertical = axis(
        keys.pressed(KeyCode::ArrowUp),
        keys.pressed(KeyCode::ArrowDown),
    );
    orbit.yaw += horizontal * 1.6 * time.delta_secs();
    orbit.pitch = (orbit.pitch + vertical * 0.9 * time.delta_secs()).clamp(0.18, 1.2);

    for event in motion.read() {
        if buttons.pressed(MouseButton::Middle) {
            orbit.yaw -= event.delta.x * 0.006;
            orbit.pitch = (orbit.pitch - event.delta.y * 0.005).clamp(0.18, 1.2);
        }
    }
    orbit.distance = (orbit.distance - wheel.zoom * 0.8).clamp(7.0, 26.0);
}

fn move_residents(
    talk: Res<crate::ui::dialogue::Conversation>,
    time: Res<Time>,
    network: Res<NetworkClient>,
    mut residents: Query<(
        &WorldInteractable,
        &mut crate::navigation::Patrol,
        &mut Transform,
    )>,
) {
    for (npc, mut patrol, mut transform) in &mut residents {
        let pos = if network.connected {
            let Some(&point) = network.npcs.get(&npc.object_id) else {
                continue;
            };
            let latest = Vec2::from_array(point);
            let here = transform.translation.xz();
            if latest.distance(here) > 1.0 {
                latest
            } else {
                here.lerp(latest, 1. - (-18. * time.delta_secs()).exp())
            }
        } else {
            if talk.speaker() != Some(&npc.object_id) {
                patrol.advance(time.delta_secs());
            }
            patrol.position
        };
        transform.translation.x = pos.x;
        transform.translation.z = pos.y;
    }
}

fn refresh_visit(
    mut session: ResMut<GameSession>,
    mut network: ResMut<NetworkClient>,
    content: Res<ContentDatabase>,
    player: Query<&Transform, With<Player>>,
    mut pending: ResMut<PendingInteraction>,
    mut destination: ResMut<MoveTarget>,
    residents: Query<(&WorldInteractable, &Transform), With<crate::navigation::Patrol>>,
) {
    // A station plus a pending action only occurs for "Use any free spot".
    // Recheck before movement and before interact() can submit the command.
    if let (Some(stop), Some(request)) = (destination.station, pending.0.as_mut()) {
        let Some(next) =
            stop.free_spot(&content.world, &content.game, &session.work, session.actor)
        else {
            pending.0 = None;
            destination.set(None);
            network.stop_walking();
            session.state.journal.push("No free spots nearby.".into());
            return;
        };
        if next.chosen != stop.chosen {
            let obj = &content.world.objects[next.chosen];
            request.object_id.clone_from(&obj.id);
            request.name.clone_from(&obj.name);
            request.radius = obj.collision_radius;
            destination.set(Some(Vec3::from_array(obj.position)));
            destination.station = Some(next);
        }
        return;
    }
    let position = |id: &str| {
        network
            .npcs
            .get(id)
            .copied()
            .map(Vec2::from_array)
            .or_else(|| {
                residents
                    .iter()
                    .find(|(npc, _)| npc.object_id == id)
                    .map(|(_, transform)| transform.translation.xz())
            })
    };
    if let Some(requested) = &pending.0 {
        if let Some(goal) = position(&requested.object_id)
            && destination
                .point()
                .is_none_or(|p| p.xz().distance(goal) > 0.65)
        {
            destination.set(Some(Vec3::new(goal.x, content.world.height(goal), goal.y)));
        }
    } else if let Ok(here) = player.single() {
        destination.refresh_station(
            &content.world,
            &content.game,
            &session.work,
            session.actor,
            here.translation.xz(),
        );
        destination.refresh(&content.world, here.translation.xz(), position);
    }
}

pub fn move_player(
    mut chat: ResMut<crate::chat::Chat>,
    mut network: ResMut<NetworkClient>,
    session: Res<GameSession>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    orbit: Res<OrbitCamera>,
    mut target: ResMut<MoveTarget>,
    mut pending: ResMut<PendingInteraction>,
    mut player: Query<&mut Transform, With<Player>>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
    content: Res<ContentDatabase>,
    mut route: ResMut<Route>,
) {
    let (Ok(mut transform), Ok(mut camera_transform)) = (player.single_mut(), camera.single_mut())
    else {
        return;
    };

    let forward = Vec3::new(-orbit.yaw.sin(), 0.0, -orbit.yaw.cos());
    let right = Vec3::new(-forward.z, 0.0, forward.x);
    let mut manual_direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        manual_direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        manual_direction -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        manual_direction += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        manual_direction -= right;
    }

    if manual_direction != Vec3::ZERO {
        target.set(None);
        pending.0 = None;
    }
    // A follow is simulated on the server. Drive both the camera and avatar
    // from the same sample, yielding immediately to local movement controls.
    let mut here = transform.translation.xz();
    if let Some(motion) = &mut network.follow_motion {
        let sample = motion.advance(time.delta_secs());
        if manual_direction == Vec3::ZERO && target.point().is_none() {
            here = sample.xz();
        }
    }
    let next = route.advance(
        &content.world,
        here,
        manual_direction.xz().normalize_or_zero(),
        target.point().map(|p| p.xz()),
        network.run.movement_time(time.delta_secs()),
    );
    if !network.connected {
        network.run.update(
            time.delta_secs(),
            next != transform.translation.xz(),
            &session.state,
        );
    }
    transform.translation.y = content.world.height(next);
    transform.translation.x = next.x;
    transform.translation.z = next.y;
    // Prediction can arrive before the server. Keep the destination until
    // an authoritative sample is close enough, or abandon an unreachable pile.
    if let Some((id, mut wait)) = target.pickup {
        if route.finished() {
            wait += time.delta_secs();
        }
        if let Some(item) = network.pile(id) {
            let goal = Vec2::from_array(item.position);
            if network.position.is_some_and(|p| {
                p.xz().distance(goal) < crate::protocol::PICKUP_REACH - 0.25
                    && crate::navigation::clear(&content.world, p.xz(), goal)
            }) {
                network.ground_action(crate::protocol::GroundAction::Take { id });
                target.set(None);
            } else if wait >= 2. {
                chat.game_notice("You can't reach that item from here.".into());
                target.set(None);
            } else {
                target.pickup = Some((id, wait));
            }
        } else {
            chat.game_notice("That item is no longer here.".into());
            target.set(None);
        }
    } else if route.finished() && !(target.station.is_some() && pending.0.is_some()) {
        // Flexible actions keep checking for contention while waiting for
        // the server position to catch up to the predicted arrival.
        target.set(None);
    }

    let focus = transform.translation + Vec3::Y * 1.0;
    let horizontal = orbit.distance * orbit.pitch.cos();
    let offset = Vec3::new(
        orbit.yaw.sin() * horizontal,
        orbit.distance * orbit.pitch.sin(),
        orbit.yaw.cos() * horizontal,
    );
    camera_transform.translation = focus + offset;
    // Raise the eye just enough to keep the player in view across a slope.
    let mut lift = 0.0_f32;
    for step in 1..=16 {
        let t = step as f32 / 16.0;
        let sight = focus + offset * t;
        lift = lift.max((content.world.height(sight.xz()) + 0.4 - sight.y) / t);
    }
    camera_transform.translation.y += lift;
    camera_transform.look_at(focus, Vec3::Y);
}

fn advance_solo(
    time: Res<Time>,
    network: Res<NetworkClient>,
    content: Res<ContentDatabase>,
    mut session: ResMut<GameSession>,
    keys: Res<ButtonInput<KeyCode>>,
    destination: Res<MoveTarget>,
) {
    if network.connected {
        return;
    }
    let GameSession {
        state, work, hits, ..
    } = &mut *session;
    state.advance_trial((time.delta_secs() * 1000.).round() as u32);
    if destination.point().is_some()
        || keys.any_pressed([KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD])
    {
        crate::actions::cancel(work, 0);
    }
    for job in work.iter_mut() {
        if let Some(bout) = &mut job.bout {
            bout.sync_gear(state, &content.game);
        }
    }
    crate::actions::advance_with_hits(
        work,
        hits,
        time.delta_secs(),
        &content.game,
        |_, _, def, outcome| crate::actions::finish(state, &content.game, def, outcome),
    );
}

pub fn work_feedback(mut session: ResMut<GameSession>, content: Res<ContentDatabase>) {
    if let Some(work) = session
        .work
        .iter()
        .find(|w| w.owner == Some(session.actor) || w.gathering_for(session.actor))
        && let Some(def) = content
            .game
            .interactions
            .iter()
            .find(|d| d.id == work.interaction_id)
    {
        if work.bout.is_some() {
            session.nearby = Some("Walk away to end the bout".into());
            return;
        }
        if work.gathering.is_some() {
            // The batch panel owns progress and cancellation during all phases.
            session.nearby = None;
            return;
        }
        session.nearby = Some(format!(
            "{}   {:.1}s",
            def.working.as_deref().unwrap_or(&def.prompt),
            work.remaining
        ));
    }
}

pub fn interact(
    guide: Res<crate::ui::guide::Guide>,
    mut market: ResMut<crate::ui::market::Market>,
    mut talk: ResMut<crate::ui::dialogue::Conversation>,
    keys: Res<ButtonInput<KeyCode>>,
    player: Query<&Transform, With<Player>>,
    targets: Query<(&Transform, &WorldInteractable)>,
    mut residents: Query<(&WorldInteractable, &mut crate::navigation::Patrol)>,
    content: Res<ContentDatabase>,
    network: Res<NetworkClient>,
    mut pending: ResMut<PendingInteraction>,
    mut command: ResMut<InteractionCommand>,
    mut move_target: ResMut<MoveTarget>,
    mut session: ResMut<GameSession>,
) {
    let Ok(player) = player.single() else { return };
    // Leave a small margin for residents walking during network transit.
    let distance = |transform: &Transform, target: &WorldInteractable| {
        let current = network.npcs.get(&target.object_id);
        let position = current
            .copied()
            .map(Vec2::from_array)
            .unwrap_or(transform.translation.xz());
        let range = content
            .game
            .interactions
            .iter()
            .find(|def| def.id == target.interaction_id)
            .map_or(INTERACT_RANGE, |def| {
                let margin = if current.is_some() {
                    0.4
                } else if def.bout.is_some() {
                    0.2
                } else if def.duration_ms > 0 {
                    0.1
                } else {
                    0.
                };
                def.range(target.radius) - margin
            });
        let d = position.distance(network.position.unwrap_or(player.translation).xz());
        (d <= range).then_some(d)
    };
    // Only offer E for the closest station. If it is occupied, do not
    // display its status over other actions or silently use a different one.
    let nearest = targets
        .iter()
        .filter_map(|(transform, target)| distance(transform, target).map(|d| (d, target)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(_, target)| {
            session
                .busy(&content, &target.object_id, &target.interaction_id)
                .is_none()
        });
    session.nearby = nearest.and_then(|(_, target)| {
        content
            .game
            .interactions
            .iter()
            .find(|action| action.id == target.interaction_id)
            .map(|action| {
                if let Some(gate) = &action.requires_active {
                    format!(
                        "[E]  {}   {}",
                        action.prompt,
                        gate.window_label(&session.work)
                    )
                } else {
                    format!("[E]  {}", action.prompt)
                }
            })
    });

    let clicked_target = pending.0.as_ref().and_then(|requested| {
        targets
            .iter()
            .find(|(transform, target)| {
                target.object_id == requested.object_id && distance(transform, requested).is_some()
            })
            .map(|_| requested.clone())
    });
    let target = if let Some(target) = clicked_target {
        Some(target)
    } else if !guide.open() && !market.open() && !talk.open() && keys.just_pressed(KeyCode::KeyE) {
        nearest.map(|(_, target)| target.clone())
    } else {
        None
    };
    let Some(target) = target else { return };
    // A keyboard interaction also supersedes a live visit or queued click.
    pending.0 = None;
    move_target.set(None);
    if let Some(dialogue) = content
        .game
        .interactions
        .iter()
        .find(|d| d.id == target.interaction_id)
        .and_then(|d| d.dialogue.as_ref())
    {
        talk.start(target.clone(), dialogue.clone(), &session.state.quests);
    }
    if network.connected {
        command.0 = Some(target);
        return;
    }
    if !content.world.objects.iter().any(|o| {
        o.id == target.object_id
            && content
                .game
                .permits(o, &target.interaction_id, &session.state.quests)
    }) {
        return;
    }
    let Some((index, definition)) = content
        .game
        .interactions
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.id == target.interaction_id)
    else {
        session
            .state
            .journal
            .push(format!("{} is not available yet.", target.name));
        return;
    };
    if !definition.shop.is_empty() {
        crate::actions::cancel(&mut session.work, 0);
        market.open_shop(target.object_id, index, false);
        return;
    }
    if definition.storage {
        crate::actions::cancel(&mut session.work, 0);
        market.open_chest(target.object_id, false);
        return;
    }
    if let Some((_, mut path)) = residents
        .iter_mut()
        .find(|(npc, _)| npc.object_id == target.object_id)
    {
        path.hold(2. + definition.duration_ms as f32 / 1000.);
    }
    let GameSession { work, state, .. } = &mut *session;
    match crate::actions::begin_action(
        &content.game,
        work,
        0,
        &target.object_id,
        definition,
        state,
        target.batch,
    ) {
        crate::actions::Start::Immediate => {
            crate::actions::apply_interaction(&mut session.state, &content.game, definition);
        }
        crate::actions::Start::Unavailable(reason) => session.state.journal.push(reason),
        crate::actions::Start::OpeningSpecial => state.opening_special = false,
        crate::actions::Start::Waiting => {}
        crate::actions::Start::TookOver(series) => debug_assert_ne!(series.player, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_timed_station_can_be_approached_from_the_market() {
        let world: crate::content::WorldDefinition =
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap();
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
        let mut missed = vec![];
        for object in &world.objects {
            let range = object
                .interaction
                .iter()
                .chain(&object.alternatives)
                .filter_map(|id| game.interactions.iter().find(|i| i.id == *id))
                .filter(|d| d.duration_ms > 0 || d.bout.is_some())
                .map(|d| {
                    d.range(object.collision_radius) - if d.bout.is_some() { 0.2 } else { 0.1 }
                })
                .reduce(f32::min);
            let Some(range) = range else { continue };
            let goal = Vec3::from_array(object.position).xz();
            let mut route = Route::default();
            let start = Vec2::new(0., 12.);
            route.plan(&world, start, goal);
            // Allow for detours and distant cities, plus a second for rounding.
            let seconds = route.remaining_distance(start) / crate::navigation::SPEED + 1.;
            let end = route.advance(&world, start, Vec2::ZERO, Some(goal), seconds);
            assert!(route.finished(), "Incomplete route to {}", object.id);
            if goal.distance(end) > range {
                missed.push((&object.id, goal.distance(end), range));
            }
        }
        assert!(missed.is_empty(), "Unreachable stations: {missed:?}");
    }

    fn interaction_app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::ui::guide::Guide>()
            .init_resource::<crate::ui::market::Market>()
            .init_resource::<crate::ui::dialogue::Conversation>()
            .init_resource::<ContentDatabase>()
            .init_resource::<NetworkClient>()
            .init_resource::<InteractionCommand>()
            .init_resource::<GameSession>()
            .add_systems(Update, (refresh_visit, interact).chain());
        app
    }

    #[test]
    fn flexible_harvest_retargets_on_the_way_and_sends_only_once() {
        let mut app = interaction_app();
        let db = ContentDatabase {
            world: ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap(),
            game: ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
            ..default()
        };
        let primary = db
            .world
            .objects
            .iter()
            .position(|o| o.id == "bend_bamboo")
            .unwrap();
        let stop = crate::navigation::Stop {
            primary,
            chosen: primary,
            action: db
                .game
                .interactions
                .iter()
                .position(|d| d.id == "cut_bamboo")
                .unwrap(),
        };
        let mut goal = MoveTarget::default();
        let first = Vec3::from_array(db.world.objects[primary].position);
        let other =
            Vec3::from_array(db.world.objects[db.world.alternatives_for(primary)[0]].position);
        let request = WorldInteractable {
            stock_resource: None,
            batch: crate::actions::Batch::Maximum,
            radius: 0.79,
            object_id: "bend_bamboo".into(),
            interaction_id: "cut_bamboo".into(),
            name: "Bamboo".into(),
            pick_size: Vec3::ONE,
            extra_pick_boxes: vec![],
        };
        let world = app.world_mut();
        world.spawn((Player, Transform::from_translation(first)));
        for (pos, id) in [(first, "bend_bamboo"), (other, "bend_culms")] {
            world.spawn((
                Transform::from_translation(pos),
                WorldInteractable {
                    object_id: id.into(),
                    ..request.clone()
                },
            ));
        }
        world.insert_resource(db);
        goal.set(Some(first));
        goal.station = Some(stop);
        world.insert_resource(goal);
        world.insert_resource(PendingInteraction(Some(request.clone())));
        let mut client = world.resource_mut::<NetworkClient>();
        client.connected = true;
        client.position = Some((first + other) * 0.5);
        app.update();
        let taken = |id: &str| crate::protocol::Work {
            object_id: id.into(),
            interaction_id: "cut_bamboo".into(),
            owner: Some(42),
            remaining: 1.,
            work_ms: None,
            gathering: None,
            bout: None,
        };
        app.world_mut()
            .resource_mut::<GameSession>()
            .work
            .push(taken("bend_bamboo"));
        app.world_mut().resource_mut::<NetworkClient>().position = Some(first);
        app.update();
        assert!(app.world().resource::<GameSession>().nearby.is_none());
        assert_eq!(app.world().resource::<MoveTarget>().point(), Some(other));
        assert!(app.world().resource::<InteractionCommand>().0.is_none());
        app.world_mut().resource_mut::<GameSession>().work.clear();
        app.world_mut().resource_mut::<NetworkClient>().position = Some(other);
        app.update();
        let sent = app
            .world_mut()
            .resource_mut::<InteractionCommand>()
            .0
            .take()
            .unwrap();
        assert_eq!(sent.object_id, "bend_culms");
        assert_eq!(sent.interaction_id, "cut_bamboo");
        assert_eq!(sent.batch, crate::actions::Batch::Maximum);
        app.update();
        assert!(app.world().resource::<InteractionCommand>().0.is_none());
        let world = app.world_mut();
        world.resource_mut::<PendingInteraction>().0 = Some(request.clone());
        world.resource_mut::<MoveTarget>().set(Some(first));
        world.resource_mut::<MoveTarget>().station = Some(stop);
        world.resource_mut::<GameSession>().work = vec![taken("bend_bamboo"), taken("bend_culms")];
        app.update();
        assert!(app.world().resource::<PendingInteraction>().0.is_none());
        assert!(app.world().resource::<MoveTarget>().point().is_none());
        assert!(app.world().resource::<InteractionCommand>().0.is_none());
        // An exact click still goes to the requested spot, even if busy.
        app.world_mut().resource_mut::<PendingInteraction>().0 = Some(request);
        app.world_mut().resource_mut::<NetworkClient>().position = Some(first);
        app.update();
        assert_eq!(
            app.world()
                .resource::<InteractionCommand>()
                .0
                .as_ref()
                .unwrap()
                .object_id,
            "bend_bamboo"
        );
    }

    #[test]
    fn selected_action_waits_for_server_position_and_fires_once() {
        let mut app = interaction_app();
        let destination = Vec3::X * 12.;
        let mut action = WorldInteractable {
            stock_resource: None,
            batch: default(),
            radius: 0.,
            object_id: "vendor".into(),
            interaction_id: "talk".into(),
            name: "Vendor".into(),
            pick_size: Vec3::ONE,
            extra_pick_boxes: vec![],
        };
        let world = app.world_mut();
        world.spawn((Player, Transform::from_translation(destination)));
        world.spawn((Transform::from_translation(destination), action.clone()));
        action.interaction_id = "ask".into();
        world.insert_resource(PendingInteraction(Some(action)));
        let mut goal = MoveTarget::default();
        goal.set(Some(destination));
        world.insert_resource(goal);
        let mut client = world.resource_mut::<NetworkClient>();
        client.connected = true;
        client.position = Some(Vec3::ZERO);
        app.update();
        assert!(app.world().resource::<InteractionCommand>().0.is_none());
        app.world_mut().resource_mut::<NetworkClient>().position = Some(destination);
        app.update();
        let sent = app
            .world_mut()
            .resource_mut::<InteractionCommand>()
            .0
            .take()
            .unwrap();
        assert_eq!(sent.interaction_id, "ask");
        assert!(app.world().resource::<MoveTarget>().point().is_none());
        app.update();
        assert!(app.world().resource::<InteractionCommand>().0.is_none());

        let world = app.world_mut();
        world.resource_mut::<MoveTarget>().set(Some(Vec3::Z * 10.));
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        assert!(app.world().resource::<MoveTarget>().point().is_none());
        assert_eq!(
            app.world()
                .resource::<InteractionCommand>()
                .0
                .as_ref()
                .unwrap()
                .interaction_id,
            "talk"
        );
    }
}
