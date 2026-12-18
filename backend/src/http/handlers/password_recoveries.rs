use laravel::db;
use laravel::hash;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::access::{self, INVALID, sha256, token};

#[laravel::input]
#[validate(anyone)]
pub struct Recovery {
    #[validate(required, regex(r"\A[a-zA-Z0-9_-]{3,24}\z"))]
    pub username: String,
    #[validate(required, max_length(64))]
    pub recovery: String,
    #[validate(required, min_length(15), max_length(128))]
    pub password: String,
}

/// Resets a forgotten password with the recovery code, which is then replaced.
pub async fn store(input: ValidRequest<Recovery>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let username = form.username.to_lowercase();

    access::throttle(&format!("gateway:{}", request.ip()), 90).await?;
    access::throttle(&format!("account:{username}"), 15).await?;

    let given = sha256(&form.recovery);
    let account = access::find(&username)
        .await?
        .filter(|account| access::same_secret(&account.recovery_hash, &given))
        .ok_or_else(|| laravel::abort_with(401, INVALID))?;

    let password = hash::make(&form.password).await?;
    let recovery = token()[..40].to_owned();

    let session = db::transaction(async |_| {
        access::ensure_unchanged(&account).await?;
        access::replace_password(account.id, &password, &recovery).await?;
        access::start_session(&request, account.id).await
    })
    .await?;

    Ok(access::with_session(access::reply(json!({ "recovery": recovery })), &request, &session))
}
