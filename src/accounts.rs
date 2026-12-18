// The Laravel Rust backend owns the schema and issues tickets. Only the world writes progress.
use crate::protocol::{PlayerGameState, Run};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, path::PathBuf, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Rest {
    energy: f32,
    saved_ms: i64,
}

impl Rest {
    fn resume(self, state: &PlayerGameState, now: i64) -> Run {
        let mut run = Run {
            enabled: state.run_enabled && self.energy > 0.,
            energy: self.energy.clamp(0., 100.),
        };
        let elapsed = now.saturating_sub(self.saved_ms).max(0) as f32 / 1000.;
        run.update(elapsed, false, state);
        run
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Checkpoint {
    pub position: [f32; 2],
    pub energy: f32,
}

// Flattening keeps development saves compatible with the original JSON and
// the backend's world:import command. Position checkpoints never replace game progress.
#[derive(Default, Serialize, Deserialize)]
pub struct LocalCharacter {
    #[serde(flatten)]
    state: PlayerGameState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    position: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rest: Option<Rest>,
}

/// One line of a character's hiscores: a skill, or `overall` for total level.
#[derive(Debug, PartialEq)]
pub struct Standing {
    pub skill: String,
    pub level: u32,
    pub xp: u64,
}

pub const OVERALL: &str = "overall";

/// Every character gets an overall line, so the rollup can tell who has been counted.
pub fn standings(skills: &[String], skill_xp: &HashMap<String, u64>) -> Vec<Standing> {
    let mut overall = Standing {
        skill: OVERALL.into(),
        level: 0,
        xp: 0,
    };
    let mut lines = vec![];
    for skill in skills {
        let xp = skill_xp.get(skill).copied().unwrap_or(0);
        let level = u32::from(crate::actions::level_progress(xp).0);
        overall.level += level;
        overall.xp += xp;
        if xp > 0 {
            lines.push(Standing {
                skill: skill.clone(),
                level,
                xp,
            });
        }
    }
    lines.push(overall);
    lines
}

pub enum Store {
    Local(PathBuf, HashMap<String, LocalCharacter>),
    Accounts(Connection),
}

pub struct Character {
    pub session: Option<String>,
    pub id: String,
    pub name: String,
    pub state: PlayerGameState,
    pub position: Option<[f32; 2]>,
    pub run: Run,
}

impl Store {
    pub fn open(db: Option<PathBuf>, file: PathBuf) -> Result<Self> {
        if let Some(path) = db {
            let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            db.busy_timeout(Duration::from_millis(1500))?;
            db.prepare("SELECT id, name, progress, last_x, last_z, run_energy, energy_saved_ms FROM characters LIMIT 0")?;
            db.prepare("SELECT session_digest FROM world_tickets LIMIT 0")?;
            db.prepare("SELECT character_id, skill, level, xp FROM hiscores LIMIT 0")?;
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
                session: None,
                state: states.get(&id).map(|v| v.state.clone()).unwrap_or_default(),
                run: states
                    .get(&id)
                    .and_then(|v| v.rest.map(|r| r.resume(&v.state, now_ms())))
                    .unwrap_or_default(),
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
                let claim: Option<(i64,Option<String>)> = db.query_row(
                    "DELETE FROM world_tickets WHERE digest=? AND expires_at>unixepoch()
                    AND (session_digest IS NULL OR session_digest IN (SELECT digest FROM game_sessions WHERE expires_at>unixepoch()))
                    RETURNING character_id,session_digest",
                    [digest],
                    |row| Ok((row.get(0)?,row.get(1)?)),
                ).optional()?;
                let Some((id, session)) = claim else {
                    return Ok(None);
                };
                let (name, progress, position, rest) = db.query_row(
                    "SELECT name, progress, last_x, last_z, run_energy, energy_saved_ms
                         FROM characters WHERE id=?",
                    [id],
                    |row| {
                        let x: Option<f32> = row.get(2)?;
                        let energy: Option<f32> = row.get(4)?;
                        let position = x.zip(row.get(3)?).map(|(x, z)| [x, z]);
                        let rest = energy
                            .zip(row.get(5)?)
                            .map(|(energy, saved_ms)| Rest { energy, saved_ms });
                        Ok((
                            row.get(0)?,
                            row.get::<_, Option<String>>(1)?,
                            position,
                            rest,
                        ))
                    },
                )?;
                let state = progress
                    .as_deref()
                    .map(serde_json::from_str)
                    .transpose()?
                    .unwrap_or_default();
                Ok(Some(Character {
                    session,
                    id: id.to_string(),
                    position,
                    run: rest.map(|r| r.resume(&state, now_ms())).unwrap_or_default(),
                    name,
                    state,
                }))
            }
        }
    }
    pub fn session_valid(&self, digest: &str) -> Result<bool> {
        let Self::Accounts(db) = self else {
            return Ok(false);
        };
        Ok(db.prepare_cached("SELECT EXISTS(SELECT 1 FROM game_sessions WHERE digest=? AND expires_at>unixepoch())")?
            .query_row([digest], |row| row.get(0))?)
    }

    pub fn save(
        &mut self,
        id: &str,
        state: &PlayerGameState,
        checkpoint: Checkpoint,
    ) -> Result<()> {
        self.save_progress(&[(id, state, checkpoint)])
    }

    // One transaction or file replacement per simulation step. Each entry
    // borrows the final character state, including any earlier rewards this tick.
    pub fn save_progress(
        &mut self,
        changes: &[(&str, &PlayerGameState, Checkpoint)],
    ) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        let saved_ms = now_ms();
        match self {
            Self::Accounts(db) => {
                let tx = db.transaction()?;
                {
                    let mut write = tx.prepare_cached(
                        "UPDATE characters SET progress=?,run_energy=?,energy_saved_ms=?,last_x=?,last_z=?,updated_at=CURRENT_TIMESTAMP WHERE id=?"
                    )?;
                    for &(id, state, checkpoint) in changes {
                        let [x, z] = checkpoint.position;
                        if write.execute(params![
                            serde_json::to_string(state)?,
                            checkpoint.energy,
                            saved_ms,
                            x,
                            z,
                            id
                        ])? != 1
                        {
                            return Err("Character missing".into());
                        }
                    }
                }
                tx.commit()?;
            }
            Self::Local(path, states) => {
                for &(id, state, checkpoint) in changes {
                    let entry = states.entry(id.to_owned()).or_default();
                    entry.state = state.clone();
                    entry.position = Some(checkpoint.position);
                    entry.rest = Some(Rest {
                        energy: checkpoint.energy,
                        saved_ms,
                    });
                }
                save_local(path, states)?;
            }
        }
        Ok(())
    }

