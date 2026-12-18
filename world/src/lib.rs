// The Siamscape world simulation. The Laravel Rust backend starts it with `run`
// beside the account API. Shared game modules live in the client crate's src/.
#![allow(dead_code)]

use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    io::{BufRead, BufReader},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[path = "../../src/accounts.rs"]
mod accounts;
#[path = "../../src/actions.rs"]
mod actions;
#[cfg(test)]
#[path = "../../src/chat/history.rs"]
mod chat_history;
#[cfg(test)]
#[path = "../../src/chat/layout.rs"]
mod chat_layout;
#[path = "../../src/content.rs"]
mod content;
#[cfg(test)]
#[path = "../../src/crowd.rs"]
mod crowd;
#[path = "../../src/delivery.rs"]
mod delivery;
#[path = "../../src/exchange.rs"]
mod exchange;
#[path = "../../src/follow.rs"]
mod follow;
#[path = "../../src/ground.rs"]
mod ground;
#[path = "../../src/groups.rs"]
mod groups;
#[cfg(test)]
#[path = "../../src/guidance.rs"]
mod guidance;
#[path = "../../src/interest.rs"]
mod interest;
#[path = "../../src/inventory.rs"]
mod inventory;
#[cfg(test)]
#[path = "../../src/ui/journal/book.rs"]
mod journal_book;
#[path = "../../src/protocol.rs"]
mod protocol;
#[cfg(test)]
#[path = "../../src/scroll.rs"]
mod scroll;
#[path = "../../src/skill_book.rs"]
mod skill_book;
#[path = "../../src/social.rs"]
mod social;
#[cfg(test)]
#[path = "../../src/ui/spellbook/list.rs"]
mod spell_list;
#[path = "../../src/swaps.rs"]
mod swaps;
use social::{
    RecentSpeakers, accept_speech, broadcast_nearby, clean_text, forget_contacts, ignore_player,
    whisper, within_range,
};
#[cfg(test)]
#[path = "../../src/xp.rs"]
mod xp;
use content::{GameDefinitions, WorldDefinition};
use protocol::{ClientMessage, PlayerGameState, ServerMessage};

const TICK_RATE: Duration = Duration::from_millis(protocol::TICK_MS as u64);
#[cfg(test)]
#[path = "../../src/motion.rs"]
mod motion;
#[path = "../../src/navigation.rs"]
mod navigation;
#[path = "../../src/routes.rs"]
mod routes;
use bevy_math::{Vec2, Vec3, Vec3Swizzles};

#[derive(Default)]
struct SharedState {
    swaps: swaps::Book,
    ground: ground::Field,
    pending_saves: HashMap<String, (PlayerGameState, accounts::Checkpoint)>,
    patrols: HashMap<String, navigation::Patrol>,
    work: Vec<protocol::Work>,
    hits: Vec<protocol::Hit>,
    players: HashMap<u64, ServerPlayer>,
    /// Skill IDs the hiscores count.
    ranked: Arc<[String]>,
}

struct ServerPlayer {
    conversation: Option<(String, Instant)>,
    ground: ground::View,
    session: Option<String>,
    unsaved: bool,
    gesture: Option<protocol::Gesture>,
    run: protocol::Run,
    route: navigation::Route,
    planning: bool,
    following: Option<follow::Trail>,
    arrival: u64,
    follow_update: Option<ServerMessage>,
    last_follow: Option<Instant>,
    last_trade: Option<Instant>,
    last_compare: Option<Instant>,
    name: String,
    account_id: String,
    position: [f32; 3],
    destination: Option<[f32; 3]>,
    input: [f32; 2],
    state: PlayerGameState,
    outbox: delivery::Outbox,
    updates: Vec<ServerMessage>,
    last_rally: Option<Instant>,
    last_speech: Option<Instant>,
    online_friends: Vec<(u8, u64)>,
    last_social_edit: Option<Instant>,
    contacts: HashSet<u64>,
    group: groups::Group,
    recent: RecentSpeakers,
    speech: VecDeque<ServerMessage>,
    market: Option<ServerMessage>,
    watching_market: Option<Vec2>,
    counter_reply: Option<ServerMessage>,
}

/// The project root: the world crate lives one folder below it.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// Flags the host sets to stop the world, or to save everyone and hand over to
/// a rebuilt process.
#[derive(Clone, Default)]
pub struct Control {
    pub stopping: Arc<AtomicBool>,
    pub restart: Arc<AtomicBool>,
}

/// How the world loop ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Stopped,
    /// Every character was saved for a restart.
    Restart,
}

pub struct Settings {
    pub bind: String,
    /// The accounts database. Without one, characters save to local JSON.
    pub database: Option<PathBuf>,
}

impl Settings {
    pub fn from_env() -> Self {
        Self {
            bind: env::var("SIAMSCAPE_BIND").unwrap_or_else(|_| "127.0.0.1:7777".into()),
            database: env::var_os("SIAMSCAPE_ACCOUNTS_DB").map(PathBuf::from),
        }
    }
}

fn content_dir() -> PathBuf {
    env::var_os("SIAMSCAPE_CONTENT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(ROOT).join("assets/definitions"))
}

fn load_game() -> Result<GameDefinitions, Box<dyn std::error::Error>> {
    Ok(ron::from_str(&fs::read_to_string(content_dir().join("gameplay.ron"))?)?)
}

/// A trained skill as players see it, in the game's own order.
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    /// An image under assets/, such as `ui/ore.png`.
    pub icon: Option<String>,
}

pub fn skills() -> Result<Vec<SkillInfo>, String> {
    let game = load_game().map_err(|e| e.to_string())?;
    Ok(game
        .skills
        .into_iter()
        .map(|skill| SkillInfo { id: skill.id, name: skill.name, icon: skill.icon })
        .collect())
}

/// The level shown in game for an amount of XP.
pub fn level(xp: u64) -> u8 {
    actions::level_progress(xp).0
}

/// Recounts every saved character's hiscores, for after the level table or skill list changes.
pub fn rebuild_hiscores(database: PathBuf) -> Result<usize, String> {
    let game = load_game().map_err(|e| e.to_string())?;
    accounts::Store::open(Some(database), PathBuf::new())
        .and_then(|mut store| store.roll_up_saved(&ranked_skills(&game), true))
        .map_err(|e| e.to_string())
}

/// The skill ledger published as docs/skill-ledger.md.
pub fn skill_book() -> Result<String, String> {
    load_game().map(|game| skill_book::render(&game)).map_err(|e| e.to_string())
}

/// Runs the world until `control` stops it. Blocks the calling thread.
pub fn run(settings: Settings, control: Control) -> Result<Exit, String> {
    serve(settings, control).map_err(|error| error.to_string())
}

