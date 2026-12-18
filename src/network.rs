use bevy::platform::time::Instant;
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::{
    Mutex,
    mpsc::{self, Receiver, Sender},
};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    thread,
};

use crate::{
    content::ContentDatabase,
    game::{GameSession, InteractionCommand, MoveTarget, OrbitCamera, Player},
    protocol::{ClientMessage, PlayerGameState, PlayerSnapshot, ServerMessage},
    world::spawn_prefab_visual,
};

pub struct NetworkPlugin;

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, receive_browser.before(apply_server_messages))
            .add_systems(Last, flush_browser);
        app.init_resource::<NetworkClient>()
            .add_systems(PostUpdate, (end_dialogue, end_market))
            .add_systems(Startup, start_network)
            .add_systems(
                Update,
                (
                    (apply_server_messages, reset_controls, move_remotes)
                        .chain()
                        .before(crate::game::handle_camera),
                    (send_movement, send_interactions)
                        .chain()
                        .after(crate::game::interact),
                ),
            );
    }
}

#[derive(Component)]
pub(crate) struct RemotePlayer {
    /// Server position for social distances and walk targets. Transform is visual.
    pub position: Vec3,
    pub id: u64,
    pub outfit: Option<String>,
    pub running: bool,
    pub facing: i16,
    pub worn: Vec<String>,
}

#[derive(Component)]
struct RemotePosition(crate::motion::Motion);

fn move_remotes(time: Res<Time>, mut actors: Query<(&mut RemotePosition, &mut Transform)>) {
    for (mut target, mut pose) in &mut actors {
        let next = target.0.advance(time.delta_secs());
        if pose.translation != next {
            pose.translation = next;
        }
    }
}

pub struct Comparison {
    pub id: u64,
    pub name: String,
    pub levels: HashMap<String, u8>,
}

pub struct Rally {
    pub owner: u64,
    pub point: Vec2,
    pub caption: String,
    pub sent: Instant,
}

#[derive(Resource, Default)]
pub struct NetworkClient {
    pub character_name: String,
    pub ground: Vec<crate::protocol::GroundItem>,
    pub facing: i16,
    pub rally: Option<Rally>,
    last_mark: Option<Instant>,
    pub run: crate::protocol::Run,
    pub gestures: HashMap<u64, crate::protocol::Gesture>,
    outbound: Option<Sender<ClientMessage>>,
    inbound: Option<Mutex<Receiver<NetworkEvent>>>,
    local_player_id: Option<u64>,
    pub(crate) traders: HashSet<u64>,
    remote_players: HashMap<u64, Entity>,
    crowd: crate::crowd::Crowd,
    last_destination: Option<Vec3>,
    last_input: [f32; 2],
    last_input_sent: Option<Instant>,
    pub tick: Option<u64>,
    pub connected: bool,
    // Before the first login solo play remains available. Once online, keep
    // the saved character frozen until a fresh authoritative snapshot arrives.
    pub reconnecting: bool,
    reset_controls: bool,
    pending_compare: Option<(u64, Instant)>,
    pub swap: Option<crate::protocol::SwapView>,
    pub comparison: Option<Comparison>,
    pub following: Option<(u64, String)>,
    pub(crate) follow_motion: Option<crate::motion::Motion>,
    pub position: Option<Vec3>,
    pub npcs: HashMap<String, [f32; 2]>,
    pub listeners: HashMap<String, (u64, Vec2)>,
}

impl NetworkClient {
    pub fn paused(&self) -> bool {
        self.reconnecting || (self.connected && self.position.is_none())
    }

    pub fn emote(&mut self, kind: crate::protocol::Emote, toward: Option<u64>, yaw: f32) {
        if self.connected {
            if let Some(tx) = &self.outbound {
                let _ = tx.send(ClientMessage::Emote { kind, toward, yaw });
            }
        } else if toward.is_none() {
            self.gestures
                .entry(0)
                .or_insert_with(|| crate::protocol::Gesture::new(kind, yaw));
        }
    }

    pub fn set_pin(&self, pin: Option<crate::protocol::MapPin>) {
        if self.connected
            && let Some(tx) = &self.outbound
        {
            let _ = tx.send(ClientMessage::SetPin { pin });
        }
    }

