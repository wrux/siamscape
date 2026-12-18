use laravel::db;
use laravel::hash;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::access::{self, sha256, token};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, regex(r"\A[a-zA-Z0-9_-]{3,24}\z"))]
    pub username: String,
    #[validate(required, min_length(15), max_length(128))]
    pub password: String,
    /// Move this browser's guest characters into the new account.
    pub import: Option<bool>,
}

pub async fn store(input: ValidRequest<Registration>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let username = form.username.to_lowercase();

    access::throttle(&format!("gateway:{}", request.ip()), 90).await?;
    access::throttle(&format!("account:{username}"), 15).await?;

    let password = hash::make(&form.password).await?;
    let recovery = token()[..40].to_owned();
    let guest = access::digest(&request, "guest").filter(|_| form.import == Some(true));

    let session = db::transaction(async |_| {
        let taken = db::query!("SELECT 1 FROM game_accounts WHERE username = {username}").select_one().await?;
        if taken.is_some() {
        return Err(laravel::abort_with(409, "That account name is unavailable."));
    }

        let (owner, recovery_hash) = (token(), sha256(&recovery));
        let id = db::query!(
            "INSERT INTO game_accounts (username, owner_hash, password, recovery_hash, created_at, updated_at)
             VALUES ({username}, {owner}, {password}, {recovery_hash}, datetime('now'), datetime('now')) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("inserted account ID");

        if let Some(guest) = &guest {
            db::query!(
                "DELETE FROM world_tickets WHERE character_id IN (SELECT id FROM characters WHERE owner_hash = {guest})"
            )
            .delete()
            .await?;
            db::query!("UPDATE characters SET owner_hash = {owner} WHERE owner_hash = {guest}").update().await?;
        }

        access::start_session(&request, id).await
    })
    .await?;

    Ok(access::with_session(access::reply(json!({ "recovery": recovery })), &request, &session))
}