fn serve(settings: Settings, control: Control) -> Result<Exit, Box<dyn std::error::Error>> {
    let addr = settings.bind;
    let content_dir = content_dir();
    let game = load_game()?;
    let source = fs::read_to_string(content_dir.join("world.ron"))?;
    let mut world: WorldDefinition = ron::from_str(&source)?;
    let prefabs: Vec<content::PrefabDefinition> =
        ron::from_str(&fs::read_to_string(content_dir.join("prefabs.ron"))?)?;
    world.locate_residents(&prefabs);
    drop(prefabs);
    world.validate_stations()?;
    let world = Arc::new(world);
    let planner = routes::Planner::new(world.clone())?;
    let game = Arc::new(game);
    let save_path = env::var_os("SIAMSCAPE_SAVE_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(ROOT).join("data/players.json"));
    let db = settings.database;
    println!(
        "Character store: {}",
        if db.is_some() {
            "accounts database and world tickets"
        } else {
            "local development JSON"
        }
    );
    let mut store = accounts::Store::open(db, save_path)?;
    // Characters saved before the rollup existed join the hiscores here.
    match store.roll_up_saved(&ranked_skills(&game), false) {
        Ok(0) => {}
        Ok(count) => println!("Added {count} saved character(s) to the hiscores"),
        Err(err) => eprintln!("Hiscores rollup failed: {err}"),
    }
    let store = Arc::new(Mutex::new(store));

    let Control { stopping, restart } = control;
    let listener = TcpListener::bind(&addr)?;
    listener.set_nonblocking(true)?;
    println!("Siamscape world server listening on {addr}");
    println!(
        "Loaded {} world objects from {}",
        world.objects.len(),
        content_dir.display()
    );
    println!(
        "Loaded {} skills, {} items, {} quests, and {} interactions",
        game.skills.len(),
        game.items.len(),
        game.quests.len(),
        game.interactions.len()
    );

    let locations: HashMap<_, _> = world
        .objects
        .iter()
        .map(|o| (o.id.as_str(), Vec3::from_array(o.position).xz()))
        .collect();
    let mut initial = SharedState {
        ranked: ranked_skills(&game),
        ..Default::default()
    };
    for object in &world.objects {
        if let Some(patrol) = navigation::Patrol::new(&world, object)? {
            initial.patrols.insert(object.id.clone(), patrol);
        }
    }
    let state = Arc::new(Mutex::new(initial));
    let checkpoints = Arc::clone(&state);
    let checkpoint_store = Arc::clone(&store);
    thread::Builder::new()
        .name("position-checkpoints".into())
        .spawn(move || checkpoint_loop(checkpoints, checkpoint_store))?;
    let ids = Arc::new(AtomicU64::new(1));
    let mut tick = 0_u64;
    let mut tick_saves = HashSet::new();
    let mut next_tick = Instant::now();

    while !stopping.load(Ordering::Relaxed) {
        if restart.swap(false, Ordering::Relaxed) {
            let mut shared = state.lock().unwrap();
            let mut storage = store.lock().unwrap();
            // Keep live sessions and their in-memory progress on any save error.
            if !shared.pending_saves.is_empty() {
                eprintln!("Restart cancelled: disconnected characters still have pending saves.");
            } else {
                let mut count = 0;
                let mut failed = false;
                for player in shared
                    .players
                    .values_mut()
                    .filter(|p| !p.account_id.is_empty())
                {
                    player.persist(&mut storage);
                    failed |= player.unsaved;
                    count += 1;
                }
                if !failed {
                    for player in shared.players.values() {
                        rank(&mut storage, &shared.ranked, &player.account_id, &player.state);
                    }
                }
                if failed {
                    eprintln!("Restart cancelled: character save failed. World still running.");
                } else {
                    drop(listener);
                    shared.players.clear();
                    println!("Restart ready. Saved {count} character(s).");
                    return Ok(Exit::Restart);
                }
            }
        }
        match listener.accept() {
            Ok((stream, address)) => {
                // macOS can inherit O_NONBLOCK from the listener. Each reader thread blocks.
                stream.set_nonblocking(false)?;
                stream.set_nodelay(true)?;
                stream.set_write_timeout(Some(Duration::from_millis(100)))?;
                let player_id = ids.fetch_add(1, Ordering::Relaxed);
                let writer = stream;
                writer.set_read_timeout(Some(Duration::from_secs(12)))?;
                let reader = BufReader::new(writer.try_clone()?);
                let outbox = delivery::Outbox::spawn(player_id, writer)?;
                state.lock().unwrap().players.insert(
                    player_id,
                    ServerPlayer {
                        conversation: None,
                        ground: Default::default(),
                        session: None,
                        unsaved: false,
                        gesture: None,
                        run: Default::default(),
                        route: Default::default(),
                        planning: false,
                        following: None,
                        arrival: 0,
                        follow_update: None,
                        last_follow: None,
                        last_trade: None,
                        last_compare: None,
                        name: format!("Wayfarer{player_id}"),
                        account_id: String::new(),
                        position: [0.0, 0.0, 12.0],
                        destination: None,
                        input: [0.0, 0.0],
                        state: PlayerGameState::default(),
                        outbox,
                        updates: Vec::new(),
                        last_rally: None,
                        last_speech: None,
                        online_friends: Vec::new(),
                        last_social_edit: None,
                        contacts: HashSet::new(),
                        group: Default::default(),
                        recent: RecentSpeakers::default(),
                        speech: VecDeque::new(),
                        market: None,
                        watching_market: None,
                        counter_reply: None,
                    },
                );
                let state_for_client = Arc::clone(&state);
                let world_for_client = Arc::clone(&world);
                let game_for_client = Arc::clone(&game);
                let client_store = Arc::clone(&store);
                thread::Builder::new()
                    .name(format!("player-{player_id}"))
                    .spawn(move || {
                        read_client(
                            player_id,
                            reader,
                            state_for_client,
                            world_for_client,
                            game_for_client,
                            client_store,
                        )
                    })?;
                println!("Player {player_id} connected from {address}");
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => eprintln!("Accept failed: {error}"),
        }

        if Instant::now() >= next_tick {
            tick = tick.wrapping_add(1);
            let mut shared = state.lock().unwrap();
            next_tick = next_deadline(next_tick, Instant::now());
            step_world(&mut shared, &world, &planner);
            swaps::expire(&mut shared);
            ground::publish(&mut shared, Instant::now());
            let SharedState {
                players,
                work,
                hits,
                ..
            } = &mut *shared;
            groups::expire(players);
            for (&id, player) in players.iter_mut() {
                if player.state.advance_trial(TICK_RATE.as_millis() as u32) {
                    tick_saves.insert(id);
                    player.queue_state(id);
                }
            }
            // Equipment can change through inventory actions as well as the style UI.
            // Replicate the same selection used for this tick's XP.
            for job in work.iter_mut() {
                if let (Some(bout), Some(player)) =
                    (&mut job.bout, job.owner.and_then(|id| players.get(&id)))
                {
                    bout.sync_gear(&player.state, &game);
                }
            }
            actions::advance_with_hits(
                work,
                hits,
                TICK_RATE.as_secs_f32(),
                &game,
                |id, _, definition, outcome| {
                    let Some(player) = players.get_mut(&id) else {
                        return false;
                    };
                    let success = actions::finish(&mut player.state, &game, definition, outcome);
                    tick_saves.insert(id);
                    player.queue_state(id);
                    success
                },
            );
            // Retain every private update in order, but commit each final state once.
            if !tick_saves.is_empty() {
                let changes: Vec<_> = tick_saves
                    .iter()
                    .map(|id| {
                        let p = &players[id];
                        (p.account_id.as_str(), &p.state, p.checkpoint())
                    })
                    .collect();
                let result = store.lock().unwrap().save_progress(&changes);
                if let Err(err) = &result {
                    eprintln!(
                        "Could not commit {} tick saves, retrying individually at checkpoint: {err}",
                        tick_saves.len()
                    );
                }
                // The world lock prevents disconnects or swaps between the
                // final state read and updating the checkpoint retry flags.
                for id in tick_saves.drain() {
                    players.get_mut(&id).unwrap().unsaved = result.is_err();
                }
            }
            let packets = interest::packets(&shared, tick, &locations)?;
            let mut disconnected = Vec::new();
            for (id, player) in &mut shared.players {
                if player.account_id.is_empty() {
                    continue;
                }
                if player.watching_market.is_some_and(|counter| {
                    counter.distance(Vec3::from_array(player.position).xz()) > 4.5
                }) {
                    player.watching_market = None;
                }
                let mut private = std::mem::take(&mut player.updates);
                private.extend(player.speech.drain(..));
                private.extend(player.market.take());
                private.extend(player.counter_reply.take());
                private.extend(player.follow_update.take());
                let packet = &packets[&interest::cell(player.position)];
                if !player.outbox.publish(packet, private) {
                    disconnected.push(*id);
                }
            }
            for id in disconnected {
                disconnect(&mut shared, &store, id);
            }
        } else {
            thread::sleep(Duration::from_millis(2));
        }
    }
    drop(listener);
    // Serialize with the last tick, client updates and any in-flight checkpoint.
    // Draining players also retires their writers. Late readers can no longer
    // change a character or overwrite its final position on disconnect.
    let mut shared = state.lock().unwrap();
    let mut storage = store.lock().unwrap();
    for (_, player) in std::mem::take(&mut shared.players) {
        if !player.account_id.is_empty() {
            rank(&mut storage, &shared.ranked, &player.account_id, &player.state);
            let checkpoint = player.checkpoint();
            shared
                .pending_saves
                .insert(player.account_id, (player.state, checkpoint));
        }
    }
    flush_shutdown(&mut shared.pending_saves, &mut storage)?;
    Ok(Exit::Stopped)
}

fn flush_shutdown(
    pending: &mut HashMap<String, (PlayerGameState, accounts::Checkpoint)>,
    storage: &mut accounts::Store,
) -> Result<(), String> {
    let count = pending.len();
    for attempt in 1..=3 {
        pending.retain(|id, (state, checkpoint)| {
            if let Err(err) = storage.save(id, state, *checkpoint) {
                eprintln!("Shutdown save {attempt} failed for character {id}: {err}");
                true
            } else {
                false
            }
        });
        if pending.is_empty() {
            println!("World stopped. Saved {count} character(s).");
            return Ok(());
        }
        if attempt < 3 {
            thread::sleep(Duration::from_millis(250));
        }
    }
    Err(format!(
        "World stopped with {} unsaved character(s)",
        pending.len()
    ))
}

fn read_client(
    player_id: u64,
    mut reader: BufReader<TcpStream>,
    state: Arc<Mutex<SharedState>>,
    world: Arc<WorldDefinition>,
    game: Arc<GameDefinitions>,
    store: Arc<Mutex<accounts::Store>>,
) {
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let message = match serde_json::from_str::<ClientMessage>(&line) {
                    Ok(message) => message,
                    Err(error) => {
                        eprintln!("Invalid packet from player {player_id}: {error}");
                        continue;
                    }
                };
                let mut shared = state.lock().unwrap();
                let SharedState {
                    ground,
                    work,
                    players,
                    patrols,
                    pending_saves,
                    ..
                } = &mut *shared;
                if let ClientMessage::Join {
                    name,
                    account_id,
                    start,
                    ticket,
                } = message
                {
                    if players
                        .get(&player_id)
                        .is_none_or(|p| !p.account_id.is_empty())
                    {
                        continue;
                    }
                    let mut name = clean_text(&name, 24);
                    if name.is_empty() {
                        name = format!("Wayfarer{player_id}");
                    }
                    let mut id = sanitize_account_id(&account_id);
                    if id.is_empty() {
                        id = sanitize_account_id(&name.to_lowercase());
                    }
                    if id.is_empty() {
                        id = format!("guest{player_id}");
                    }
                    let character = store.lock().unwrap().join(ticket, name, id);
                    let result = match character {
                        Ok(Some(c)) if pending_saves.contains_key(&c.id) => {
                            Err("Your last save is still pending. Please try again shortly.")
                        }
                        Ok(Some(c)) if players.values().any(|p| p.account_id == c.id) => {
                            Err("That character is already online. Use a different character name.")
                        }
                        Ok(Some(c)) => Ok(c),
                        Ok(None) => Err(
                            "World ticket missing, expired or already used. Reload to reconnect.",
                        ),
                        Err(err) => {
                            eprintln!("Cannot load character: {err}");
                            Err("Cannot load this character right now.")
                        }
                    };
                    let player = players.get_mut(&player_id).unwrap();
                    let character = match result {
                        Ok(c) => c,
                        Err(reason) => {
                            player.outbox.handshake(ServerMessage::JoinRejected {
                                reason: reason.into(),
                            });
                            break;
                        }
                    };
                    let Some([x, z]) = spawn_point(&world, start.as_deref(), character.position)
                    else {
                        player.outbox.handshake(ServerMessage::JoinRejected {
                            reason: "This world has no safe starting point.".into(),
                        });
                        break;
                    };
                    player.position = [x, world.height(Vec2::new(x, z)), z];
                    player.session = character.session;
                    player.account_id = character.id;
                    player.ground.sharing = swaps::can_trade(&store.lock().unwrap(), player);
                    player.name = character.name;
                    player.run = character.run;
                    player.state = character.state;
                    if player.state.cancel_trial("You signed out.") {
                        player.persist(&mut store.lock().unwrap());
                    }
                    player.state.sync_pack(&game);
                    if reader.get_ref().set_read_timeout(None).is_err()
                        || !player.outbox.handshake(ServerMessage::Welcome {
                            player_id,
                            state: player.client_state(),
                        })
                    {
                        break;
                    }
                    match exchange::uncollected(&store.lock().unwrap(), &player.account_id) {
                        Ok(offers) if !offers.is_empty() => {
                            player.updates.push(ServerMessage::Sales {
                                offers,
                                reminder: true,
                            })
                        }
                        Err(err) => eprintln!("Cannot check exchange proceeds: {err}"),
                        _ => {}
                    }
                    println!("Player {player_id} joined as {}", player.name);
                    social::refresh_presence(players);
                    continue;
                }
                if let ClientMessage::Emote { kind, toward, yaw } = message {
                    let Some(actor) = players.get(&player_id) else {
                        break;
                    };
                    if actor.account_id.is_empty()
                        || actor.gesture.is_some()
                        || actor.state.locked_emote(&game, kind).is_some()
                        || !yaw.is_finite()
                        || actor.destination.is_some()
                        || actor.input != [0.; 2]
                        || actor.following.is_some()
                        || work
                            .iter()
                            .any(|j| j.owner == Some(player_id) || j.gathering_for(player_id))
                    {
                        continue;
                    }
                    let facing = if let Some(id) = toward {
                        let Some(other) = players.get(&id) else {
                            continue;
                        };
                        let delta = (Vec3::from_array(other.position)
                            - Vec3::from_array(actor.position))
                        .xz();
                        if id == player_id
                            || other.account_id.is_empty()
                            || delta.length() > protocol::FOLLOW_RANGE
                        {
                            continue;
                        }
                        delta.x.atan2(delta.y)
                    } else {
                        yaw
                    };
                    if let Some(actor) = players.get_mut(&player_id) {
                        let gesture = protocol::Gesture::new(kind, facing);
                        actor.state.facing = gesture.yaw.to_degrees().round() as i16 % 360;
                        actor.gesture = Some(gesture);
                    }
                    continue;
                }
                if let ClientMessage::Swap { action } = message {
                    swaps::handle(&mut shared, player_id, action, &game, &store);
                    continue;
                }
                if let ClientMessage::Compare { player_id: id } = message {
                    let Some(actor) = players.get_mut(&player_id) else {
                        break;
                    };
                    if actor.account_id.is_empty()
                        || id == player_id
                        || actor
                            .last_compare
                            .is_some_and(|t| t.elapsed() < Duration::from_millis(350))
                    {
                        continue;
                    }
                    actor.last_compare = Some(Instant::now());
                    let here = Vec3::from_array(actor.position).xz();
                    let Some(other) = players.get(&id) else {
                        continue;
                    };
                    if other.account_id.is_empty()
                        || Vec3::from_array(other.position).xz().distance(here)
                            > protocol::FOLLOW_RANGE
                    {
                        continue;
                    }
                    // Only disclose levels, and only to the requesting connection.
                    let name = other.name.clone();
                    let levels = game
                        .skills
                        .iter()
                        .map(|skill| {
                            let xp = other
                                .state
                                .skill_xp
                                .get(&skill.id)
                                .copied()
                                .unwrap_or_default();
                            (skill.id.clone(), actions::level_progress(xp).0)
                        })
                        .collect();
                    if let Some(actor) = players.get_mut(&player_id) {
                        actor.updates.push(ServerMessage::Comparison {
                            player_id: id,
                            name,
                            levels,
                        });
                    }
                    continue;
                }
                if let ClientMessage::Follow { player_id: leader } = message {
                    request_follow(players, work, &world, player_id, leader);
                    continue;
                }
                let Some(player) = players.get_mut(&player_id) else {
                    break;
                };
                if player.account_id.is_empty() {
                    continue;
                }
                if matches!(
                    message,
                    ClientMessage::Ignore { .. }
                        | ClientMessage::Unignore { .. }
                        | ClientMessage::AddFriend { .. }
                        | ClientMessage::RemoveFriend { .. }
                ) {
                    if player
                        .last_social_edit
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(200))
                    {
                        continue;
                    }
                    player.last_social_edit = Some(Instant::now());
                }
                let social_edit = matches!(
                    message,
                    ClientMessage::RemoveFriend { .. }
                        | ClientMessage::Unignore { .. }
                        | ClientMessage::SetPrivateChat { .. }
                        | ClientMessage::SetPrivateAudience { .. }
                );
                let mut changed_state = false;

                match message {
                    ClientMessage::Shop { object_id, order } => {
                        if player.counter_reply.is_some() {
                            continue;
                        }
                        let shop = world
                            .objects
                            .iter()
                            .find(|o| o.id == object_id && o.patrol.is_none())
                            .and_then(|o| {
                                let id = o.interaction.as_ref()?;
                                game.interactions.iter().find(|d| {
                                    d.id == *id
                                        && !d.shop.is_empty()
                                        && Vec3::from_array(o.position)
                                            .xz()
                                            .distance(Vec3::from_array(player.position).xz())
                                            <= d.range(o.collision_radius)
                                })
                            });
                        let notice = if let Some(def) = shop {
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            player.destination = None;
                            player.input = [0., 0.];
                            actions::cancel(work, player_id);
                            if let Some(order) = order {
                                match player.state.trade(&game, &def.shop, &order) {
                                    Ok((next, notice)) => {
                                        player.state = next;
                                        changed_state = true;
                                        notice
                                    }
                                    Err(reason) => reason.into(),
                                }
                            } else {
                                String::new()
                            }
                        } else {
                            "Walk closer to the shop.".into()
                        };
                        player.counter_reply = Some(ServerMessage::Shop { object_id, notice });
                    }
                    ClientMessage::Storage { object_id, order } => {
                        if player.counter_reply.is_some() {
                            continue;
                        }
                        let near = world.objects.iter().any(|o| {
                            o.id == object_id
                                && o.interaction.as_ref().is_some_and(|id| {
                                    game.interactions.iter().any(|def| {
                                        def.id == *id
                                            && def.storage
                                            && Vec3::from_array(o.position)
                                                .xz()
                                                .distance(Vec3::from_array(player.position).xz())
                                                <= def.range(o.collision_radius)
                                    })
                                })
                        });
                        let notice = if !near {
                            "Walk closer to the Lotus Chest.".into()
                        } else {
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            player.destination = None;
                            player.input = [0., 0.];
                            actions::cancel(work, player_id);
                            if matches!(order, protocol::StorageOrder::Browse) {
                                String::new()
                            } else {
                                match player.state.transfer(&game, &order) {
                                    Err(reason) => reason.into(),
                                    Ok((next, notice)) => {
                                        player.state = next;
                                        changed_state = true;
                                        notice
                                    }
                                }
                            }
                        };
                        player.counter_reply = Some(ServerMessage::Storage { object_id, notice });
                    }
                    ClientMessage::CloseMarket => {
                        player.watching_market = None;
                        continue;
                    }
                    ClientMessage::Market { object_id, order } => {
                        if player.market.is_some() {
                            continue;
                        }
                        player.watching_market = world
                            .objects
                            .iter()
                            .find(|object| {
                                object.id == object_id
                                    && object.interaction.as_ref().is_some_and(|id| {
                                        game.interactions
                                            .iter()
                                            .any(|def| def.id == *id && def.market)
                                    })
                                    && Vec3::from_array(object.position)
                                        .xz()
                                        .distance(Vec3::from_array(player.position).xz())
                                        <= 4.5
                            })
                            .map(|object| Vec3::from_array(object.position).xz());
                        let (offers, notice, sale, change) = if player.watching_market.is_some() {
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            player.destination = None;
                            player.input = [0., 0.];
                            actions::cancel(work, player_id);
                            let changed = !matches!(order, protocol::MarketOrder::Browse);
                            let result = exchange::trade(
                                &mut store.lock().unwrap(),
                                &game,
                                &player.account_id,
                                &mut player.state,
                                order,
                            );
                            if changed && result.is_ok() {
                                player.queue_state(player_id);
                            }
                            result
                                .map(|trade| (trade.offers, trade.notice, trade.sale, trade.change))
                                .unwrap_or_else(|err| {
                                    eprintln!("Exchange: {err}");
                                    (
                                        vec![],
                                        "Exchange unavailable. Use the online preview.".into(),
                                        None,
                                        None,
                                    )
                                })
                        } else {
                            (
                                vec![],
                                "Walk closer to the exchange counter.".into(),
                                None,
                                None,
                            )
                        };
                        player.market = Some(ServerMessage::Market { offers, notice });
                        if let Some(change) = change {
                            for (&id, viewer) in players.iter_mut() {
                                if id == player_id
                                    || viewer.watching_market.is_none()
                                    || sale
                                        .as_ref()
                                        .is_some_and(|(seller, _)| seller == &viewer.account_id)
                                {
                                    continue;
                                }
                                // Updates precede full replies in a tick. Patch any queued
                                // browse in place so it cannot resurrect a removed lot.
                                if let Some(ServerMessage::Market { offers, .. }) =
                                    &mut viewer.market
                                {
                                    change.apply(offers);
                                } else {
                                    viewer.updates.push(ServerMessage::MarketUpdate {
                                        change: change.clone(),
                                    });
                                }
                            }
                        }
                        if let Some((account, sold)) = sale
                            && let Some(seller) =
                                players.values_mut().find(|p| p.account_id == account)
                        {
                            // A browse reply queued earlier this tick is delivered after updates.
                            if let Some(ServerMessage::Market { offers, .. }) = &mut seller.market
                                && let Some(row) =
                                    offers.iter_mut().find(|o| o.id == sold.id && o.mine)
                            {
                                row.sold = true;
                            }
                            seller.updates.push(ServerMessage::Sales {
                                offers: vec![sold],
                                reminder: false,
                            });
                        }
                        continue;
                    }
                    ClientMessage::Rally { point } => {
                        let now = Instant::now();
                        let origin = player.position;
                        if player.last_rally.is_some_and(|t| {
                            now.duration_since(t) < Duration::from_millis(protocol::RALLY_DELAY_MS)
                        }) || !within_range(origin, [point[0], 0., point[1]])
                            || !navigation::walkable(&world, point)
                        {
                            continue;
                        }
                        player.last_rally = Some(now);
                        let marker = ServerMessage::Rally {
                            player_id,
                            player_name: player.name.clone(),
                            point,
                        };
                        broadcast_nearby(players, player_id, origin, marker);
                        continue;
                    }
                    ClientMessage::AddFriend { player_id: peer } => {
                        if social::add_friend(players, player_id, peer) {
                            let actor = players.get_mut(&player_id).unwrap();
                            actor.persist(&mut store.lock().unwrap());
                            actor.queue_state(player_id);
                            social::refresh_presence(players);
                        }
                        continue;
                    }
                    ClientMessage::RemoveFriend { slot } => {
                        if let Some(index) =
                            player.state.friends.iter().position(|f| f.slot == slot)
                        {
                            let entry = player.state.friends.remove(index);
                            player.notice(
                                None,
                                format!("Removed {} from your friends list.", entry.name),
                            );
                            changed_state = true;
                        }
                    }
                    ClientMessage::Ignore { player_id: peer } => {
                        ignore_player(players, player_id, peer, &store);
                        social::refresh_presence(players);
                        continue;
                    }
                    ClientMessage::Unignore { slot } => {
                        if let Some(index) =
                            player.state.ignored.iter().position(|p| p.slot == slot)
                        {
                            let entry = player.state.ignored.remove(index);
                            player.notice(
                                None,
                                format!("Removed {} from your ignore list.", entry.name),
                            );
                            changed_state = true;
                        }
                    }
                    ClientMessage::SetPrivateChat { enabled } => {
                        changed_state = player.state.set_private_mode(if enabled {
                            protocol::PrivateMode::On
                        } else {
                            protocol::PrivateMode::Off
                        });
                    }
                    ClientMessage::SetPrivateAudience { mode } => {
                        changed_state = player.state.set_private_mode(mode);
                    }
                    ClientMessage::Group { action } => {
                        groups::handle(players, player_id, action, &world);
                        continue;
                    }
                    ClientMessage::Whisper {
                        player_id: peer,
                        text,
                    } => {
                        whisper(players, player_id, peer, &text);
                        continue;
                    }
                    ClientMessage::Say { text } => {
                        let now = Instant::now();
                        let Some(text) = accept_speech(&text, &mut player.last_speech, now) else {
                            continue;
                        };
                        let origin = player.position;
                        let speech = ServerMessage::Speech {
                            player_id,
                            player_name: player.name.clone(),
                            text,
                        };
                        broadcast_nearby(players, player_id, origin, speech);
                        continue;
                    }
                    ClientMessage::Eat { item_id } => {
                        if actions::eat(work, player_id, &mut player.state, &game, &item_id) {
                            changed_state = true;
                        }
                    }
                    ClientMessage::Combat { input } => {
                        changed_state =
                            actions::combat_input(&game, &mut player.state, work, player_id, input);
                    }
                    ClientMessage::TogglePrayer => actions::toggle_prayer(work, player_id, &game),
                    ClientMessage::Join { .. }
                    | ClientMessage::Swap { .. }
                    | ClientMessage::Compare { .. }
                    | ClientMessage::Follow { .. }
                    | ClientMessage::Emote { .. } => unreachable!(),
                    ClientMessage::Teleport { .. }
                    | ClientMessage::TeleportTo { .. }
                    | ClientMessage::TeleportToResident { .. } => {
                        let arrival = match message {
                            ClientMessage::Teleport { city } => world.city_arrival(&city),
                            ClientMessage::TeleportTo { point } => world.arrival(point),
                            // The client doesn't receive patrol positions outside its viewing cells.
                            ClientMessage::TeleportToResident { object_id } => {
                                patrols.get(&object_id).and_then(|p| {
                                    world.beside(
                                        Vec3::from_array(player.position).xz(),
                                        p.position,
                                        0.,
                                    )
                                })
                            }
                            _ => unreachable!(),
                        };
                        if let Some(point) = arrival {
                            actions::cancel(work, player_id);
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            changed_state =
                                player.state.cancel_trial("Teleporting stops the clock.");
                            player.arrival = player.arrival.wrapping_add(1);
                            player.route = navigation::Route::default();
                            player.input = [0.; 2];
                            player.destination = None;
                            player.position = point.to_array();
                        }
                    }
                    ClientMessage::EndDialogue => player.conversation = None,
                    ClientMessage::StopWalking => {
                        player.destination = None;
                        player.route = navigation::Route::default();
                    }
                    ClientMessage::MoveTo { destination } => {
                        if destination.iter().all(|value| value.is_finite())
                            && world.clamp_point(Vec3::from_array(destination).xz())
                                == Vec3::from_array(destination).xz()
                        {
                            actions::cancel(work, player_id);
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            let target = Some([destination[0], 0.0, destination[2]]);
                            if player.destination != target {
                                player.route = Default::default();
                            }
                            player.destination = target;
                            player.input = [0.0, 0.0];
                        }
                    }
                    ClientMessage::SetWorn { item_id, worn } => {
                        changed_state = player.state.set_worn(&game, &item_id, worn);
                    }
                    ClientMessage::RestoreEnergy { item_id } => {
                        changed_state = actions::restore_energy(
                            &mut player.run,
                            &mut player.state,
                            &game,
                            &item_id,
                        );
                    }
                    ClientMessage::Ground { action } => {
                        ground.handle(player, player_id, action, &world, &game, &store);
                    }
                    ClientMessage::MoveItem(request) => {
                        changed_state = player.state.move_item(&request);
                    }
                    ClientMessage::ToggleRun => {
                        player.run.toggle();
                        player.state.run_enabled = player.run.enabled;
                        player.persist(&mut store.lock().unwrap());
                    }
                    ClientMessage::SetPin { pin } => {
                        let valid = match &pin {
                            None => true,
                            Some(protocol::MapPin::Quest(id)) => {
                                game.quests.iter().any(|q| q.id == *id)
                            }
                            Some(protocol::MapPin::Training {
                                object,
                                action,
                                supplies,
                            }) => {
                                (!*supplies || game.recipe_chain(object, action).is_some())
                                    && world.objects.iter().any(|o| {
                                        o.id == *object && game.offers(o, action, |_| true)
                                    })
                            }
                        };
                        if valid && player.state.map_pin != pin {
                            player.state.map_pin = pin;
                            changed_state = true;
                        }
                    }
                    ClientMessage::SetQuickItem { item_id, enabled } => {
                        changed_state = player.state.set_quick_item(&game, item_id, enabled);
                    }
                    ClientMessage::SetLeftClick { object, choice } => {
                        if let Some(pref) = &choice
                            && !world
                                .objects
                                .iter()
                                .any(|o| o.id == object && pref.definition(&game, o).is_some())
                        {
                            continue;
                        }
                        changed_state = player.state.set_left_click(object, choice);
                    }
                    ClientMessage::Bookmark { edit } => {
                        changed_state = player
                            .state
                            .edit_bookmark(edit, [player.position[0], player.position[2]]);
                    }
                    ClientMessage::SetCompactGame { enabled } => {
                        changed_state = player.state.compact_game != enabled;
                        player.state.compact_game = enabled;
                    }
                    ClientMessage::SetTabHud { settings } => {
                        if !settings.valid() {
                            continue;
                        }
                        changed_state = player.state.tab_hud != settings;
                        player.state.tab_hud = settings;
                    }
                    ClientMessage::ReadUnlocks { keys } => {
                        changed_state = player.state.read_unlocks(&keys);
                    }
                    ClientMessage::SetXpHud { settings } => {
                        if let protocol::XpSource::Skill(id) = &settings.source
                            && !game.skills.iter().any(|skill| skill.id == *id)
                        {
                            continue;
                        }
                        changed_state = player.state.xp_hud != settings;
                        player.state.xp_hud = settings;
                    }
                    ClientMessage::SetGoal { skill, level } => {
                        let goal = if let Some(skill) = skill {
                            if !(2..=actions::MAX_LEVEL).contains(&level)
                                || !game.skills.iter().any(|s| s.id == skill)
                            {
                                continue;
                            }
                            let xp = player
                                .state
                                .skill_xp
                                .get(&skill)
                                .copied()
                                .unwrap_or_default();
                            if xp >= actions::LEVEL_XP[level as usize - 1] {
                                continue;
                            }
                            Some((skill, level, xp))
                        } else {
                            None
                        };
                        changed_state = player.state.training_goal != goal;
                        player.state.training_goal = goal;
                    }
                    ClientMessage::MoveInput { direction } => {
                        let mut direction = [direction[0], direction[1]];
                        let length =
                            (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
                        if !length.is_finite() {
                            direction = [0.0, 0.0];
                        } else if length > 1.0 {
                            direction = [direction[0] / length, direction[1] / length];
                        }
                        player.input = direction;
                        if length > 0.0 {
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            actions::cancel(work, player_id);
                            player.destination = None;
                        }
                    }
                    ClientMessage::Cast { spell, repeat } => {
                        if player.input == [0., 0.]
                            && actions::begin_spell(
                                &game,
                                work,
                                player_id,
                                &player.state,
                                &spell,
                                repeat,
                            )
                        {
                            player.conversation = None;
                            player.gesture = None;
                            player.stop_following();
                            player.destination = None;
                        }
                    }
                    ClientMessage::StopGathering => {
                        if work
                            .iter()
                            .any(|job| job.gathering_for(player_id) || job.casting_for(player_id))
                        {
                            actions::cancel(work, player_id);
                        }
                    }
                    ClientMessage::Interact {
                        repeat,
                        rounds,
                        object_id,
                        interaction_id,
                    } => {
                        if rounds.is_some() && !repeat {
                            continue;
                        }
                        if let Some(object) = world.objects.iter().find(|object| {
                            object.id == object_id
                                && game.permits(object, &interaction_id, &player.state.quests)
                        }) {
                            let pos = patrols
                                .get(&object_id)
                                .map(|p| p.position)
                                .unwrap_or_else(|| Vec3::from_array(object.position).xz());
                            if Vec3::from_array(player.position).xz().distance(pos) <= 4.5 {
                                if let Some(definition) = game
                                    .interactions
                                    .iter()
                                    .find(|definition| definition.id == interaction_id)
                                {
                                    if repeat
                                        && (!definition.repeatable()
                                            || patrols.contains_key(&object_id))
                                    {
                                        continue;
                                    }
                                    if Vec3::from_array(player.position).xz().distance(pos)
                                        > definition.range(object.collision_radius)
                                    {
                                        continue;
                                    }
                                    player.face(pos - Vec3::from_array(player.position).xz());
                                    player.gesture = None;
                                    player.stop_following();
                                    player.destination = None;
                                    player.input = [0., 0.];
                                    player.conversation = None;
                                    if definition.dialogue.is_none()
                                        && let Some(patrol) = patrols.get_mut(&object_id)
                                    {
                                        patrol.hold(2.0 + definition.duration_ms as f32 / 1000.);
                                    }
                                    match actions::begin_action(
                                        &game,
                                        work,
                                        player_id,
                                        &object_id,
                                        definition,
                                        &player.state,
                                        rounds.map_or_else(|| repeat.into(), actions::Batch::Exact),
                                    ) {
                                        actions::Start::Waiting => continue,
                                        actions::Start::TookOver(series) => {
                                            if let Some(previous) = players.get_mut(&series.player)
                                            {
                                                previous.work_notice(series.player, format!(
                                                    "Another player took the spot. {}/{} rounds done.",
                                                    series.completed, series.total
                                                ));
                                                previous.persist(&mut store.lock().unwrap());
                                            }
                                            continue;
                                        }
                                        actions::Start::OpeningSpecial => {
                                            player.state.opening_special = false
                                        }
                                        actions::Start::Unavailable(reason) => {
                                            player.work_notice(player_id, reason);
                                            player.persist(&mut store.lock().unwrap());
                                            continue;
                                        }
                                        actions::Start::Immediate => {
                                            if definition.dialogue.is_some() {
                                                player.conversation =
                                                    Some((object_id.clone(), Instant::now()));
                                            }
                                            actions::apply_interaction(
                                                &mut player.state,
                                                &game,
                                                definition,
                                            );
                                        }
                                    }
                                    changed_state = true;
                                }
                            }
                        }
                    }
                }
                if changed_state {
                    player.persist(&mut store.lock().unwrap());
                    player.queue_state(player_id);
                    if player.state.private_chat_off {
                        let contacts = std::mem::take(&mut player.contacts);
                        forget_contacts(players, player_id, contacts);
                        groups::leave(players, player_id);
                    }
                    if social_edit {
                        social::refresh_presence(players);
                    }
                }
            }
            Err(error) => {
                eprintln!("Player {player_id} socket closed: {error}");
                break;
            }
        }
    }
    disconnect(&mut state.lock().unwrap(), &store, player_id);
}

