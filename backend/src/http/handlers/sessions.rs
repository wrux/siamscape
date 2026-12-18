use laravel::db;
use laravel::hash;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::json;

use crate::actions::access::{self, INVALID};
use crate::actions::test_account;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, regex(r"\A[a-zA-Z0-9_-]{3,24}\z"))]
    pub username: String,
    #[validate(required, min_length(15), max_length(128))]
    pub password: String,
}

#[derive(Serialize, db::FromRow)]
struct CharacterSummary {
    name: String,
    updated_at: Option<String>,
    last_x: Option<f64>,
    last_z: Option<f64>,
}

/// The signed-in account, or this browser's guest characters.
pub async fn show(request: Request) -> laravel::Result<Response> {
    let account = access::account(&request).await?;
    let owner = account.as_ref().map(|account| account.owner_hash.clone()).or_else(|| access::digest(&request, "guest"));
    let characters: Vec<CharacterSummary> = match owner {
        Some(owner) => {
            db::query!(
                "SELECT name, updated_at, last_x, last_z FROM characters WHERE owner_hash = {owner} ORDER BY updated_at DESC"
            )
            .select_as()
            .await?
        }
        None => Vec::new(),
    };
    let test_available = test_account::is_enabled();
    let test_saved = account.is_none() && test_available && test_account::saved(&request).await?.is_some();

    Ok(access::reply(json!({
        "username": account.as_ref().map(|account| &account.username),
        "characters": characters,
        "test_available": test_available,
        "demo": account.as_ref().is_some_and(|account| account.is_test()),
        "test_saved": test_saved,
    })))
}

pub async fn store(input: ValidRequest<Login>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let username = form.username.to_lowercase();

    access::throttle(&format!("gateway:{}", request.ip()), 90).await?;
    access::throttle(&format!("account:{username}"), 15).await?;

    let Some(account) = access::find(&username).await? else {
        // Spend as long as a real check, so missing names aren't revealed...
        hash::make(&form.password).await?;
        return Err(laravel::abort_with(401, INVALID));
    };
    if !hash::check(&form.password, &account.password).await {
        return Err(laravel::abort_with(401, INVALID));
    }

    let token = db::transaction(async |_| {
        access::ensure_unchanged(&account).await?;
        access::start_session(&request, account.id).await
    })
    .await?;

    Ok(access::with_session(access::reply(json!({ "recovery": null })), &request, &token))
}

pub async fn destroy(request: Request) -> laravel::Result<Response> {
    access::end_session(&request).await?;

    Ok(access::without_session(access::reply(json!({ "ok": true })), &request))
}