    // The website reads hiscores from this rollup instead of parsing every character's
    // progress. Test and native-profile characters are never ranked.
    pub fn roll_up(&mut self, id: &str, standings: &[Standing]) -> Result<()> {
        let Self::Accounts(db) = self else {
            return Ok(());
        };
        let tx = db.transaction()?;
        tx.prepare_cached("DELETE FROM hiscores WHERE character_id=?")?
            .execute([id])?;
        {
            let mut write = tx.prepare_cached(
                "INSERT INTO hiscores(character_id,skill,level,xp,recorded_at)
                 SELECT id,?,?,?,unixepoch() FROM characters
                 WHERE id=? AND owner_hash NOT LIKE 'demo:%' AND owner_hash<>'local-native'",
            )?;
            for line in standings {
                write.execute(params![line.skill, line.level, line.xp as i64, id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Rolls up saved characters that have no hiscores yet, or everyone, and
    /// returns how many were counted.
    pub fn roll_up_saved(&mut self, skills: &[String], everyone: bool) -> Result<usize> {
        let Self::Accounts(db) = self else {
            return Ok(0);
        };
        let saved: Vec<(i64, String)> = db
            .prepare(
                "SELECT id, progress FROM characters WHERE progress IS NOT NULL
                 AND (?1 OR id NOT IN (SELECT character_id FROM hiscores))
                 AND owner_hash NOT LIKE 'demo:%' AND owner_hash<>'local-native'",
            )?
            .query_map([everyone], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        // Old saves can lack newer fields, and only XP matters here.
        #[derive(Deserialize)]
        struct Progress {
            #[serde(default)]
            skill_xp: HashMap<String, u64>,
        }
        let mut counted = 0;
        for (id, progress) in saved {
            match serde_json::from_str::<Progress>(&progress) {
                Ok(saved) => {
                    self.roll_up(&id.to_string(), &standings(skills, &saved.skill_xp))?;
                    counted += 1;
                }
                Err(err) => eprintln!("Hiscores skipped character {id}: {err}"),
            }
        }
        Ok(counted)
    }

    pub fn save_checkpoints(&mut self, positions: &[(String, Checkpoint)]) -> Result<()> {
        let saved_ms = now_ms();
        if positions.is_empty() {
            return Ok(());
        }
        match self {
            Self::Accounts(db) => {
                let tx = db.transaction()?;
                {
                    let mut stmt = tx.prepare_cached(
                        "UPDATE characters SET last_x=?, last_z=?, run_energy=?, energy_saved_ms=? WHERE id=?"
                    )?;
                    for (id, checkpoint) in positions {
                        let [x, z] = checkpoint.position;
                        if stmt.execute(params![x, z, checkpoint.energy, saved_ms, id])? != 1 {
                            return Err("Character missing".into());
                        }
                    }
                }
                tx.commit()?;
            }
            Self::Local(path, states) => {
                for (id, checkpoint) in positions {
                    let entry = states.entry(id.clone()).or_default();
                    entry.position = Some(checkpoint.position);
                    entry.rest = Some(Rest {
                        energy: checkpoint.energy,
                        saved_ms,
                    });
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
    fn checkpoint(position: [f32; 2]) -> Checkpoint {
        Checkpoint {
            position,
            energy: 23.5,
        }
    }
    #[test]
    fn rest_uses_footwork_and_clamps_elapsed_time() {
        let mut state = PlayerGameState::default();
        let rest = Rest {
            energy: 23.5,
            saved_ms: 10000,
        };
        assert_eq!(rest.resume(&state, 9000).energy, 23.5);
        assert_eq!(rest.resume(&state, 11500).energy, 26.5);
        state.skill_xp.insert("agility".into(), 13_034_431);
        assert_eq!(rest.resume(&state, 11500).energy, 29.5);
        assert_eq!(rest.resume(&state, i64::MAX).energy, 100.);
    }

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
        assert_eq!(load(&mut store).run.energy, 100.);
        store
            .save_checkpoints(&[("mali".into(), checkpoint([35.25, 0.]))])
            .unwrap();
        let mut store = open();
        let mut player = load(&mut store);
        assert_eq!(player.state.inventory["ingot"], 3);
        player.state.inventory.insert("ingot".into(), 2);
        assert!((23.5..30.).contains(&player.run.energy));
        store
            .save(
                "mali",
                &player.state,
                Checkpoint {
                    energy: 53.5,
                    position: [35.25, 0.],
                },
            )
            .unwrap();
        let restored = load(&mut open());
        assert!((53.5..60.).contains(&restored.run.energy));
        assert_eq!(restored.position, Some([35.25, 0.]));
        assert_eq!(restored.state.inventory["ingot"], 2);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn simultaneous_rewards_roll_back_together_and_retry_with_latest_state() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE characters (id INTEGER PRIMARY KEY, progress TEXT, last_x REAL, last_z REAL, run_energy REAL, energy_saved_ms INTEGER, updated_at TEXT);
            INSERT INTO characters(id) VALUES(1),(2);
            CREATE TRIGGER reject_second BEFORE UPDATE ON characters WHEN OLD.id=2
            BEGIN SELECT RAISE(ABORT,'storage unavailable'); END;").unwrap();
        let mut store = Store::Accounts(db);
        let mut a = PlayerGameState::default();
        a.inventory.insert("balm".into(), 1);
        let mut b = PlayerGameState::default();
        b.skill_xp.insert("crafting".into(), 24);
        let first = checkpoint([1., 2.]);
        let second = checkpoint([3., 4.]);
        assert!(
            store
                .save_progress(&[("1", &a, first), ("2", &b, second)])
                .is_err()
        );
        let Store::Accounts(db) = &store else {
            unreachable!()
        };
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM characters WHERE progress IS NOT NULL OR last_x IS NOT NULL",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
        db.execute_batch("DROP TRIGGER reject_second").unwrap();
        a.inventory.insert("balm".into(), 2);
        store
            .save_progress(&[("1", &a, first), ("2", &b, second)])
            .unwrap();
        let Store::Accounts(db) = &store else {
            unreachable!()
        };
        let load = |id| {
            let (text, x, z, energy) = db
                .query_row(
                    "SELECT progress,last_x,last_z,run_energy FROM characters WHERE id=?",
                    [id],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, f32>(1)?,
                            r.get::<_, f32>(2)?,
                            r.get::<_, f32>(3)?,
                        ))
                    },
                )
                .unwrap();
            (
                serde_json::from_str::<PlayerGameState>(&text).unwrap(),
                [x, z],
                energy,
            )
        };
        for (id, expected, point) in [(1, a, first), (2, b, second)] {
            let (actual, position, energy) = load(id);
            assert_eq!(actual.inventory, expected.inventory);
            assert_eq!(actual.skill_xp, expected.skill_xp);
            assert_eq!(point.position, position);
            assert_eq!(point.energy, energy);
        }
    }

    #[test]
    fn position_batch_is_atomic_and_leaves_progress_alone() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE characters (id INTEGER PRIMARY KEY, progress TEXT, last_x REAL, last_z REAL, run_energy REAL, energy_saved_ms INTEGER);
            INSERT INTO characters VALUES (7,'old',NULL,NULL,NULL,NULL),(8,NULL,NULL,NULL,NULL,NULL);").unwrap();
        let mut store = Store::Accounts(db);
        let point = ("7".to_string(), checkpoint([1., 2.]));
        assert!(
            store
                .save_checkpoints(&[point.clone(), ("99".into(), checkpoint([3., 4.]))])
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
            .save_checkpoints(&[point, ("8".into(), checkpoint([3., 4.]))])
            .unwrap();
        let Store::Accounts(db) = &store else {
            unreachable!()
        };
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM characters WHERE run_energy=23.5 AND energy_saved_ms>0 AND (
            (id=7 AND progress='old' AND last_x=1 AND last_z=2) OR
            (id=8 AND progress IS NULL AND last_x=3 AND last_z=4))",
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
                          CREATE TABLE game_sessions(digest TEXT PRIMARY KEY,expires_at INTEGER); CREATE TABLE world_tickets(digest TEXT PRIMARY KEY,character_id INTEGER,expires_at INTEGER,session_digest TEXT);").unwrap();
        let ticket = "f".repeat(64);
        let digest = Sha256::digest(ticket.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        db.execute(
            "INSERT INTO world_tickets VALUES(?,7,unixepoch()-1,NULL)",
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

    #[test]
    fn sign_out_rollup_replaces_standings_and_skips_test_characters() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE characters(id INTEGER PRIMARY KEY, owner_hash TEXT, progress TEXT);
             CREATE TABLE hiscores(character_id INTEGER, skill TEXT, level INTEGER, xp INTEGER,
               recorded_at INTEGER, PRIMARY KEY(character_id, skill));
             INSERT INTO characters VALUES
               (1,'abc','{\"skill_xp\":{\"fishing\":83,\"retired\":500}}'),
               (2,'demo:abc','{\"skill_xp\":{\"fishing\":83}}'),
               (3,'abc',NULL),
               (4,'abc','{}');
             INSERT INTO hiscores VALUES (4,'overall',2,0,0);",
        )
        .unwrap();
        let skills = ["fishing".to_owned(), "cooking".to_owned()];
        let mut store = Store::Accounts(db);
        let rows = |store: &Store| {
            let Store::Accounts(db) = store else {
                unreachable!()
            };
            db.prepare("SELECT character_id, skill, level, xp FROM hiscores ORDER BY 1, 2")
                .unwrap()
                .query_map([], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, u32>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };

        // Only the saved, unranked player character is new to the rollup.
        assert_eq!(store.roll_up_saved(&skills, false).unwrap(), 1);
        assert_eq!(
            rows(&store),
            [
                (1, "fishing".to_owned(), 2, 83),
                (1, "overall".to_owned(), 3, 83),
                (4, "overall".to_owned(), 2, 0),
            ]
        );

        let mut state = PlayerGameState::default();
        state.skill_xp.insert("cooking".into(), 174);
        for id in ["1", "2"] {
            store
                .roll_up(id, &standings(&skills, &state.skill_xp))
                .unwrap();
        }
        assert_eq!(
            rows(&store)[..2],
            [
                (1, "cooking".to_owned(), 3, 174),
                (1, "overall".to_owned(), 4, 174),
            ]
        );
        assert_eq!(rows(&store).len(), 3);
        assert_eq!(store.roll_up_saved(&skills, true).unwrap(), 2);
    }
}