    pub fn set_quick_item(
        &self,
        state: &mut PlayerGameState,
        db: &ContentDatabase,
        item_id: String,
        enabled: bool,
    ) {
        if !self.connected {
            state.set_quick_item(&db.game, item_id, enabled);
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::SetQuickItem { item_id, enabled });
        }
    }

    pub fn set_left_click(
        &self,
        state: &mut PlayerGameState,
        object: String,
        choice: Option<crate::protocol::LeftClick>,
    ) {
        if !self.connected {
            state.set_left_click(object, choice);
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::SetLeftClick { object, choice });
        }
    }

    pub fn bookmark(
        &self,
        state: &mut PlayerGameState,
        edit: crate::protocol::BookmarkEdit,
        here: Vec2,
    ) {
        if self.paused() {
            return;
        }
        if !self.connected {
            state.edit_bookmark(edit, here.to_array());
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Bookmark { edit });
        }
    }

    pub fn compact_game(&self, state: &mut PlayerGameState, enabled: bool) {
        if !self.connected {
            state.compact_game = enabled;
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::SetCompactGame { enabled });
        }
    }

    pub fn set_tab_hud(&self, state: &mut PlayerGameState, settings: crate::protocol::TabHud) {
        if !self.connected {
            state.tab_hud = settings;
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::SetTabHud { settings });
        }
    }

    pub fn read_unlocks(&self, state: &mut PlayerGameState, keys: Vec<String>) {
        if !self.connected {
            state.read_unlocks(&keys);
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::ReadUnlocks { keys });
        }
    }

    pub fn set_xp_hud(&self, state: &mut PlayerGameState, settings: crate::protocol::XpHud) {
        if !self.connected {
            state.xp_hud = settings;
            return;
        }
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::SetXpHud { settings });
        }
    }

    pub fn set_goal(&self, skill: Option<String>, level: u8) {
        if self.connected
            && let Some(tx) = &self.outbound
        {
            let _ = tx.send(ClientMessage::SetGoal { skill, level });
        }
    }

    pub fn toggle_run(&mut self) {
        if self.connected {
            if let Some(tx) = &self.outbound {
                let _ = tx.send(ClientMessage::ToggleRun);
            }
        } else {
            self.run.toggle();
        }
    }

    pub fn cast(&self, spell: String, repeat: bool) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Cast { spell, repeat });
        }
    }

    pub fn stop_walking(&mut self) {
        self.last_destination = None;
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::StopWalking);
        }
    }

    pub fn stop_gathering(&self) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::StopGathering);
        }
    }

    pub fn compare(&mut self, player_id: u64) {
        if let Some(tx) = &self.outbound
            && tx.send(ClientMessage::Compare { player_id }).is_ok()
        {
            self.pending_compare = Some((player_id, Instant::now()));
        }
    }
    pub fn follow(&self, player_id: Option<u64>) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Follow { player_id });
        }
    }
    pub fn teleport_to_resident(&self, id: &str) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::TeleportToResident {
                object_id: id.to_owned(),
            });
        }
    }
    pub fn teleport(&self, city: Option<&str>, point: Vec2) {
        if let Some(tx) = &self.outbound {
            let request = match city {
                Some(id) => ClientMessage::Teleport {
                    city: id.to_owned(),
                },
                None => ClientMessage::TeleportTo {
                    point: point.to_array(),
                },
            };
            let _ = tx.send(request);
        }
    }

    pub fn shop(&self, object_id: String, order: Option<crate::protocol::ShopOrder>) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Shop { object_id, order });
        }
    }
    pub fn storage(&self, object_id: String, order: crate::protocol::StorageOrder) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Storage { object_id, order });
        }
    }
    pub fn market(&self, object_id: String, order: crate::protocol::MarketOrder) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Market { object_id, order });
        }
    }
    pub fn can_mark(&self) -> bool {
        self.connected
            && self.last_mark.is_none_or(|t| {
                t.elapsed() >= Duration::from_millis(crate::protocol::RALLY_DELAY_MS)
            })
    }
    pub fn mark_ground(&mut self, point: Vec2) {
        if !self.can_mark() {
            return;
        }
        self.last_mark = Some(Instant::now());
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Rally {
                point: point.to_array(),
            });
        }
    }
    pub fn add_friend(&self, player_id: u64) {
        if let Some(outbound) = &self.outbound {
            let _ = outbound.send(ClientMessage::AddFriend { player_id });
        }
    }
    pub fn remove_friend(&self, slot: u8) {
        if let Some(outbound) = &self.outbound {
            let _ = outbound.send(ClientMessage::RemoveFriend { slot });
        }
    }
    pub fn ignore(&self, player_id: u64) {
        if let Some(outbound) = &self.outbound {
            let _ = outbound.send(ClientMessage::Ignore { player_id });
        }
    }
    pub fn unignore(&self, slot: u8) {
        if let Some(outbound) = &self.outbound {
            let _ = outbound.send(ClientMessage::Unignore { slot });
        }
    }
    pub fn private_chat(&self, mode: crate::protocol::PrivateMode) {
        if let Some(outbound) = &self.outbound {
            let _ = outbound.send(ClientMessage::SetPrivateAudience { mode });
        }
    }
    pub fn trading(&self) -> bool {
        self.swap.as_ref().is_some_and(|v| !v.incoming)
    }
    pub fn swap_action(&self, action: crate::protocol::SwapAction) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Swap { action });
        }
    }
    pub fn group(&self, action: crate::protocol::GroupAction) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Group { action });
        }
    }
    pub fn say(&self, to: Option<u64>, text: String) {
        if let Some(outbound) = &self.outbound {
            let _ = outbound.send(match to {
                Some(player_id) => ClientMessage::Whisper { player_id, text },
                None => ClientMessage::Say { text },
            });
        }
    }
    pub fn pile(&self, id: u64) -> Option<&crate::protocol::GroundItem> {
        self.ground.iter().find(|item| item.id == id)
    }

    pub fn ground_action(&self, action: crate::protocol::GroundAction) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Ground { action });
        }
    }
    pub fn move_item(&self, request: crate::protocol::SlotMove) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::MoveItem(request));
        }
    }
    pub fn set_worn(
        &self,
        state: &mut PlayerGameState,
        db: &ContentDatabase,
        item_id: String,
        worn: bool,
    ) {
        if !self.connected {
            state.set_worn(&db.game, &item_id, worn);
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::SetWorn { item_id, worn });
        }
    }
    pub fn restore_energy(
        &mut self,
        state: &mut PlayerGameState,
        db: &ContentDatabase,
        item_id: String,
    ) {
        if self.run.energy >= 100. {
            state
                .journal
                .push("Your run energy is already full.".into());
        } else if !self.connected {
            crate::actions::restore_energy(&mut self.run, state, &db.game, &item_id);
        } else if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::RestoreEnergy { item_id });
        }
    }
    pub fn eat(&self, item_id: String) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Eat { item_id });
        }
    }
    pub fn combat(&self, input: crate::protocol::CombatInput) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::Combat { input });
        }
    }
    pub fn toggle_prayer(&self) {
        if let Some(tx) = &self.outbound {
            let _ = tx.send(ClientMessage::TogglePrayer);
        }
    }
}

