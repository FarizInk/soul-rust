use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::actions::{dashboard, finance};
use crate::models::User;

/// soul's dashboard props (inventory §10).
#[laravel::auth::page(home)]
pub async fn show(_user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Dashboard",
        props! {
            finance => finance::summary().await?,
            notesData => dashboard::notes().await?,
            thisMonth => dashboard::this_month().await?,
            storage => dashboard::storage().await?,
            recentNotes => dashboard::recent_notes().await?,
            recentTransactions => dashboard::recent_transactions().await?,
            apiKeys => dashboard::api_keys().await?,
        },
    ))
}
