use laravel::db;
use laravel::prelude::*;

use crate::actions::access::{self, sha256, token};
use crate::config::siamscape::Siamscape;

pub const NAME: &str = "Mali Test";

const SEED: &str = include_str!("../../database/fixtures/test-character.json");

pub struct TestLogin {
    pub username: String,
    pub session: String,
    pub device: String,
}

#[derive(db::FromRow)]
pub struct SavedAccount {
    pub id: i64,
    pub username: String,
}

pub fn is_enabled() -> bool {
    laravel::config().section::<Siamscape>().test_account
}

/// The test account this browser created earlier, if any.
pub async fn saved(request: &Request) -> laravel::Result<Option<SavedAccount>> {
    let Some(digest) = access::digest(request, "demo") else {
        return Ok(None);
    };
    let owner = format!("demo:{}", &digest[..58]);

    db::query!("SELECT id, username FROM game_accounts WHERE owner_hash = {owner}")
        .select_one_as()
        .await
}

/// Signs this browser in to its test account, creating one with the seeded character first...
pub async fn enter(request: &Request) -> laravel::Result<TestLogin> {
    serde_json::from_str::<serde_json::Value>(SEED)?;

    db::transaction(async |_| {
        let (account_id, username, device) = match saved(request).await? {
            Some(account) => (account.id, account.username, access::raw_cookie(request, "demo").unwrap_or_default()),
            None => create().await?,
        };
        let session = access::start_session(request, account_id).await?;

        Ok(TestLogin { username, session, device })
    })
    .await
}

async fn create() -> laravel::Result<(i64, String, String)> {
    let device = token();
    let owner = format!("demo:{}", &sha256(&device)[..58]);
    // The colon keeps these identities outside the password login namespace...
    let username = format!("demo:{}", &token()[..18]);
    let (name, name_key) = (NAME, NAME.to_lowercase());

    let id = db::query!(
        "INSERT INTO game_accounts (username, owner_hash, password, recovery_hash, created_at, updated_at)
         VALUES ({username}, {owner}, '!', '!', datetime('now'), datetime('now')) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("inserted account ID");
    db::query!(
        "INSERT INTO characters (owner_hash, name, name_key, progress, created_at, updated_at)
         VALUES ({owner}, {name}, {name_key}, {SEED}, datetime('now'), datetime('now'))"
    )
    .insert()
    .await?;

    Ok((id, username, device))
}