enum NetworkEvent {
    #[cfg(not(target_arch = "wasm32"))]
    Transport(Sender<ClientMessage>),
    Message(ServerMessage),
    Disconnected,
}

#[cfg(not(target_arch = "wasm32"))]
fn local_ticket(address: &str, name: &str) -> Option<String> {
    let server = address.parse::<std::net::SocketAddr>().ok()?;
    // The backend's world always checks tickets. Only a local backend can issue one here.
    if !server.ip().is_loopback() {
        return None;
    }
    // Prefer the backend built beside this client, else the debug build. It reads backend/.env.
    let sibling = env::current_exe().ok().map(|exe| exe.with_file_name("siamscape-backend"));
    let binary = sibling.filter(|path| path.exists()).unwrap_or_else(|| {
        concat!(env!("CARGO_MANIFEST_DIR"), "/target/debug/siamscape-backend").into()
    });
    let output = std::process::Command::new(binary)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/backend"))
        .args(["world:ticket", "--", name])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(not(target_arch = "wasm32"))]
fn start_network(mut client: ResMut<NetworkClient>) {
    let mut start = env::var("SIAMSCAPE_START").ok();
    let server_address =
        env::var("SIAMSCAPE_SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:7777".into());
    let name = env::var("SIAMSCAPE_PLAYER_NAME").unwrap_or_else(|_| "Wayfarer".into());
    let account_id = env::var("SIAMSCAPE_ACCOUNT_ID").unwrap_or_else(|_| name.clone());
    let (event_tx, event_rx) = mpsc::channel();
    client.inbound = Some(Mutex::new(event_rx));

    thread::Builder::new()
        .name("siamscape-network".into())
        .spawn(move || loop {
            let mut stream = match TcpStream::connect(&server_address) {
                Ok(stream) => stream,
                Err(error) => {
                    let _ = event_tx.send(NetworkEvent::Disconnected);
                    warn!("Could not connect to world server at {server_address}: {error}; retrying");
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };
            let _ = stream.set_nodelay(true);
            let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
            let ticket = local_ticket(&server_address, &name);
            if write_client_message(
                &mut stream,
                &ClientMessage::Join {
                    ticket,
                    name: name.clone(),
                    account_id: account_id.clone(),
                    start: start.clone(),
                },
            )
            .is_err()
            {
                thread::sleep(Duration::from_secs(1));
                continue;
            }

            let reader_stream = match stream.try_clone() {
                Ok(reader_stream) => reader_stream,
                Err(_) => { thread::sleep(Duration::from_secs(1)); continue; }
            };
            // Every TCP stream owns its command queue. A command left on the
            // previous stream must never reach a newly authenticated character.
            let (out_tx, out_rx) = mpsc::channel();
            if event_tx.send(NetworkEvent::Transport(out_tx)).is_err() {return;}
            let reader_events = event_tx.clone();
            let Ok(reader_thread) = thread::Builder::new()
                .name("siamscape-network-reader".into())
                .spawn(move || read_server_messages(reader_stream, reader_events))
            else {
                thread::sleep(Duration::from_secs(1));
                continue;
            };

            loop {
                match out_rx.recv_timeout(Duration::from_millis(50)) {
                    Ok(message) => {
                        if write_client_message(&mut stream, &message).is_err() { break; }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                        return;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                if reader_thread.is_finished() { break; }
            }
            // Finish the old reader before reconnecting, including after a failed write.
            let _ = stream.shutdown(std::net::Shutdown::Both);
            if reader_thread.join().unwrap_or(false) { start = None; }
            let _ = event_tx.send(NetworkEvent::Disconnected);
            thread::sleep(Duration::from_millis(500));
        })
        .expect("could not start network thread");
}

#[cfg(not(target_arch = "wasm32"))]
fn read_server_messages(stream: TcpStream, events: Sender<NetworkEvent>) -> bool {
    // An idle character still receives a snapshot every server tick.
    if stream
        .set_read_timeout(Some(Duration::from_secs(12)))
        .is_err()
    {
        return false;
    }
    let mut joined = false;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => match serde_json::from_str::<ServerMessage>(&line) {
                Ok(message) => {
                    joined |= matches!(message, ServerMessage::Welcome { .. });
                    let _ = events.send(NetworkEvent::Message(message));
                }
                Err(error) => warn!("Invalid world server packet: {error}"),
            },
            Err(error) => {
                warn!("World server connection ended: {error}");
                break;
            }
        }
    }
    joined
}

#[cfg(not(target_arch = "wasm32"))]
fn write_client_message(stream: &mut TcpStream, message: &ClientMessage) -> std::io::Result<()> {
    serde_json::to_writer(&mut *stream, message).map_err(std::io::Error::other)?;
    stream.write_all(b"\n")?;
    stream.flush()
}

fn send_movement(
    keys: Res<ButtonInput<KeyCode>>,
    orbit: Res<OrbitCamera>,
    target: Res<MoveTarget>,
    mut client: ResMut<NetworkClient>,
) {
    if !client.connected {
        return;
    }
    let Some(outbound) = client.outbound.clone() else {
        return;
    };
    if let Some(destination) = target.point() {
        if client.last_destination != Some(destination) {
            let _ = outbound.send(ClientMessage::MoveTo {
                destination: [destination.x, 0.0, destination.z],
            });
            client.last_destination = Some(destination);
        }
    } else {
        client.last_destination = None;
    }

    let forward = Vec2::new(-orbit.yaw.sin(), -orbit.yaw.cos());
    let right = Vec2::new(-forward.y, forward.x);
    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    if direction.length_squared() > 0.0 {
        direction = direction.normalize();
    }
    let next_input = [direction.x, direction.y];
    let changed = (next_input[0] - client.last_input[0]).abs() > 0.01
        || (next_input[1] - client.last_input[1]).abs() > 0.01;
    let keepalive = next_input[0].abs() + next_input[1].abs() > 0.01
        && client
            .last_input_sent
            .is_none_or(|last| last.elapsed() > Duration::from_millis(100));
    if changed || keepalive {
        let _ = outbound.send(ClientMessage::MoveInput {
            direction: next_input,
        });
        client.last_input = next_input;
        client.last_input_sent = Some(Instant::now());
        if next_input[0].abs() + next_input[1].abs() > 0.01 {
            client.last_destination = None;
        }
    }
}

fn end_market(
    market: Res<crate::ui::market::Market>,
    client: Res<NetworkClient>,
    mut open: Local<bool>,
) {
    if *open
        && !market.exchange_open()
        && client.connected
        && let Some(tx) = &client.outbound
    {
        let _ = tx.send(ClientMessage::CloseMarket);
    }
    *open = market.exchange_open() && client.connected;
}

fn end_dialogue(
    talk: Res<crate::ui::dialogue::Conversation>,
    client: Res<NetworkClient>,
    mut open: Local<bool>,
) {
    if *open
        && !talk.open()
        && client.connected
        && let Some(tx) = &client.outbound
    {
        let _ = tx.send(ClientMessage::EndDialogue);
    }
    *open = talk.open() && client.connected;
}

fn send_interactions(
    content: Res<ContentDatabase>,
    mut market: ResMut<crate::ui::market::Market>,
    mut command: ResMut<InteractionCommand>,
    client: Res<NetworkClient>,
) {
    if !client.connected {
        return;
    }
    let Some(outbound) = client.outbound.as_ref() else {
        return;
    };
    if let Some(target) = command.0.take() {
        if let Some(index) = content
            .game
            .interactions
            .iter()
            .position(|d| d.id == target.interaction_id && !d.shop.is_empty())
        {
            market.open_shop(target.object_id.clone(), index, true);
            client.shop(target.object_id, None);
            return;
        }
        if content
            .game
            .interactions
            .iter()
            .any(|d| d.id == target.interaction_id && d.storage)
        {
            market.open_chest(target.object_id.clone(), true);
            client.storage(target.object_id, crate::protocol::StorageOrder::Browse);
            return;
        }
        if content
            .game
            .interactions
            .iter()
            .any(|d| d.id == target.interaction_id && d.market)
        {
            market.start(target.object_id.clone());
            client.market(target.object_id, crate::protocol::MarketOrder::Browse);
            return;
        }
        let _ = outbound.send(ClientMessage::Interact {
            repeat: target.batch != crate::actions::Batch::Once,
            rounds: match target.batch {
                crate::actions::Batch::Exact(n) => Some(n),
                _ => None,
            },
            object_id: target.object_id.clone(),
            interaction_id: target.interaction_id.clone(),
        });
    }
}

fn apply_server_messages(
    mut tracking: ResMut<crate::ui::gains::Tracking>,
    mut talk: ResMut<crate::ui::dialogue::Conversation>,
    mut market: ResMut<crate::ui::market::Market>,
    mut chat: ResMut<crate::chat::Chat>,
    mut commands: Commands,
    mut client: ResMut<NetworkClient>,
    mut session: ResMut<GameSession>,
    content: Res<ContentDatabase>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut player: Query<&mut Transform, (With<Player>, Without<RemotePlayer>)>,
    mut remote_query: Query<(&mut RemotePlayer, &mut RemotePosition, &mut Name)>,
) {
    let messages = {
        let Some(inbound) = &client.inbound else {
            return;
        };
        let Ok(inbound) = inbound.lock() else { return };
        inbound.try_iter().collect::<Vec<_>>()
    };
    for event in messages {
        match event {
            NetworkEvent::Message(ServerMessage::Ground { items }) => client.ground = items,
            NetworkEvent::Message(ServerMessage::Shop { object_id, notice }) => {
                market.shop_response(object_id, notice)
            }
            NetworkEvent::Message(ServerMessage::Storage { object_id, notice }) => {
                market.storage_response(object_id, notice)
            }
            NetworkEvent::Message(ServerMessage::Sales { offers, reminder }) => {
                market.sold(&offers);
                if reminder {
                    let total: u32 = offers.iter().map(|o| o.price).sum();
                    chat.game_notice(format!("Chatuchak: Collect {total} baht in My offers."));
                } else {
                    for sale in offers {
                        let name = content
                            .game
                            .items
                            .iter()
                            .find(|i| i.id == sale.item)
                            .map_or(sale.item.as_str(), |i| i.name.as_str());
                        chat.game_notice(format!(
                            "Chatuchak: Sold {name} x{} for {} baht.",
                            sale.quantity, sale.price
                        ));
                    }
                }
            }
            NetworkEvent::Message(ServerMessage::Swap { view, notice }) => {
                if !notice.is_empty() && !view.as_ref().is_some_and(|v| v.incoming) {
                    chat.game_notice(notice);
                }
                let active = client.trading();
                client.swap = view;
                if client.trading() && !active {
                    client.reset_controls = true;
                    client.comparison = None;
                    client.pending_compare = None;
                    market.close();
                    talk.close();
                }
            }
            NetworkEvent::Message(ServerMessage::MarketUpdate { change }) => {
                market.update_lot(change)
            }
            NetworkEvent::Message(ServerMessage::Market { offers, notice }) => {
                market.receive(offers, notice)
            }
            NetworkEvent::Message(ServerMessage::Comparison {
                player_id,
                name,
                levels,
            }) => {
                if client
                    .pending_compare
                    .is_some_and(|(id, t)| id == player_id && t.elapsed().as_secs() < 3)
                {
                    client.pending_compare = None;
                    client.comparison = Some(Comparison {
                        id: player_id,
                        name,
                        levels,
                    });
                }
            }
            NetworkEvent::Message(ServerMessage::Following { leader }) => {
                client.follow_motion = leader
                    .as_ref()
                    .and_then(|_| Some(crate::motion::Motion::new(client.tick?, client.position?)));
                client.following = leader;
            }
            #[cfg(not(target_arch = "wasm32"))]
            NetworkEvent::Transport(sender) => client.outbound = Some(sender),
            NetworkEvent::Disconnected => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    client.outbound = None;
                }
                if !client.connected {
                    continue;
                }
                client.reconnecting = true;
                client.reset_controls = true;
                client.rally = None;
                client.last_mark = None;
                client.following = None;
                client.follow_motion = None;
                client.swap = None;
                client.comparison = None;
                client.pending_compare = None;
                market.close();
                talk.close();
                *chat = default();
                session.work.clear();
                session.hits.clear();
                session.actor = 0;
                client.tick = None;
                client.connected = false;
                client.position = None;
                client.npcs.clear();
                client.listeners.clear();
                client.ground.clear();
                client.traders.clear();
                client.crowd = default();
                client.gestures.clear();
                client.local_player_id = None;
                client.last_destination = None;
                client.last_input = [0.0, 0.0];
                client.last_input_sent = None;
                for (_, entity) in client.remote_players.drain() {
                    commands.entity(entity).despawn();
                }
            }
            NetworkEvent::Message(ServerMessage::JoinRejected { reason }) => {
                warn!("Join rejected: {reason}");
                if session.state.journal.last() != Some(&reason) {
                    session.state.journal.push(reason);
                }
            }
            NetworkEvent::Message(ServerMessage::Welcome { player_id, state }) => {
                client.ground.clear();
                client.traders.clear();
                client.reset_controls = true;
                client.swap = None;
                client.comparison = None;
                client.pending_compare = None;
                client.position = None;
                client.tick = None;
                client.gestures.clear();
                talk.close();
                market.close();
                session.work.clear();
                session.hits.clear();
                // A reconnect may reuse the old actor ID after a world restart.
                tracking.welcome(player_id, &state, &content.game);
                session.actor = player_id;
                client.facing = state.facing;
                client.local_player_id = Some(player_id);
                client.connected = true;
                client.last_destination = None;
                client.last_input = [0.0, 0.0];
                client.last_input_sent = None;
                apply_game_state(&mut session, state);
                info!("Connected to world server as player {player_id}");
                chat.welcome(&session.state);
            }
            NetworkEvent::Message(ServerMessage::PlayerState { player_id, state }) => {
                if Some(player_id) == client.local_player_id {
                    // Keep reward boundaries even when several updates arrive in one frame.
                    tracking.receive(player_id, &state, &content.game);
                    apply_game_state(&mut session, state);
                }
            }
            NetworkEvent::Message(ServerMessage::Snapshot {
                players,
                work,
                hits,
                npcs,
                tick,
            }) => {
                if let Some(last) = client.tick
                    && let Some(trial) = &mut session.state.trial
                {
                    let elapsed = tick
                        .saturating_sub(last)
                        .saturating_mul(u64::from(crate::protocol::TICK_MS))
                        .min(u32::MAX as u64) as u32;
                    trial.elapsed_ms = trial.elapsed_ms.saturating_add(elapsed);
                }
                client.tick = Some(tick);
                client.npcs = npcs;
                session.work = work;
                session.hits = hits;
                sync_players(
                    &mut commands,
                    &mut client,
                    &content,
                    &asset_server,
                    &mut meshes,
                    &mut materials,
                    &mut player,
                    &mut remote_query,
                    players,
                    tick,
                );
            }
            NetworkEvent::Message(ServerMessage::Rally {
                player_id,
                player_name,
                point,
            }) => {
                client.rally = Some(Rally {
                    owner: player_id,
                    caption: if Some(player_id) == client.local_player_id {
                        "You marked here".into()
                    } else {
                        format!("{player_name} marked here")
                    },
                    point: Vec2::from_array(point),
                    sent: Instant::now(),
                });
            }
            NetworkEvent::Message(ServerMessage::FriendPresence { online }) => {
                chat.online_friends = online.into_iter().collect();
            }
            NetworkEvent::Message(ServerMessage::IgnoreNotice { ignored, text }) => {
                if client
                    .rally
                    .as_ref()
                    .is_some_and(|marker| Some(marker.owner) == ignored)
                {
                    client.rally = None;
                }
                chat.ignore_notice(ignored, text);
            }
            NetworkEvent::Message(ServerMessage::GroupState {
                revision,
                members,
                invitation,
                text,
            }) => {
                chat.group_state(revision, members, invitation, text);
            }
            NetworkEvent::Message(ServerMessage::GroupLive {
                revision,
                player_id,
                position,
            }) => {
                chat.group_live(revision, player_id, position, player_id == session.actor);
            }
            NetworkEvent::Message(ServerMessage::GroupSpot {
                revision,
                player_id,
                position,
            }) => {
                let city =
                    crate::chart::search::nearest_city(&content.world, Vec2::from_array(position));
                chat.group_place(
                    revision,
                    player_id,
                    crate::chat::Destination::Spot {
                        sender: player_id,
                        point: position,
                    },
                    "Meeting spot",
                    city,
                    player_id == session.actor,
                );
            }
            NetworkEvent::Message(ServerMessage::GroupPlace {
                revision,
                player_id,
                object_id,
            }) => {
                if let Some((i, object)) = content
                    .world
                    .objects
                    .iter()
                    .enumerate()
                    .find(|(_, o)| o.id == object_id && o.interaction.is_some())
                {
                    let [x, _, z] = object.position;
                    let city = crate::chart::search::nearest_city(&content.world, Vec2::new(x, z));
                    chat.group_place(
                        revision,
                        player_id,
                        crate::chat::Destination::Object(i),
                        &object.name,
                        city,
                        player_id == session.actor,
                    );
                }
            }
            NetworkEvent::Message(ServerMessage::GroupChat {
                player_id,
                player_name,
                text,
            }) => {
                chat.group_line(
                    player_id,
                    player_name,
                    text,
                    client.local_player_id == Some(player_id),
                );
            }
            NetworkEvent::Message(ServerMessage::Whisper {
                peer_id,
                peer_name,
                outgoing,
                text,
            }) => {
                chat.whisper(peer_id, peer_name, outgoing, text);
            }
            NetworkEvent::Message(ServerMessage::WhisperUnavailable { peer_id }) => {
                chat.unavailable(peer_id)
            }
            NetworkEvent::Message(ServerMessage::Speech {
                player_id,
                player_name,
                text,
            }) => {
                chat.receive(
                    &mut commands,
                    player_id,
                    &player_name,
                    &text,
                    client.local_player_id == Some(player_id),
                );
            }
        }
    }
}