fn spawn_point(
    world: &WorldDefinition,
    start: Option<&str>,
    saved: Option<[f32; 2]>,
) -> Option<[f32; 2]> {
    let entry = |name: &str| {
        world
            .districts
            .iter()
            .find(|d| d.id == name)
            .map(|d| d.entry)
    };
    start
        .and_then(entry)
        .into_iter()
        .chain(saved)
        .chain(entry("market"))
        .chain(world.districts.iter().map(|d| d.entry))
        .chain([[0., 12.]])
        .find(|&point| navigation::walkable(world, point))
}

fn ranked_skills(game: &GameDefinitions) -> Arc<[String]> {
    game.skills.iter().map(|skill| skill.id.clone()).collect()
}

// Signing out is when a character's hiscores change. The standings come from
// memory, so they are right even while the full save is still pending.
fn rank(storage: &mut accounts::Store, skills: &[String], id: &str, state: &PlayerGameState) {
    if id.is_empty() {
        return;
    }
    if let Err(err) = storage.roll_up(id, &accounts::standings(skills, &state.skill_xp)) {
        eprintln!("Could not roll up hiscores for character {id}: {err}");
    }
}

fn disconnect(shared: &mut SharedState, store: &Mutex<accounts::Store>, id: u64) {
    actions::cancel(&mut shared.work, id);
    swaps::leave(shared, id);
    groups::leave(&mut shared.players, id);
    let Some(mut player) = shared.players.remove(&id) else {
        return;
    };
    if !player.account_id.is_empty() {
        forget_contacts(
            &mut shared.players,
            id,
            std::mem::take(&mut player.contacts),
        );
        social::refresh_presence(&mut shared.players);
        // Keep the final full save serialized with the next join.
        let mut storage = store.lock().unwrap();
        player.persist(&mut storage);
        rank(&mut storage, &shared.ranked, &player.account_id, &player.state);
        drop(storage);
        if player.unsaved {
            let checkpoint = player.checkpoint();
            shared
                .pending_saves
                .insert(player.account_id, (player.state, checkpoint));
        }
    }
    println!("Player {id} disconnected");
}

