use laravel::cookie::{Cookie, SameSite};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::config::siamscape::Siamscape;

pub const INVALID: &str = "Check your account name and credentials.";

const SESSION_DAYS: i64 = 7;

#[derive(db::FromRow)]
pub struct Account {
    pub id: i64,
    pub username: String,
    pub owner_hash: String,
    pub password: PasswordHash,
    pub recovery_hash: String,
    pub digest: String,
}

impl Account {
    pub fn is_test(&self) -> bool {
        self.owner_hash.starts_with("demo:")
    }
}

/// The signed-in account behind this browser's session cookie.
pub async fn account(request: &Request) -> laravel::Result<Option<Account>> {
    let Some(digest) = digest(request, "session") else {
        return Ok(None);
    };
    let now = now();

    db::query!(
        "SELECT a.id, a.username, a.owner_hash, a.password, a.recovery_hash, s.digest
         FROM game_sessions s JOIN game_accounts a ON a.id = s.account_id
         WHERE s.digest = {digest} AND s.expires_at > {now}"
    )
    .select_one_as()
    .await
}

pub async fn find(username: &str) -> laravel::Result<Option<Account>> {
    db::query!(
        "SELECT id, username, owner_hash, password, recovery_hash, '' AS digest
         FROM game_accounts WHERE username = {username}"
    )
    .select_one_as()
    .await
}

/// Fails unless the stored password is still the one the caller checked...
pub async fn ensure_unchanged(account: &Account) -> laravel::Result<()> {
    let (id, password) = (account.id, &account.password);
    let unchanged = db::query!("SELECT 1 FROM game_accounts WHERE id = {id} AND password = {password}")
        .select_one()
        .await?
        .is_some();

    if unchanged { Ok(()) } else { Err(laravel::abort_with(401, INVALID)) }
}

pub async fn replace_password(account_id: i64, password: &PasswordHash, recovery: &str) -> laravel::Result<()> {
    let recovery_hash = sha256(recovery);

    db::query!(
        "UPDATE game_accounts SET password = {password}, recovery_hash = {recovery_hash},
         updated_at = datetime('now') WHERE id = {account_id}"
    )
    .update()
    .await?;
    db::query!("DELETE FROM game_sessions WHERE account_id = {account_id}").delete().await?;

    Ok(())
}

/// Starts a session for this browser, replacing its previous one, and returns the cookie token.
pub async fn start_session(request: &Request, account_id: i64) -> laravel::Result<String> {
    let token = token();
    let (now, previous) = (now(), digest(request, "session"));
    let (digest, expires_at) = (sha256(&token), now + SESSION_DAYS * 86_400);

    db::query!("DELETE FROM game_sessions WHERE expires_at <= {now} OR digest = {previous}")
        .delete()
        .await?;
    db::query!(
        "INSERT INTO game_sessions (account_id, digest, expires_at) VALUES ({account_id}, {digest}, {expires_at})"
    )
    .insert()
    .await?;

    Ok(token)
}

pub async fn end_session(request: &Request) -> laravel::Result<()> {
    let digest = digest(request, "session");

    db::query!("DELETE FROM game_sessions WHERE digest = {digest}").delete().await?;

    Ok(())
}

/// Allows `max` attempts per key every five minutes.
pub async fn throttle(key: &str, max: u32) -> laravel::Result<()> {
    rate_limit::attempt(&sha256(key), Limit::per(max, 5.minutes())).await??;

    Ok(())
}

pub fn reply(body: Value) -> Response {
    Json(body).with_header("cache-control", "no-store")
}

pub fn with_session(response: Response, request: &Request, token: &str) -> Response {
    response.with_cookie(cookie(request, "session", token).max_age(SESSION_DAYS.days()))
}

pub fn without_session(response: Response, request: &Request) -> Response {
    response.without_cookie(cookie(request, "session", ""))
}

pub fn cookie(request: &Request, kind: &str, value: &str) -> Cookie {
    let _ = request;

    Cookie::new(cookie_name(kind), value.to_owned())
        .path("/api")
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Strict)
}

/// Cookies are named per database, so isolated test worlds never share sessions...
pub fn cookie_name(kind: &str) -> String {
    let path = laravel::config().section::<Siamscape>().database_path();

    format!("siam_{kind}_{}", &sha256(&path.display().to_string())[..12])
}

/// The SHA-256 of a well-formed cookie token, as stored in the database.
pub fn digest(request: &Request, kind: &str) -> Option<String> {
    request
        .cookie(&cookie_name(kind))
        .filter(|value| is_token(value))
        .map(|value| sha256(&value))
}

pub fn raw_cookie(request: &Request, kind: &str) -> Option<String> {
    request.cookie(&cookie_name(kind)).filter(|value| is_token(value))
}

/// 64 random hex characters.
pub fn token() -> String {
    sha256(&laravel::str::random(64))
}

pub fn sha256(value: &str) -> String {
    Sha256::digest(value.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn same_secret(stored: &str, given: &str) -> bool {
    stored.len() == given.len() && stored.bytes().zip(given.bytes()).fold(0, |acc, (a, b)| acc | (a ^ b)) == 0
}

pub fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

fn is_token(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
