#![allow(dead_code)]

use std::{
    collections::{HashMap, VecDeque},
    env, fs,
    io::{BufRead, BufReader},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[path = "../accounts.rs"]
mod accounts;
#[path = "../actions.rs"]
mod actions;
#[path = "../content.rs"]
mod content;
#[path = "../delivery.rs"]
mod delivery;
#[path = "../exchange.rs"]
mod exchange;
#[path = "../protocol.rs"]
mod protocol;
use content::{GameDefinitions, WorldDefinition};
use protocol::{ClientMessage, PlayerGameState, PlayerSnapshot, ServerMessage};

const TICK_RATE: Duration = Duration::from_millis(50);
#[path = "../navigation.rs"]
mod navigation;
use bevy_math::{Vec2, Vec3, Vec3Swizzles};

#[derive(Default)]
struct SharedState {
    patrols: HashMap<String, navigation::Patrol>,
    work: Vec<protocol::Work>,
    players: HashMap<u64, ServerPlayer>,
}

struct ServerPlayer {
    route: navigation::Route,
    name: String,
    account_id: String,
    position: [f32; 3],
    destination: Option<[f32; 3]>,
    input: [f32; 2],
    state: PlayerGameState,
    outbox: delivery::Outbox,
    updates: Vec<ServerMessage>,
    last_speech: Option<Instant>,
    speech: VecDeque<ServerMessage>,
    market: Option<ServerMessage>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = env::var("SIAMSCAPE_BIND").unwrap_or_else(|_| "127.0.0.1:7777".into());
    let content_dir = env::var_os("SIAMSCAPE_CONTENT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/definitions"));
    let source = fs::read_to_string(content_dir.join("world.ron"))?;
    let world: WorldDefinition = ron::from_str(&source)?;
    let world = Arc::new(world);
    let source = fs::read_to_string(content_dir.join("gameplay.ron"))?;
    let game: GameDefinitions = ron::from_str(&source)?;
    let game = Arc::new(game);
    let save_path = env::var_os("SIAMSCAPE_SAVE_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/players.json"));
    let db = env::var_os("SIAMSCAPE_ACCOUNTS_DB").map(PathBuf::from);
    println!(
        "Character store: {}",
        if db.is_some() {
            "Laravel tickets and SQLite"
        } else {
            "local development JSON"
        }
    );
    let store = Arc::new(Mutex::new(accounts::Store::open(db, save_path)?));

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

    let mut initial = SharedState::default();
    for object in &world.objects {
        if let Some(patrol) = navigation::Patrol::new(&world, object)? {
            initial.patrols.insert(object.id.clone(), patrol);
        }
    }
    let state = Arc::new(Mutex::new(initial));
    let ids = Arc::new(AtomicU64::new(1));
    let mut tick = 0_u64;
    let mut next_tick = Instant::now();

    loop {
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
                        route: Default::default(),
                        name: format!("Wayfarer{player_id}"),
                        account_id: String::new(),
                        position: [0.0, 0.0, 12.0],
                        destination: None,
                        input: [0.0, 0.0],
                        state: PlayerGameState::default(),
                        outbox,
                        updates: Vec::new(),
                        last_speech: None,
                        speech: VecDeque::new(),
                        market: None,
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
            step_world(&mut shared, &world);
            let SharedState { players, work, .. } = &mut *shared;
            actions::advance(
                work,
                TICK_RATE.as_secs_f32(),
                &game,
                |id, _, definition, won| {
                    let Some(player) = players.get_mut(&id) else {
                        return false;
                    };
                    let success = actions::finish(&mut player.state, &game, definition, won);
                    if success {
                        if let Err(error) = store
                            .lock()
                            .unwrap()
                            .save(&player.account_id, &player.state)
                        {
                            eprintln!("Could not save player {id}: {error}");
                        }
                    }
                    player.queue_state(id);
                    success
                },
            );
            let snapshot = ServerMessage::Snapshot {
                work: shared.work.clone(),
                npcs: shared
                    .patrols
                    .iter()
                    .map(|(id, path)| (id.clone(), path.position.to_array()))
                    .collect(),
                tick,
                players: shared
                    .players
                    .iter()
                    .filter(|(_, player)| !player.account_id.is_empty())
                    .map(|(id, player)| PlayerSnapshot {
                        id: *id,
                        name: player.name.clone(),
                        position: player.position,
                    })
                    .collect(),
            };
            let packet = delivery::snapshot(&snapshot)?;
            let mut disconnected = Vec::new();
            for (id, player) in &mut shared.players {
                if player.account_id.is_empty() {
                    continue;
                }
                let mut private = std::mem::take(&mut player.updates);
                private.extend(player.speech.drain(..));
                private.extend(player.market.take());
                if !player.outbox.publish(&packet, private) {
                    disconnected.push(*id);
                }
            }
            for id in disconnected {
                actions::cancel(&mut shared.work, id);
                if shared.players.remove(&id).is_some() {
                    println!("Player {id} disconnected");
                }
            }
        } else {
            thread::sleep(Duration::from_millis(2));
        }
    }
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
                    work,
                    players,
                    patrols,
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
                    if let Some(district) = world
                        .districts
                        .iter()
                        .find(|d| Some(&d.id) == start.as_ref())
                    {
                        player.position = [district.entry[0], 0., district.entry[1]];
                    }
                    player.account_id = character.id;
                    player.name = character.name;
                    player.state = character.state;
                    if reader.get_ref().set_read_timeout(None).is_err()
                        || !player.outbox.handshake(ServerMessage::Welcome {
                            player_id,
                            state: player.state.clone(),
                        })
                    {
                        break;
                    }
                    println!("Player {player_id} joined as {}", player.name);
                    continue;
                }
                let Some(player) = players.get_mut(&player_id) else {
                    break;
                };
                if player.account_id.is_empty() {
                    continue;
                }
                let mut changed_state = false;

                match message {
                    ClientMessage::Market { object_id, order } => {
                        if player.market.is_some() {
                            continue;
                        }
                        let near = world.objects.iter().any(|object| {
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
                        });
                        let (offers, notice) = if near {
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
                            result.unwrap_or_else(|err| {
                                eprintln!("Exchange: {err}");
                                (
                                    vec![],
                                    "Exchange unavailable. Use the online preview.".into(),
                                )
                            })
                        } else {
                            (vec![], "Walk closer to the exchange counter.".into())
                        };
                        player.market = Some(ServerMessage::Market { offers, notice });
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
                        for listener in players.values_mut() {
                            if !listener.account_id.is_empty()
                                && within_range(origin, listener.position)
                            {
                                if listener.speech.len() >= 16 {
                                    listener.speech.pop_front();
                                }
                                listener.speech.push_back(speech.clone());
                            }
                        }
                        continue;
                    }
                    ClientMessage::Eat { item_id } => {
                        if actions::eat(work, player_id, &mut player.state, &game, &item_id) {
                            changed_state = true;
                        }
                    }
                    ClientMessage::TogglePrayer => actions::toggle_prayer(work, player_id),
                    ClientMessage::Join { .. } => unreachable!(),
                    ClientMessage::MoveTo { destination } => {
                        if destination.iter().all(|value| value.is_finite())
                            && destination[0].abs() <= 58.0
                            && destination[2].abs() <= 58.0
                        {
                            actions::cancel(work, player_id);
                            player.destination = Some([destination[0], 0.0, destination[2]]);
                            player.input = [0.0, 0.0];
                        }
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
                            actions::cancel(work, player_id);
                            player.destination = None;
                        }
                    }
                    ClientMessage::Interact {
                        object_id,
                        interaction_id,
                    } => {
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
                                    if Vec3::from_array(player.position).xz().distance(pos)
                                        > definition.range(object.collision_radius)
                                    {
                                        continue;
                                    }
                                    player.destination = None;
                                    player.input = [0., 0.];
                                    if let Some(patrol) = patrols.get_mut(&object_id) {
                                        patrol.hold(2.0 + definition.duration_ms as f32 / 1000.);
                                    }
                                    match actions::begin(
                                        &game,
                                        work,
                                        player_id,
                                        &object_id,
                                        definition,
                                        &player.state,
                                    ) {
                                        actions::Start::Waiting => continue,
                                        actions::Start::Unavailable(reason) => {
                                            player.state.journal.push(reason);
                                            let excess =
                                                player.state.journal.len().saturating_sub(32);
                                            player.state.journal.drain(..excess);
                                            player.queue_state(player_id);
                                            continue;
                                        }
                                        actions::Start::Immediate => {}
                                    }
                                    actions::apply_interaction(
                                        &mut player.state,
                                        &game,
                                        definition,
                                    );
                                    changed_state = true;
                                }
                            }
                        }
                    }
                }
                if changed_state {
                    if let Err(error) = store
                        .lock()
                        .unwrap()
                        .save(&player.account_id, &player.state)
                    {
                        eprintln!("Could not save player {player_id}: {error}");
                    }
                    player.queue_state(player_id);
                }
            }
            Err(error) => {
                eprintln!("Player {player_id} socket closed: {error}");
                break;
            }
        }
    }
    let mut shared = state.lock().unwrap();
    actions::cancel(&mut shared.work, player_id);
    let removed = shared.players.remove(&player_id).is_some();
    if removed {
        println!("Player {player_id} disconnected");
    }
}