// Only changed checkpoints are written. The store lock is acquired before releasing
// the world lock so a later disconnect save always wins over an in-flight batch.
fn checkpoint_loop(state: Arc<Mutex<SharedState>>, store: Arc<Mutex<accounts::Store>>) {
    let mut previous = HashMap::new();
    loop {
        thread::sleep(Duration::from_secs(2));
        let mut shared = state.lock().unwrap();
        let mut expired = vec![];
        {
            let mut storage = store.lock().unwrap();
            shared
                .pending_saves
                .retain(|id, (state, checkpoint)| storage.save(id, state, *checkpoint).is_err());
            for (&id, player) in &mut shared.players {
                if player.unsaved {
                    player.persist(&mut storage);
                }
                if let Some(session) = &player.session {
                    match storage.session_valid(session) {
                        Ok(true) => {}
                        Ok(false) => expired.push(id),
                        Err(err) => {
                            eprintln!("Session check failed: {err}");
                            expired.push(id);
                        }
                    }
                }
            }
        }
        for id in expired {
            disconnect(&mut shared, &store, id);
        }
        previous.retain(|id, _| shared.players.contains_key(id));
        let mut changed = vec![];
        let mut batch = vec![];
        for (&id, player) in &shared.players {
            let checkpoint = player.checkpoint();
            if player.account_id.is_empty() || previous.get(&id) == Some(&checkpoint) {
                continue;
            }
            changed.push((id, checkpoint));
            batch.push((player.account_id.clone(), checkpoint));
        }
        if batch.is_empty() {
            continue;
        }
        let mut storage = store.lock().unwrap();
        drop(shared);
        match storage.save_checkpoints(&batch) {
            Ok(()) => previous.extend(changed),
            Err(err) => eprintln!("Could not save character positions: {err}"),
        }
    }
}

