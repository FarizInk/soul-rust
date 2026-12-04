//! `GET /spotify/callback`, where Spotify sends the browser back after consent. Public like
//! soul's, but only the browser that started the flow holds the matching `state`.

use laravel::prelude::*;

use crate::actions::spotify;
use crate::http::handlers::spotify as page;
use crate::http::handlers::spotify_authorizations::STATE_KEY;

#[laravel::query]
pub struct Callback {
    pub code: Option<String>,
    pub error: Option<String>,
    pub state: Option<String>,
}

pub async fn show(session: Session, Query(callback): Query<Callback>) -> laravel::Result<Redirect> {
    let expected: Option<String> = session.pull(STATE_KEY);
    let back = |key: &str, message: String| Ok(redirect!(page::show).with(key, message));

    if let Some(error) = callback.error {
        return back("error", format!("OAuth error: {error}"));
    }
    if expected.is_none() || callback.state != expected {
        return back("error", "Invalid OAuth state".to_owned());
    }
    let Some(code) = callback.code else {
        return back("error", "Authorization code is required".to_owned());
    };
    if !spotify::connect(&code).await? {
        return back("error", "Failed to exchange code for token".to_owned());
    }

    back("success", "Spotify connected successfully!".to_owned())
}
