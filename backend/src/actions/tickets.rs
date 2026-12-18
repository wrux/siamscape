use laravel::db;
use serde::Serialize;

use crate::actions::access::{now, sha256, token};

#[derive(Serialize)]
pub struct Ticket {
    pub ticket: String,
    pub name: String,
    pub character_id: i64,
}

#[derive(db::FromRow)]
struct Character {
    id: i64,
    name: String,
}

/// A single-use ticket the world consumes within 30 seconds, creating the character on first use.
pub async fn issue(owner_hash: &str, name: &str, session: Option<&str>) -> laravel::Result<Ticket> {
    db::transaction(async |_| {
        let name_key = name.to_lowercase();
        let existing: Option<Character> =
            db::query!("SELECT id, name FROM characters WHERE owner_hash = {owner_hash} AND name_key = {name_key}")
                .select_one_as()
                .await?;
        let character = match existing {
            Some(character) => character,
            None => Character {
                id: db::query!(
                    "INSERT INTO characters (owner_hash, name_key, name, created_at, updated_at)
                     VALUES ({owner_hash}, {name_key}, {name}, datetime('now'), datetime('now')) RETURNING id"
                )
                .insert_returning_id()
                .await?
                .expect("inserted character ID"),
                name: name.to_owned(),
            },
        };

        let ticket = token();
        let (digest, now) = (sha256(&ticket), now());
        let (character_id, expires_at) = (character.id, now + 30);
        db::query!("DELETE FROM world_tickets WHERE expires_at <= {now}").delete().await?;
        db::query!(
            "INSERT INTO world_tickets (digest, character_id, session_digest, expires_at)
             VALUES ({digest}, {character_id}, {session}, {expires_at})"
        )
        .insert()
        .await?;

        Ok(Ticket { ticket, name: character.name, character_id })
    })
    .await
}