fn sanitize_account_id(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
        .take(48)
        .collect()
}

fn request_follow(
    players: &mut HashMap<u64, ServerPlayer>,
    work: &mut Vec<protocol::Work>,
    world: &WorldDefinition,
    id: u64,
    leader: Option<u64>,
) {
    let Some(player) = players.get_mut(&id) else {
        return;
    };
    if player.account_id.is_empty() {
        return;
    }
    let Some(leader) = leader else {
        player.stop_following();
        return;
    };
    if player
        .last_follow
        .is_some_and(|at| at.elapsed() < Duration::from_millis(250))
    {
        return;
    }
    player.last_follow = Some(Instant::now());
    let from = Vec3::from_array(player.position).xz();
    let Some(other) = players.get(&leader) else {
        return;
    };
    let actor = &players[&id];
    if other.account_id.is_empty()
        || other.ignores(&actor.account_id)
        || actor.ignores(&other.account_id)
    {
        return;
    }
    // Reject circular chains before changing movement or cancelling work.
    let mut cursor = Some(leader);
    for _ in 0..32 {
        let Some(next) = cursor else { break };
        if next == id {
            return;
        }
        cursor = players
            .get(&next)
            .and_then(|p| p.following.as_ref())
            .map(|t| t.leader);
    }
    if cursor.is_some() {
        return;
    }
    let Some(trail) = follow::Trail::start(
        leader,
        other.arrival,
        from,
        Vec3::from_array(other.position).xz(),
        world,
    ) else {
        return;
    };
    let name = other.name.clone();
    let player = players.get_mut(&id).unwrap();
    actions::cancel(work, id);
    player.route = Default::default();
    player.input = [0.; 2];
    player.destination = None;
    player.gesture = None;
    player.following = Some(trail);
    player.follow_update = Some(ServerMessage::Following {
        leader: Some((leader, name)),
    });
}

