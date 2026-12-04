//! `POST /spotify/generate`: send the browser to Spotify's consent screen.

use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;

use crate::actions::spotify;

/// The session key of the OAuth `state` the callback must echo back (D8).
pub const STATE_KEY: &str = "spotify_oauth_state";

#[laravel::input]
#[validate(authenticated)]
pub struct GenerateAuthorization {
    pub scopes: Option<Vec<String>>,
}

pub async fn store(session: Session, Valid(input): Valid<GenerateAuthorization>) -> laravel::Result<HttpResponse> {
    let scopes = input
        .scopes
        .filter(|scopes| !scopes.is_empty())
        .unwrap_or_else(spotify::scopes);
    let state = laravel::str::random(40);
    session.put(STATE_KEY, &state);

    inertia::location(spotify::authorize_url(&scopes, &state))
}
