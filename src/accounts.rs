// Laravel owns the schema and issues tickets. Only the world writes progress.
use crate::protocol::PlayerGameState;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, path::PathBuf, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub enum Store {
    Local(PathBuf, HashMap<String, PlayerGameState>),
    Accounts(Connection),
}

pub struct Character {
    pub id: String,
    pub name: String,
    pub state: PlayerGameState,
}

impl Store {
    pub fn open(db: Option<PathBuf>, file: PathBuf) -> Result<Self> {
        if let Some(path) = db {
            let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            db.busy_timeout(Duration::from_millis(1500))?;
            db.prepare("SELECT id, name, progress FROM characters LIMIT 0")?;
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
                state: states.get(&id).cloned().unwrap_or_default(),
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
                let (name, progress): (String, Option<String>) = db.query_row(
                    "SELECT name, progress FROM characters WHERE id=?",
                    [id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                let state = progress
                    .as_deref()
                    .map(serde_json::from_str)
                    .transpose()?
                    .unwrap_or_default();
                Ok(Some(Character {
                    id: id.to_string(),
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
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                states.insert(id.to_owned(), state.clone());
                let temp = path.with_extension("tmp");
                fs::write(&temp, serde_json::to_vec_pretty(states)?)?;
                fs::rename(temp, path)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