fn within_range(a: [f32; 3], b: [f32; 3]) -> bool {
    Vec3::from_array(a)
        .xz()
        .distance_squared(Vec3::from_array(b).xz())
        <= protocol::CHAT_RANGE.powi(2)
}

fn clean_text(value: &str, limit: usize) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn accept_speech(text: &str, last: &mut Option<Instant>, now: Instant) -> Option<String> {
    if last.is_some_and(|previous| {
        now.duration_since(previous) < Duration::from_millis(protocol::CHAT_DELAY_MS)
    }) {
        return None;
    }
    let line = clean_text(text, protocol::CHAT_LIMIT);
    if line.is_empty() {
        return None;
    }
    *last = Some(now);
    Some(line)
}

fn sanitize_account_id(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
        .take(48)
        .collect()
}

fn step_world(state: &mut SharedState, world: &WorldDefinition) {
    for patrol in state.patrols.values_mut() {
        patrol.advance(TICK_RATE.as_secs_f32());
    }
    for player in state.players.values_mut() {
        let next = player.route.advance(
            world,
            Vec3::from_array(player.position).xz(),
            Vec2::from_array(player.input),
            player.destination.map(|p| Vec3::from_array(p).xz()),
            TICK_RATE.as_secs_f32(),
        );
        player.position = [next.x, 0., next.y];
        if player.route.finished() {
            player.destination = None;
        }
    }
}

