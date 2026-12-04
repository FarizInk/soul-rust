use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

/// soul's `IsAdmin`: JSON clients get the API error shape, browsers a 403 page.
#[middleware]
pub async fn is_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| user.is_admin) {
        return Ok(next.run(request).await);
    }

    if request.wants_json() {
        let body = json!({
            "success": false,
            "error": { "code": "FORBIDDEN", "message": "Admin access required" },
        });
        return Ok((StatusCode::FORBIDDEN, Json(body)).into_response());
    }

    laravel::abort!(403, "Admin access required.");
}
