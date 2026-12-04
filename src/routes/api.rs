use laravel::auth::Authenticate;
use laravel::http::Method;
use laravel::prelude::*;

use crate::auth::ApiTokenGuard;
use crate::http::handlers::{api_auth, api_short_link_stats, api_short_link_toggles, api_short_links, health};
use crate::http::middleware::{is_admin, require_api_auth};

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
    route.post("/login", api_auth::store);

    route
        .middleware((require_api_auth, Authenticate::via::<ApiTokenGuard>()))
        .group(|route| {
            route.post("/logout", api_auth::destroy);
            route.get("/me", api_auth::show);
        });

    route
        .middleware((require_api_auth, Authenticate::via::<ApiTokenGuard>(), is_admin))
        .group(|route| {
            route.get("/links", api_short_links::index);
            route.post("/links", api_short_links::store);
            route.get("/links/{short_link}", api_short_links::show);
            route.on(
                &[Method::PUT, Method::PATCH],
                "/links/{short_link}",
                api_short_links::update,
            );
            route.delete("/links/{short_link}", api_short_links::destroy);
            route.patch("/links/{short_link}/toggle", api_short_link_toggles::update);
            route.get("/links/{short_link}/stats", api_short_link_stats::show);
        });

    route.fallback(async || laravel::abort(404));
}