impl ServerPlayer {
    fn queue_state(&mut self, player_id: u64) {
        self.updates.push(ServerMessage::PlayerState {
            player_id,
            state: self.state.clone(),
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
                    |_, _, def, won| actions::finish(&mut player, &game, def, won),
                );
                now = deadline;
            }
            assert_eq!(player.inventory["river_prawn"], 1);
            assert_eq!(player.skill_xp["fishing"], 15);
            assert_eq!(jobs[0].owner, None);
        }
    }
}

#[cfg(test)]
mod chat_tests {
    use super::*;
    #[test]
    fn local_speech_is_bounded_and_rate_limited() {
        let now = Instant::now();
        let mut last = None;
        assert!(accept_speech("  \n\t", &mut last, now).is_none());
        assert_eq!(
            accept_speech("  nice\n   day!\u{202e}", &mut last, now).unwrap(),
            "nice day!"
        );
        assert!(accept_speech("again", &mut last, now).is_none());
        assert_eq!(
            accept_speech(&"ก".repeat(90), &mut last, now + Duration::from_secs(1))
                .unwrap()
                .chars()
                .count(),
            protocol::CHAT_LIMIT
        );
        assert!(within_range([0.; 3], [protocol::CHAT_RANGE, 0., 0.]));
        assert!(!within_range([0.; 3], [protocol::CHAT_RANGE, 0., 1.]));
    }
}
