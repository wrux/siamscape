use laravel::prelude::*;
use serde_json::json;

use crate::actions::{access, test_account};

/// Signs in to this browser's shared test character.
pub async fn store(request: Request) -> laravel::Result<Response> {
    if access::account(&request).await?.is_some() {
        return Err(laravel::abort_with(409, "Sign out before entering the test account."));
    }
    laravel::abort_unless(test_account::is_enabled(), 404)?;
    access::throttle("test-login", 60).await?;

    let login = test_account::enter(&request).await?;
    let response = access::reply(json!({ "name": test_account::NAME, "username": login.username }));

    Ok(access::with_session(response, &request, &login.session)
        .with_cookie(access::cookie(&request, "demo", &login.device).max_age(365.days())))
}
