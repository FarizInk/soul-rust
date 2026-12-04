use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::auth::{ApiAuthenticated, resolve_bearer};

/// soul's `AuthOrApiKey`: always JSON 401s with its exact messages, whatever the
/// client's `Accept` header. `Authenticate::via::<ApiTokenGuard>()` follows it on
/// the route so handlers can take `Authenticated<User>`; on its own it would answer
/// browsers with a login redirect and lose the two messages.
#[middleware]
pub async fn require_api_auth(mut request: Request, next: Next) -> laravel::Result<Response> {
    if request.bearer_token().is_none() {
        return Ok(unauthorized("Authentication required."));
    }

    let Some((user, credential)) = resolve_bearer(&request).await? else {
        return Ok(unauthorized("Invalid API key."));
    };
    request.extensions_mut().insert(ApiAuthenticated { user, credential });

    Ok(next.run(request).await)
}

fn unauthorized(message: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({ "message": message }))).into_response()
}
