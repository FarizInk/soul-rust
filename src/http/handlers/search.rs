//! `GET /search`: the command palette's JSON search (session auth).

use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::search::{self, Results, Scope, SearchQuery};

const MAX_QUERY: usize = 200;

pub async fn index(Query(input): Query<SearchQuery>) -> laravel::Result<Json<Results>> {
    let query = input.q.unwrap_or_default();
    // `Query` drops an invalid field instead of failing, so soul's `max:200` is checked here.
    if query.chars().count() > MAX_QUERY {
        invalid!(q => format!("The q field must not be greater than {MAX_QUERY} characters."));
    }

    Ok(Json(
        search::search(&query, Scope::parse(input.scope.as_deref())).await?,
    ))
}
