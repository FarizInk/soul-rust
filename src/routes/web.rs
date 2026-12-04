use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, home, short_link_toggles, short_links};
use crate::http::middleware::is_admin;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::create);
        route.post("/login", auth::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::destroy);
        route.get("/dashboard", dashboard::show);
    });

    route.middleware((Authenticate, is_admin)).group(|route| {
        route.get("/links", short_links::index);
        route.post("/links", short_links::store);
        route.put("/links/{short_link}", short_links::update);
        route.patch("/links/{short_link}/toggle", short_link_toggles::update);
        route.delete("/links/{short_link}", short_links::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
