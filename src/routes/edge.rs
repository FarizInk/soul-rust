use laravel::prelude::*;

use crate::http::handlers::short_link_redirects;

/// soul's "edge" group: no middleware group at all, only the global middleware. Public
/// short links never start a session or set a cookie. fariz.dev/s/* reaches this
/// through a Cloudflare redirect rule.
pub fn routes(route: &mut Router) {
    route.get("/s/{slug}", short_link_redirects::show);
}