fn step_world(state: &mut SharedState, world: &WorldDefinition, planner: &routes::Planner) {
    planner.collect(&mut state.players);
    // Each visitor holds the patrol independently. Never leave a resident
    // stuck indefinitely when a browser sleeps with the dialogue open.
    for player in state.players.values_mut() {
        if let Some((id, started)) = &player.conversation {
            if started.elapsed() >= Duration::from_secs(60)
                || player.input != [0.; 2]
                || player.destination.is_some()
                || player.following.is_some()
                || player.gesture.is_some()
            {
                player.conversation = None;
            } else if let Some(patrol) = state.patrols.get_mut(id) {
                patrol.hold(TICK_RATE.as_secs_f32());
            }
        }
    }
    for patrol in state.patrols.values_mut() {
        patrol.advance(TICK_RATE.as_secs_f32());
    }
    // Read every leader before moving anyone to keep chains independent of map order.
    let leaders: HashMap<_, _> = state
        .players
        .values()
        .filter_map(|p| {
            let id = p.following.as_ref()?.leader;
            let leader = state.players.get(&id)?;
            Some((id, (leader.arrival, Vec3::from_array(leader.position).xz())))
        })
        .collect();
    for (&id, player) in &mut state.players {
        let dt = TICK_RATE.as_secs_f32();
        if player.gesture.as_mut().is_some_and(|g| !g.advance(dt)) {
            player.gesture = None;
        }
        let movement_time = player.run.movement_time(dt);
        let here = Vec3::from_array(player.position).xz();
        let next = if let Some(trail) = &mut player.following {
            if let Some(&(arrival, to)) = leaders.get(&trail.leader)
                && arrival == trail.arrival
                && let Some(next) = trail.advance(world, here, to, movement_time)
            {
                next
            } else {
                player.gesture = None;
                player.stop_following();
                here
            }
        } else if !planner.ready(id, player, world, here) {
            here
        } else {
            let next = player.route.advance(
                world,
                here,
                Vec2::from_array(player.input),
                player.destination.map(|p| Vec3::from_array(p).xz()),
                movement_time,
            );
            if player.route.finished() {
                player.destination = None;
            }
            next
        };
        player.face(next - here);
        player.run.update(dt, next != here, &player.state);
        if player.state.run_enabled != player.run.enabled {
            player.state.run_enabled = player.run.enabled;
            player.unsaved = true;
        }
        player.position = [next.x, world.height(next), next.y];
    }
}

