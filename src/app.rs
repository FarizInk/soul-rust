use laravel::foundation::ApplicationBuilder;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::proxies::Proxies;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// soul's production `Password::defaults()`; elsewhere a password needs 8 characters. soul also
/// required `uncompromised()`, which has no laravel-rust counterpart.
// LARAVEL-RUST-UPGRADE: add a breached-password (`uncompromised`) check once `PasswordRule` has one.
pub const PRODUCTION_PASSWORD_RULE: PasswordRule = PasswordRule::min(12).letters().mixed_case().numbers().symbols();

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            if app.config().app.env.is_production() {
                app.instance(PRODUCTION_PASSWORD_RULE);
            }
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::edge::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies: Vec<&str> = config
                .section::<Proxies>()
                .trusted
                .iter()
                .map(|proxy| proxy.trim())
                .filter(|proxy| !proxy.is_empty())
                .collect();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
