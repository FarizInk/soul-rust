//! The `/summarizer` page (Inertia `summarizer/index`): `?run=` reopens a run so a reload keeps
//! following it.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::summarizer::runs;

#[laravel::query]
pub struct SummarizerQuery {
    pub run: Option<String>,
}

pub async fn index(Query(query): Query<SummarizerQuery>) -> laravel::Result<Page> {
    let run = match query.run.as_deref() {
        Some(id) => runs::find(id).await?,
        None => None,
    };
    let run = run.map(|run| {
        let mut value = json!(run);
        value["id"] = json!(run.id);
        value
    });

    Ok(inertia::render("summarizer/index", props! { run => run }))
}