impl ServerPlayer {
    fn face(&mut self, delta: Vec2) {
        if delta.length_squared() > 0.000004 {
            self.state.facing = delta.x.atan2(delta.y).to_degrees().round() as i16;
        }
    }

    fn client_state(&self) -> PlayerGameState {
        let mut state = self.state.clone();
        for entry in state.ignored.iter_mut().chain(&mut state.friends) {
            entry.character.clear();
        }
        state
    }

    fn ignores(&self, character: &str) -> bool {
        self.state
            .ignored
            .iter()
            .any(|entry| entry.character == character)
    }

    fn notice(&mut self, ignored: Option<u64>, text: String) {
        self.updates
            .push(ServerMessage::IgnoreNotice { ignored, text });
    }

    fn persist(&mut self, storage: &mut accounts::Store) {
        self.unsaved = match storage.save(&self.account_id, &self.state, self.checkpoint()) {
            Ok(()) => false,
            Err(err) => {
                eprintln!("Could not save character {}: {err}", self.account_id);
                true
            }
        };
    }

    fn checkpoint(&self) -> accounts::Checkpoint {
        let [x, _, z] = self.position;
        accounts::Checkpoint {
            position: [x, z],
            energy: self.run.energy,
        }
    }

    fn stop_following(&mut self) {
        if self.following.take().is_some() {
            self.follow_update = Some(ServerMessage::Following { leader: None });
        }
    }

