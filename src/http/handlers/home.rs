use laravel::inertia::{self, Page, props};

/// The public landing page (Inventaris §15).
pub async fn show() -> Page {
    inertia::render("Index", props! {})
}