// Run between network delivery and gameplay, including when a background tab
// receives disconnect, welcome and the first snapshot in a single frame.
fn reset_controls(
    mut client: ResMut<NetworkClient>,
    mut commands: Commands,
    mut target: ResMut<MoveTarget>,
    mut pending: ResMut<crate::game::PendingInteraction>,
    mut interaction: ResMut<InteractionCommand>,
    mut route: ResMut<crate::navigation::Route>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut menu: ResMut<crate::pointer::Menu>,
    mut selection: ResMut<crate::ui::pack::Selection>,
    mut pack: ResMut<crate::ui::pack::View>,
    mut feedback: ResMut<crate::cursor::Feedback>,
) {
    if !client.reset_controls && !client.paused() {
        return;
    }
    keys.reset_all();
    mouse.reset_all();
    if !client.reset_controls {
        return;
    }
    client.reset_controls = false;
    target.set(None);
    pending.0 = None;
    interaction.0 = None;
    *route = default();
    menu.close(&mut commands);
    selection.0 = None;
    pack.cancel_drag();
    *feedback = default();
}

fn apply_game_state(session: &mut GameSession, mut state: PlayerGameState) {
    // A manually edited local save can contain invalid key indices.
    if !state.tab_hud.valid() {
        state.tab_hud.digits = crate::protocol::TabHud::default().digits;
    }
    session.state = state;
}