    fn work_notice(&mut self, player_id: u64, message: String) {
        let journal = &mut self.state.journal;
        journal.push(message);
        journal.drain(..journal.len().saturating_sub(32));
        self.queue_state(player_id);
    }

    fn queue_state(&mut self, player_id: u64) {
        self.updates.push(ServerMessage::PlayerState {
            player_id,
            state: self.client_state(),
        });
    }
}

// Preserve the 20 Hz phase through normal scheduler jitter. After missing a
// whole step, discard the backlog: newly started work must not inherit it.
fn next_deadline(deadline: Instant, started: Instant) -> Instant {
    if started.saturating_duration_since(deadline) >= TICK_RATE {
        started + TICK_RATE
    } else {
        deadline + TICK_RATE
    }
}

#[cfg(test)]
mod spawn_tests {
    use super::*;
    #[test]
    fn private_locations_are_bounded_and_old_saves_need_no_migration() {
        use protocol::{BOOKMARK_LENGTH, BOOKMARK_SLOTS, BookmarkEdit};
        let original = serde_json::to_string(&PlayerGameState::default()).unwrap();
        assert!(!original.contains("bookmarks"));
        let mut state: PlayerGameState = serde_json::from_str(&original).unwrap();
        let save = |slot, name: &str| BookmarkEdit::Save {
            slot,
            name: name.into(),
        };
        let point = [-128., -320.];
        for invalid in ["  ", "two\nlines", &"x".repeat(BOOKMARK_LENGTH + 1)] {
            assert!(!state.edit_bookmark(save(0, invalid), point));
        }
        assert!(!state.edit_bookmark(save(0, "rice"), [f32::NAN, 1.]));
        for slot in 0..BOOKMARK_SLOTS {
            assert!(state.edit_bookmark(save(slot, "  Baan  "), point));
            assert_eq!(state.bookmark(slot).unwrap().name, "Baan");
        }
        assert!(!state.edit_bookmark(save(BOOKMARK_SLOTS, "seven"), point));
        let old = state.bookmark(0).unwrap().clone();
        let remove = BookmarkEdit::Remove { expected: old };
        assert!(state.edit_bookmark(remove.clone(), point));
        assert!(state.edit_bookmark(save(0, "Baan"), [10., 20.]));
        assert!(!state.edit_bookmark(remove, point));
        let restored: PlayerGameState =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(restored.bookmarks, state.bookmarks);
    }

    #[test]
    fn district_overrides_only_apply_to_known_safe_entries() {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        let saved = Some([-27., 0.]);
        assert_eq!(spawn_point(&world, None, saved), saved);
        assert_eq!(spawn_point(&world, Some("unknown"), saved), saved);
        assert_eq!(spawn_point(&world, Some("canal"), saved), Some([43., 0.]));
        world.spatial.take();
        world.blocked.push([42., -1., 44., 1.]);
        assert_eq!(spawn_point(&world, Some("canal"), saved), saved);
    }

    #[test]
    fn changed_map_or_invalid_save_uses_safe_market_entry() {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap();
        world.spatial.take();
        world.blocked.push([-28., -1., -26., 1.]);
        for bad in [
            [-27., 0.],
            [44., 10.],
            [-21., 10.],
            [5000., 0.],
            [f32::NAN, 2.],
        ] {
            assert_eq!(spawn_point(&world, None, Some(bad)), Some([0., 12.]));
        }
        world.spatial.take();
        world.blocked.push(world.bounds.map(|v| v as f32));
        assert_eq!(spawn_point(&world, None, None), None);
    }
}

#[cfg(test)]
mod shutdown_tests {
    use super::*;

    #[test]
    fn failed_character_remains_pending_without_rewriting_successes() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE characters (
            id TEXT PRIMARY KEY, progress TEXT, run_energy REAL, energy_saved_ms INTEGER,
            last_x REAL, last_z REAL, updated_at TEXT);
            INSERT INTO characters(id) VALUES ('online');
            CREATE TABLE writes(id TEXT);
            CREATE TRIGGER counted AFTER UPDATE ON characters
            BEGIN INSERT INTO writes VALUES (NEW.id); END;",
        )
        .unwrap();
        let mut store = accounts::Store::Accounts(db);
        let mut pending = HashMap::new();
        for id in ["online", "pending"] {
            pending.insert(
                id.to_owned(),
                (
                    PlayerGameState::default(),
                    accounts::Checkpoint {
                        position: [-517., -636.],
                        energy: 67.,
                    },
                ),
            );
        }
        assert!(flush_shutdown(&mut pending, &mut store).is_err());
        assert_eq!(pending.len(), 1);
        assert!(pending.contains_key("pending"));
        let accounts::Store::Accounts(db) = &store else {
            unreachable!()
        };
        let writes: i64 = db
            .query_row("SELECT count(*) FROM writes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(writes, 1);
        db.execute("INSERT INTO characters(id) VALUES ('pending')", [])
            .unwrap();
        flush_shutdown(&mut pending, &mut store).unwrap();
        assert!(pending.is_empty());
    }
}

#[cfg(test)]
mod tick_tests {
    use super::*;

    #[test]
    fn ordinary_jitter_does_not_accumulate() {
        let start = Instant::now();
        let mut next = start;
        for _ in 0..20 {
            next = next_deadline(next, next + Duration::from_millis(2));
        }
        assert_eq!(next, start + Duration::from_secs(1));
    }

    #[test]
    fn pause_cannot_pay_for_new_work() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let trap = game
            .interactions
            .iter()
            .find(|item| item.id == "fish_prawns")
            .unwrap();
        let start = Instant::now();
        for delay in [TICK_RATE, Duration::from_secs(10)] {
            let resumed = start + delay;
            let mut jobs = Vec::new();
            let mut player = PlayerGameState::default();
            assert!(matches!(
                actions::begin(&game, &mut jobs, 1, "trap_0", trap, &player),
                actions::Start::Waiting
            ));
            let mut deadline = start;
            let mut now = resumed;
            let duration = Duration::from_millis(trap.duration_ms.into());
            while now < resumed + duration {
                assert!(
                    player.inventory.is_empty(),
                    "trap paid before its final tick"
                );
                deadline = next_deadline(deadline, now);
                assert!(deadline > now, "simulation is replaying a missed step");
                actions::advance(
                    &mut jobs,
                    TICK_RATE.as_secs_f32(),
                    &game,
                    |_, _, def, outcome| actions::finish(&mut player, &game, def, outcome),
                );
                now = deadline;
            }
            assert_eq!(player.inventory["river_prawn"], 1);
            assert_eq!(player.skill_xp["fishing"], 15);
            assert_eq!(jobs[0].owner, None);
        }
    }
}
