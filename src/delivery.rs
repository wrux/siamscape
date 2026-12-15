//! Ordered delivery for one connection. No socket writes on the simulation thread.
use crate::protocol::ServerMessage;
use std::{
    io::{self, Write},
    net::{Shutdown, TcpStream},
    sync::{
        Arc,
        mpsc::{self, SyncSender},
    },
    thread,
};

// Keep at most half a second of updates. A client that falls further behind
// must reconnect and get a fresh welcome rather than miss a private update.
const QUEUE_TICKS: usize = 10;

pub struct Outbox(SyncSender<Frame>);

struct Frame {
    snapshot: Option<Arc<Vec<u8>>>,
    messages: Vec<ServerMessage>,
}

pub fn snapshot(message: &ServerMessage) -> io::Result<Arc<Vec<u8>>> {
    let mut encoded = serde_json::to_vec(message)?;
    encoded.push(b'\n');
    Ok(Arc::new(encoded))
}

impl Frame {
    fn write(self, stream: &mut impl Write, scratch: &mut Vec<u8>) -> io::Result<()> {
        if let Some(bytes) = self.snapshot {
            stream.write_all(&bytes)?;
        }
        scratch.clear();
        for message in self.messages {
            serde_json::to_writer(&mut *scratch, &message)?;
            scratch.push(b'\n');
        }
        if !scratch.is_empty() {
            stream.write_all(scratch)?;
        }
        Ok(())
    }
}

impl Outbox {
    pub fn spawn(id: u64, mut stream: TcpStream) -> io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel::<Frame>(QUEUE_TICKS);
        thread::Builder::new()
            .name(format!("writer-{id}"))
            .spawn(move || {
                let mut scratch = Vec::new();
                for frame in rx {
                    if let Err(error) = frame.write(&mut stream, &mut scratch) {
                        eprintln!("Player {id} write failed: {error}");
                        break;
                    }
                }
                // Wake the reader even if the peer is still holding the socket open.
                let _ = stream.shutdown(Shutdown::Both);
            })?;
        Ok(Self(tx))
    }

    pub fn handshake(&self, message: ServerMessage) -> bool {
        self.0
            .try_send(Frame {
                snapshot: None,
                messages: vec![message],
            })
            .is_ok()
    }

    pub fn publish(&self, snapshot: &Arc<Vec<u8>>, messages: Vec<ServerMessage>) -> bool {
        self.0
            .try_send(Frame {
                snapshot: Some(Arc::clone(snapshot)),
                messages,
            })
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::PlayerGameState;
    use std::collections::HashMap;

    fn world() -> Arc<Vec<u8>> {
        snapshot(&ServerMessage::Snapshot {
            tick: 13,
            npcs: HashMap::new(),
            work: vec![],
            hits: vec![],
            players: vec![],
        })
        .unwrap()
    }

    #[test]
    fn handshake_then_shared_snapshot_then_private_messages() {
        let (tx, rx) = mpsc::sync_channel(2);
        let sender = Outbox(tx);
        assert!(sender.handshake(ServerMessage::Welcome {
            player_id: 2,
            state: PlayerGameState::default()
        }));
        let shared = world();
        assert!(sender.publish(
            &shared,
            vec![
                ServerMessage::PlayerState {
                    player_id: 2,
                    state: PlayerGameState::default()
                },
                ServerMessage::Speech {
                    player_id: 1,
                    player_name: "Mali".into(),
                    text: "Hello\nthere".into()
                },
            ]
        ));
        let mut bytes = vec![];
        let mut scratch = vec![];
        rx.recv().unwrap().write(&mut bytes, &mut scratch).unwrap();
        let frame = rx.recv().unwrap();
        assert!(Arc::ptr_eq(frame.snapshot.as_ref().unwrap(), &shared));
        frame.write(&mut bytes, &mut scratch).unwrap();
        assert_eq!(bytes.last(), Some(&b'\n'));
        let packets: Vec<ServerMessage> = std::str::from_utf8(&bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(matches!(
            packets.as_slice(),
            [
                ServerMessage::Welcome { player_id: 2, .. },
                ServerMessage::Snapshot { tick: 13, .. },
                ServerMessage::PlayerState { player_id: 2, .. },
                ServerMessage::Speech { player_id: 1, .. }
            ]
        ));
    }

    #[test]
    fn full_or_closed_queue_does_not_block_other_players() {
        let (tx, rx) = mpsc::sync_channel(QUEUE_TICKS);
        let slow = Outbox(tx);
        let shared = world();
        for _ in 0..QUEUE_TICKS {
            assert!(slow.publish(&shared, vec![]));
        }
        assert!(!slow.publish(&shared, vec![]));
        let (tx, other) = mpsc::sync_channel(1);
        assert!(Outbox(tx).publish(&shared, vec![]));
        assert!(other.try_recv().is_ok());
        drop(rx);
        assert!(!slow.publish(&shared, vec![]));
    }
}