fn sync_players(
    commands: &mut Commands,
    client: &mut NetworkClient,
    content: &ContentDatabase,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    player: &mut Query<&mut Transform, (With<Player>, Without<RemotePlayer>)>,
    remote_query: &mut Query<(&mut RemotePlayer, &mut RemotePosition, &mut Name)>,
    snapshots: Vec<PlayerSnapshot>,
    tick: u64,
) {
    let local_id = client.local_player_id;
    let mut remote_positions = HashMap::new();
    let mut present = HashSet::new();
    client.gestures.clear();
    client.listeners.clear();
    client.traders.clear();
    for mut snapshot in snapshots {
        if snapshot.can_trade {
            client.traders.insert(snapshot.id);
        }
        if let Some(npc) = snapshot.talking_to.take() {
            // Stable even when packet order changes or multiple visitors stop.
            let visitor = (snapshot.id, Vec3::from_array(snapshot.position).xz());
            let current = client.listeners.entry(npc).or_insert(visitor);
            if visitor.0 < current.0 {
                *current = visitor;
            }
        }
        if let Some(g) = snapshot.gesture {
            client.gestures.insert(snapshot.id, g);
        }
        if Some(snapshot.id) == local_id {
            if client.character_name != snapshot.name {
                client.character_name.clone_from(&snapshot.name);
            }
            client.facing = snapshot.facing;
            client.run = snapshot.run;
            if let Ok(mut local) = player.single_mut() {
                let authoritative = Vec3::from_array(snapshot.position);
                if client.rally.as_ref().is_some_and(|r| {
                    r.sent.elapsed() >= Duration::from_millis(crate::protocol::RALLY_DURATION_MS)
                        || r.point.distance(authoritative.xz()) > 2. * crate::protocol::CHAT_RANGE
                }) {
                    client.rally = None;
                }
                // Do not stream every chunk on the line between two cities.
                if client
                    .position
                    .is_none_or(|last| last.distance_squared(authoritative) > 2.25)
                {
                    local.translation = authoritative;
                }
                if client.position.is_none() {
                    client.reconnecting = false;
                    client.reset_controls = true;
                }
                client.position = Some(authoritative);
                if client.following.is_some() {
                    client
                        .follow_motion
                        .get_or_insert_with(|| crate::motion::Motion::new(tick, authoritative))
                        .push(tick, authoritative);
                } else {
                    local.translation.x = local.translation.x * 0.72 + authoritative.x * 0.28;
                    local.translation.z = local.translation.z * 0.72 + authoritative.z * 0.28;
                }
            }
        } else {
            present.insert(snapshot.id);
            remote_positions.insert(snapshot.id, snapshot);
        }
    }

    // Distant players remain online without allocating character rigs or labels.
    if let Some(here) = client.position {
        if let Some(other) = &client.comparison
            && !remote_positions.get(&other.id).is_some_and(|p| {
                Vec3::from_array(p.position).xz().distance(here.xz())
                    <= crate::protocol::FOLLOW_RANGE
            })
        {
            client.comparison = None;
        }
        remote_positions.retain(|id, p| {
            let near = Vec3::from_array(p.position).distance_squared(here) < 90. * 90.;
            if !near {
                present.remove(id);
            }
            near
        });
        client.crowd.update(
            &content.world,
            tick,
            here,
            remote_positions
                .iter()
                .map(|(&id, p)| (id, Vec3::from_array(p.position))),
        );
    }
    for (mut remote, mut target, mut name) in remote_query.iter_mut() {
        if let Some(p) = remote_positions.get(&remote.id) {
            remote.facing = p.facing;
            remote.running = p.run.enabled;
            if remote.outfit != p.outfit {
                remote.outfit.clone_from(&p.outfit);
            }
            if remote.worn != p.worn {
                remote.worn.clone_from(&p.worn);
            }
            if name.as_str() != p.name {
                *name = Name::new(p.name.clone());
            }
            remote.position = Vec3::from_array(p.position);
            target
                .0
                .push(tick, client.crowd.display(p.id, remote.position));
        }
    }
    for (id, p) in &remote_positions {
        if client.remote_players.contains_key(id) {
            continue;
        }
        let entity = commands
            .spawn((
                Transform::from_translation(Vec3::from_array(p.position))
                    .with_rotation(Quat::from_rotation_y(f32::from(p.facing).to_radians())),
                RemotePlayer {
                    position: Vec3::from_array(p.position),
                    id: *id,
                    outfit: p.outfit.clone(),
                    running: p.run.enabled,
                    facing: p.facing,
                    worn: p.worn.clone(),
                },
                RemotePosition(crate::motion::Motion::new(
                    tick,
                    Vec3::from_array(p.position),
                )),
                Name::new(p.name.clone()),
            ))
            .id();
        if let Some(prefab) = crate::character::outfit_prefab(content, p.outfit.as_deref()) {
            spawn_prefab_visual(commands, meshes, materials, asset_server, entity, prefab);
        }
        crate::chat::nameplate(commands, entity, *id, &p.name);
        client.remote_players.insert(*id, entity);
    }
    let departed = client
        .remote_players
        .keys()
        .filter(|id| !present.contains(id))
        .copied()
        .collect::<Vec<_>>();
    for id in departed {
        if let Some(entity) = client.remote_players.remove(&id) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Resource)]
