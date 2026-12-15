// Laravel owns the schema and issues tickets. Only the world writes progress.
use crate::protocol::PlayerGameState;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, path::PathBuf, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
// Flattening keeps development saves compatible with the original JSON and
// the Laravel importer. Position checkpoints never replace game progress.
#[derive(Default, Serialize, Deserialize)]
pub struct LocalCharacter {
    #[serde(flatten)]
    state: PlayerGameState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    position: Option<[f32; 2]>,
}

pub enum Store {
    Local(PathBuf, HashMap<String, LocalCharacter>),
    Accounts(Connection),
}

pub struct Character {
    pub id: String,
    pub name: String,
    pub state: PlayerGameState,
    pub position: Option<[f32; 2]>,
}

impl Store {
    pub fn open(db: Option<PathBuf>, file: PathBuf) -> Result<Self> {
        if let Some(path) = db {
            let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            db.busy_timeout(Duration::from_millis(1500))?;
            db.prepare("SELECT id, name, progress, last_x, last_z FROM characters LIMIT 0")?;
            db.prepare("SELECT digest FROM world_tickets LIMIT 0")?;
            Ok(Self::Accounts(db))
        } else {
            let states = if file.exists() {
                serde_json::from_slice(&fs::read(&file)?)?
            } else {
                HashMap::new()
            };
            Ok(Self::Local(file, states))
        }
    }

    pub fn join(
        &mut self,
        ticket: Option<String>,
        name: String,
        id: String,
    ) -> Result<Option<Character>> {
        match self {
            Self::Local(_, states) => Ok(Some(Character {
                state: states.get(&id).map(|v| v.state.clone()).unwrap_or_default(),
                position: states.get(&id).and_then(|v| v.position),
                name,
                id,
            })),
            Self::Accounts(db) => {
                let Some(ticket) =
                    ticket.filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
                else {
                    return Ok(None);
                };
                let digest = Sha256::digest(ticket.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                // The DELETE claims a ticket once even across simultaneous connections.
                let id: Option<i64> = db.query_row(
                    "DELETE FROM world_tickets WHERE digest=? AND expires_at>unixepoch() RETURNING character_id",
                    [digest],
                    |row| row.get(0),
                ).optional()?;
                let Some(id) = id else { return Ok(None) };
                let (name, progress, x, z): (String, Option<String>, Option<f32>, Option<f32>) = db
                    .query_row(
                        "SELECT name, progress, last_x, last_z FROM characters WHERE id=?",
                        [id],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                    )?;
                let state = progress
                    .as_deref()
                    .map(serde_json::from_str)
                    .transpose()?
                    .unwrap_or_default();
                Ok(Some(Character {
                    id: id.to_string(),
                    position: x.zip(z).map(|(x, z)| [x, z]),
                    name,
                    state,
                }))
            }
        }
    }
    pub fn save(&mut self, id: &str, state: &PlayerGameState) -> Result<()> {
        match self {
            Self::Accounts(db) => {
                let rows = db.execute(
                    "UPDATE characters SET progress=?,updated_at=CURRENT_TIMESTAMP WHERE id=?",
                    params![serde_json::to_string(state)?, id],
                )?;
                if rows != 1 {
                    return Err("Character missing".into());
                }
            }
            Self::Local(path, states) => {
                states.entry(id.to_owned()).or_default().state = state.clone();
                save_local(path, states)?;
            }
        }
        Ok(())
    }

    pub fn save_positions(&mut self, positions: &[(String, [f32; 2])]) -> Result<()> {
        if positions.is_empty() {
            return Ok(());
        }
        match self {
            Self::Accounts(db) => {
                let tx = db.transaction()?;
                {
                    let mut stmt =
                        tx.prepare_cached("UPDATE characters SET last_x=?, last_z=? WHERE id=?")?;
                    for (id, [x, z]) in positions {
                        if stmt.execute(params![x, z, id])? != 1 {
                            return Err("Character missing".into());
                        }
                    }
                }
                tx.commit()?;
            }
            Self::Local(path, states) => {
                for (id, position) in positions {
                    states.entry(id.clone()).or_default().position = Some(*position);
                }
                save_local(path, states)?;
            }
        }
        Ok(())
    }
}

fn save_local(path: &std::path::Path, states: &HashMap<String, LocalCharacter>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(states)?)?;
    fs::rename(temp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_json_keeps_progress_and_location_across_independent_saves() {
        let path = std::env::temp_dir().join(format!(
            "siam-legacy-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut legacy = PlayerGameState::default();
        legacy.inventory.insert("ingot".into(), 3);
        fs::write(
            &path,
            serde_json::to_vec(&HashMap::from([("mali", &legacy)])).unwrap(),
        )
        .unwrap();
        let open = || Store::open(None, path.clone()).unwrap();
        let load = |store: &mut Store| {
            store
                .join(None, "Mali".into(), "mali".into())
                .unwrap()
                .unwrap()
        };
        let mut store = open();
        assert_eq!(load(&mut store).position, None);
        store
            .save_positions(&[("mali".into(), [35.25, 0.])])
            .unwrap();
        let mut store = open();
        let mut player = load(&mut store);
        assert_eq!(player.state.inventory["ingot"], 3);
        player.state.inventory.insert("ingot".into(), 2);
        store.save("mali", &player.state).unwrap();
        let restored = load(&mut open());
        assert_eq!(restored.position, Some([35.25, 0.]));
        assert_eq!(restored.state.inventory["ingot"], 2);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn position_batch_is_atomic_and_leaves_progress_alone() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE characters (id INTEGER PRIMARY KEY, progress TEXT, last_x REAL, last_z REAL);
            INSERT INTO characters VALUES (7,'old',NULL,NULL),(8,NULL,NULL,NULL);").unwrap();
        let mut store = Store::Accounts(db);
        let point = ("7".to_string(), [1., 2.]);
        assert!(
            store
                .save_positions(&[point.clone(), ("99".into(), [3., 4.])])
                .is_err()
        );
        let Store::Accounts(db) = &store else {
            unreachable!()
        };
        assert_eq!(
            db.query_row("SELECT last_x FROM characters WHERE id=7", [], |r| r
                .get::<_, Option<f32>>(0))
                .unwrap(),
            None
        );
        store
            .save_positions(&[point, ("8".into(), [3., 4.])])
            .unwrap();
        let Store::Accounts(db) = &store else {
            unreachable!()
        };
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM characters WHERE
            (id=7 AND progress='old' AND last_x=1 AND last_z=2) OR
            (id=8 AND progress IS NULL AND last_x=3 AND last_z=4)",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            2
        );
    }

    #[test]
    fn expired_ticket_cannot_load_an_existing_character() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE characters (id INTEGER PRIMARY KEY, name TEXT, progress TEXT);
                          INSERT INTO characters VALUES(7,'Dao',NULL);
                          CREATE TABLE world_tickets(digest TEXT PRIMARY KEY,character_id INTEGER,expires_at INTEGER);").unwrap();
        let ticket = "f".repeat(64);
        let digest = Sha256::digest(ticket.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        db.execute(
            "INSERT INTO world_tickets VALUES(?,7,unixepoch()-1)",
            [digest],
        )
        .unwrap();
        let mut store = Store::Accounts(db);
        assert!(
            store
                .join(Some(ticket), "Dao".into(), "7".into())
                .unwrap()
                .is_none()
        );
    }
}
