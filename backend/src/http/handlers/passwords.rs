use laravel::db;
use laravel::hash;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::access::{self, INVALID, token};

#[laravel::input]
#[validate(anyone)]
pub struct PasswordChange {
    #[validate(required, max_length(128))]
    pub current_password: String,
    #[validate(required, min_length(15), max_length(128))]
    pub password: String,
}

/// Replaces the password and recovery code, and signs out every other session.
pub async fn update(input: ValidRequest<PasswordChange>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let account = access::account(&request).await?.ok_or_else(|| laravel::abort_with(401, "Sign in again."))?;

    access::throttle(&format!("gateway:{}", request.ip()), 90).await?;
    access::throttle(&format!("account:{}", account.username), 15).await?;
    if !(hash::check(&form.current_password, &account.password).await) {
        return Err(laravel::abort_with(401, INVALID));
    }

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