struct BrowserTransport {
    outgoing: Mutex<Receiver<ClientMessage>>,
    incoming: Sender<NetworkEvent>,
}

#[cfg(target_arch = "wasm32")]
fn start_network(mut client: ResMut<NetworkClient>, mut commands: Commands) {
    let (tx, rx) = mpsc::channel();
    let (events, inbox) = mpsc::channel();
    client.outbound = Some(tx);
    client.inbound = Some(Mutex::new(inbox));
    commands.insert_resource(BrowserTransport {
        outgoing: Mutex::new(rx),
        incoming: events,
    });
}

#[cfg(target_arch = "wasm32")]
fn receive_browser(transport: Res<BrowserTransport>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        fn siamRead() -> Option<String>;
    }
    let mut changed_session = false;
    while let Some(packet) = siamRead() {
        let event = if packet.is_empty() {
            NetworkEvent::Disconnected
        } else if let Ok(message) = serde_json::from_str(&packet) {
            NetworkEvent::Message(message)
        } else {
            continue;
        };
        changed_session |= matches!(
            event,
            NetworkEvent::Disconnected | NetworkEvent::Message(ServerMessage::Welcome { .. })
        );
        let _ = transport.incoming.send(event);
    }
    // Drop any outstanding commands before controls reset for a new login.
    if changed_session {
        transport.outgoing.lock().unwrap().try_iter().for_each(drop);
    }
}

