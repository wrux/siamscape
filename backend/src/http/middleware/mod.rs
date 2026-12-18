use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Only the same-origin Node gateway calls the account API. Reject direct browser forms...
#[middleware]
pub async fn gateway_only(request: Request, next: Next) -> laravel::Result<Response> {
    let is_json = request
        .header("content-type")
        .is_some_and(|value| value.contains("/json") || value.contains("+json"));
    let from_gateway = request.header("x-siam-gateway") == Some("1");

    laravel::abort_unless(is_json && from_gateway && request.header("origin").is_none(), 403)?;

    Ok(next.run(request).await)
}
