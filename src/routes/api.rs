use laravel::auth::Authenticate;
use laravel::http::Method;
use laravel::prelude::*;

use crate::auth::ApiTokenGuard;
use laravel::http::middleware::LimitUploads;

use crate::http::handlers::{
    api_auth, api_files, api_finance_recalculations, api_finance_summaries, api_note_files, api_note_link_checks,
    api_note_pins, api_note_restores, api_note_summaries, api_notes, api_short_link_stats, api_short_link_toggles,
    api_short_links, api_tags, api_transaction_restores, api_transactions, api_trashed_notes, api_trashed_transactions,
    health,
};
use crate::http::middleware::{is_admin, require_api_auth};

/// Up to ten 10 MB attachments per request, like soul's 150 MB Octane body limit allowed.
const UPLOAD_MEGABYTES: usize = 150;

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
    route.post("/login", api_auth::store);

    // Guests see public notes; a token (even an invalid one) is checked in the handler.
    route.get("/notes", api_notes::index);
    route.get("/notes/{note}", api_notes::show);

    route
        .middleware((require_api_auth, Authenticate::via::<ApiTokenGuard>()))
        .group(|route| {
            route.post("/logout", api_auth::destroy);
            route.get("/me", api_auth::show);

            route.post("/notes/check-link", api_note_link_checks::store);
            route
                .post("/notes", api_notes::store)
                .middleware(LimitUploads::megabytes(UPLOAD_MEGABYTES));
            route.get("/notes/deleted", api_trashed_notes::index);
            route
                .on(&[Method::PUT, Method::PATCH], "/notes/{note}", api_notes::update)
                .middleware(LimitUploads::megabytes(UPLOAD_MEGABYTES));
            route.patch("/notes/{note}/toggle-pin", api_note_pins::update);
            route.delete("/notes/{note}", api_notes::destroy);
            route.post("/notes/{note_id}/restore", api_note_restores::store);
            route.delete("/notes/{note_id}/permanent", api_trashed_notes::destroy);
            route.post("/notes/{note}/regenerate-summarize", api_note_summaries::store);
            route.get("/notes/{note}/files", api_note_files::index);

            route
                .post("/files/upload", api_files::store)
                .middleware(LimitUploads::megabytes(UPLOAD_MEGABYTES));
            route.get("/files/{file}", api_files::show);
            route.delete("/files/{file}", api_files::destroy);

            route.get("/tags", api_tags::index);
            route.post("/tags", api_tags::store);
            route.get("/tags/{tag}", api_tags::show);
            route.on(&[Method::PUT, Method::PATCH], "/tags/{tag}", api_tags::update);
            route.delete("/tags/{tag}", api_tags::destroy);

            route.get("/finance/transactions", api_transactions::index);
            route.post("/finance/transactions", api_transactions::store);
            route.get("/finance/transactions/deleted", api_trashed_transactions::index);
            route.get("/finance/transactions/{transaction}", api_transactions::show);
            route.on(
                &[Method::PUT, Method::PATCH],
                "/finance/transactions/{transaction}",
                api_transactions::update,
            );
            route.delete("/finance/transactions/{transaction}", api_transactions::destroy);
            route.post(
                "/finance/transactions/{transaction_id}/restore",
                api_transaction_restores::store,
            );
            route.get("/finance/summary", api_finance_summaries::show);
            route.post("/finance/recalculate", api_finance_recalculations::store);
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