// The browser owns the socket on this thread. Flush after gameplay and UI
// systems have queued their commands, before yielding to the next frame.
#[cfg(target_arch = "wasm32")]
fn flush_browser(transport: Res<BrowserTransport>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        fn siamSend(packet: &str);
    }
    for msg in transport.outgoing.lock().unwrap().try_iter() {
        if let Ok(packet) = serde_json::to_string(&msg) {
            siamSend(&packet);
        }
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;

    #[test]
    fn remote_pose_advances_between_packets_and_snaps_on_teleport() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .add_systems(Update, move_remotes);
        let mut trail = crate::motion::Motion::new(1, Vec3::ZERO);
        trail.push(2, Vec3::X);
        trail.advance(0.075);
        let actor = app
            .world_mut()
            .spawn((Transform::IDENTITY, RemotePosition(trail)))
            .id();
        let sample = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            app.update();
            app.world().get::<Transform>(actor).unwrap().translation.x
        };
        let first = sample(&mut app);
        let next = sample(&mut app);
        assert!(first > 0. && next > first && next < 1.);
        app.world_mut()
            .get_mut::<RemotePosition>(actor)
            .unwrap()
            .0
            .push(3, Vec3::X * 20.);
        assert_eq!(sample(&mut app), 20.);
    }
}
