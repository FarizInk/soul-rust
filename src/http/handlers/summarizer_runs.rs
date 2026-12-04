//! Summarizer runs: `POST /summarizer/summarize` starts one, `GET /summarizer/runs/{id}` is what
//! the page polls.

use laravel::prelude::*;

use crate::actions::summarizer::runs::{self, Run};
use crate::http::handlers::summarizer;

#[laravel::input]
#[validate(authenticated)]
pub struct StartRun {
    #[validate(required, url, max_length(2048))]
    pub url: String,
}

pub async fn store(Valid(input): Valid<StartRun>) -> laravel::Result<Redirect> {
    let run = runs::start(&input.url).await?;

    Ok(redirect!(summarizer::index, run = run.id))
}

pub async fn show(Params(id): Params<String>) -> laravel::Result<Json<Run>> {
    match runs::find(&id).await? {
        Some(run) => Ok(Json(run)),
        None => laravel::abort!(404),
    }
}
