use laravel::prelude::*;
use serde_json::json;

use crate::actions::{access, hiscores};

/// The signed-in account's characters with their hiscores standings.
pub async fn index(request: Request) -> laravel::Result<Response> {
    let account = access::account(&request).await?.ok_or_else(|| laravel::abort_with(401, "Sign in to see your characters."))?;

    Ok(access::reply(json!({
        "characters": hiscores::standings(&account.owner_hash).await?,
        "skills": hiscores::listed()?,
    })))
}
