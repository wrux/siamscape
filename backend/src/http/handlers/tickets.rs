use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::access;
use crate::actions::{test_account, tickets};

#[laravel::input]
#[validate(anyone)]
pub struct TicketRequest {
    #[validate(required, max_length(24), regex(r"\A[\p{L}\p{M}0-9 _-]+\z"))]
    pub name: String,
    #[validate(required)]
    pub username: String,
}

/// Issues a world ticket for one of the signed-in account's characters.
pub async fn store(input: ValidRequest<TicketRequest>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let account = access::account(&request).await?.ok_or_else(|| laravel::abort_with(401, "Sign in to play."))?;

    if !(form.username == account.username) {
        return Err(laravel::abort_with(401, "Account changed. Sign in again."));
    }
    if account.is_test() {
        laravel::abort_unless(test_account::is_enabled() && form.name == test_account::NAME, 403)?;
    }

    let ticket = tickets::issue(&account.owner_hash, &form.name, Some(&account.digest)).await?;

    Ok(access::reply(json!(ticket)))
}
