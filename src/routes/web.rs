use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{LimitBody, PreventRequestForgery, Throttle, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{
    api_drawing_public_toggles, api_drawings, api_keys, auth, backup_downloads, backup_lists, backup_restores,
    backup_settings, backups, dashboard, drawing_shares, drawings, file_shares, finance, home, note_pins,
    note_summaries, notes, passwords, profile, search, short_link_toggles, short_links, spotify,
    spotify_authorizations, spotify_callbacks, summarizer, summarizer_runs, tags, temp_uploads,
};
use crate::http::middleware::is_admin;

/// Excalidraw saves the whole scene plus a PNG thumbnail as one JSON body, which outgrows the
/// 2 MB default for a big drawing.
const DRAWING_MEGABYTES: usize = 16;

/// Snapshotting or restoring the database (with an S3 round trip) can outlast the default 30 s.
const BACKUP_TIMEOUT_MINUTES: i64 = 10;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/files/{code}", file_shares::show);
    route.get("/excalidraw/s/{drawing}", drawing_shares::show);
    route.get("/spotify/callback", spotify_callbacks::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::create);
        route.post("/login", auth::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::destroy);
        route.get("/dashboard", dashboard::show);
        route.get("/search", search::index);

        route.get("/summarizer", summarizer::index);
        route.post("/summarizer/summarize", summarizer_runs::store);
        route.get("/summarizer/runs/{id}", summarizer_runs::show);

        route.get("/api-keys", api_keys::index);
        route.post("/api-keys", api_keys::store);
        route.delete("/api-keys/{id}", api_keys::destroy);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.delete("/settings/profile", profile::destroy);
        route.get("/settings/password", passwords::edit);
        route
            .put("/settings/password", passwords::update)
            .middleware(Throttle::per_minute(6).bucket("password-update"));
        route.inertia("/settings/appearance", "settings/Appearance");

        route.get("/notes", notes::index);
        route.post("/notes", notes::store);
        route.get("/notes/create", notes::create);
        route.get("/notes/{note}", notes::show);
        route.put("/notes/{note}", notes::update);
        route.patch("/notes/{note}/toggle-pin", note_pins::update);
        route.post("/notes/{note}/summarize", note_summaries::store);
        route.delete("/notes/{note}", notes::destroy);
        route.get("/notes/{note}/edit", notes::edit);

        route.get("/tags", tags::index);
        route.post("/tags", tags::store);
        route.get("/tags/create", tags::create);
        route.get("/tags/{tag}", tags::show);
        route.put("/tags/{tag}", tags::update);
        route.delete("/tags/{tag}", tags::destroy);
        route.get("/tags/{tag}/edit", tags::edit);

        route.get("/finance", finance::index);
        route.post("/finance", finance::store);
        route.get("/finance/create", finance::create);
        route.get("/finance/{transaction}", finance::show);
        route.put("/finance/{transaction}", finance::update);
        route.delete("/finance/{transaction}", finance::destroy);
        route.get("/finance/{transaction}/edit", finance::edit);

        route.get("/excalidraw", drawings::index);
        route.get("/excalidraw/new", drawings::create);
        route.get("/excalidraw/{drawing}", drawings::edit);

        // Session + CSRF like soul, not the Bearer-token api group, so it is registered here.
        route.get("/api/drawings", api_drawings::index);
        route
            .post("/api/drawings", api_drawings::store)
            .middleware(LimitBody::megabytes(DRAWING_MEGABYTES));
        route.get("/api/drawings/{drawing}", api_drawings::show);
        route
            .put("/api/drawings/{drawing}", api_drawings::update)
            .middleware(LimitBody::megabytes(DRAWING_MEGABYTES));
        route.delete("/api/drawings/{drawing}", api_drawings::destroy);
        route.patch(
            "/api/drawings/{drawing}/toggle-public",
            api_drawing_public_toggles::update,
        );
    });

    route.middleware((Authenticate, is_admin)).group(|route| {
        route.get("/links", short_links::index);
        route.post("/links", short_links::store);
        route.put("/links/{short_link}", short_links::update);
        route.patch("/links/{short_link}/toggle", short_link_toggles::update);
        route.delete("/links/{short_link}", short_links::destroy);

        route.get("/temp-upload", temp_uploads::index);

        route.get("/spotify", spotify::show);
        route.post("/spotify/generate", spotify_authorizations::store);

        route.get("/backups", backups::index);
        route
            .post("/backups", backups::store)
            .middleware(Timeout::after(BACKUP_TIMEOUT_MINUTES.minutes()));
        route.get("/backups/list", backup_lists::index);
        route.post("/backups/settings", backup_settings::update);
        route
            .get("/backups/{backup}/download", backup_downloads::show)
            .middleware(Timeout::after(BACKUP_TIMEOUT_MINUTES.minutes()));
        route
            .post("/backups/{backup}/restore", backup_restores::store)
            .middleware(Timeout::after(BACKUP_TIMEOUT_MINUTES.minutes()));
        route.delete("/backups/{backup}", backups::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
