use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::auth::ApiTokenGuard;
use crate::http::handlers::{api_auth, health};
use crate::http::middleware::require_api_auth;

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
    route.post("/login", api_auth::store);

    route
        .middleware((require_api_auth, Authenticate::via::<ApiTokenGuard>()))
        .group(|route| {
            route.post("/logout", api_auth::destroy);
            route.get("/me", api_auth::show);
        });

    route.fallback(async || laravel::abort(404));
}
