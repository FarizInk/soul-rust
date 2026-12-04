use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::User;

/// Props shaped like soul's dashboard (Inventaris §10).
// TODO(fase-4): data nyata — finance summary, note counts, storage, recent rows, API keys.
#[laravel::auth::page(home)]
pub async fn show(_user: Authenticated<User>) -> Page {
    inertia::render(
        "Dashboard",
        props! {
            finance => json!({ "total_income": 0, "total_expense": 0, "balance": 0 }),
            notesData => json!({ "chart": [0, 0, 0, 0, 0, 0, 0], "public": 0, "favorite": 0, "deleted": 0, "total": 0 }),
            thisMonth => json!({
                "transactions": 0, "income": 0, "expense": 0, "income_change": null, "expense_change": null
            }),
            storage => json!({ "files": 0, "bytes": 0 }),
            apiKeys => json!({ "active": 0, "revoked": 0 }),
            recentNotes => json!([]),
            recentTransactions => json!([]),
        },
    )
}
